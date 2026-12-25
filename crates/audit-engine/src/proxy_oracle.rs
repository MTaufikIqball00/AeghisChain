use aegis_core::{AppError, AppResult, OracleObservation, ProxyObservation};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

// EIP-1967 implementation & admin storage slots
const EIP1967_IMPL_SLOT: &str =
    "0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc";
const EIP1967_ADMIN_SLOT: &str =
    "0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103";

fn parse_slot_address(hex_word: &str) -> Option<String> {
    let cleaned = hex_word.trim().trim_start_matches("0x");
    if cleaned.len() < 40 {
        return None;
    }
    let addr = &cleaned[cleaned.len() - 40..];
    if addr.chars().all(|c| c == '0') {
        return None;
    }
    Some(format!("0x{addr}"))
}

async fn rpc_call(client: &reqwest::Client, url: &str, method: &str, params: Value) -> AppResult<Value> {
    let res = client
        .post(url)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params
        }))
        .send()
        .await
        .map_err(|e| AppError::External(format!("RPC request failed: {e}")))?;
    let body: Value = res
        .json()
        .await
        .map_err(|e| AppError::External(format!("RPC JSON parse failed: {e}")))?;
    if let Some(err) = body.get("error") {
        return Err(AppError::External(format!("RPC error: {err}")));
    }
    Ok(body.get("result").cloned().unwrap_or(Value::Null))
}

pub async fn inspect_eip1967_proxy(
    client: &reqwest::Client,
    rpc_url: &str,
    network: &str,
    address: &str,
    contract_id: Option<String>,
) -> AppResult<ProxyObservation> {
    let impl_raw = rpc_call(client, rpc_url, "eth_getStorageAt", json!([address, EIP1967_IMPL_SLOT, "latest"])).await?;
    let admin_raw = rpc_call(client, rpc_url, "eth_getStorageAt", json!([address, EIP1967_ADMIN_SLOT, "latest"])).await?;

    let impl_addr = impl_raw.as_str().and_then(parse_slot_address);
    let admin_addr = admin_raw.as_str().and_then(parse_slot_address);

    let (pattern, risk) = match (&impl_addr, &admin_addr) {
        (Some(_), Some(_)) => (
            "EIP1967_TRANSPARENT_OR_ADMIN_PROXY",
            "Verify admin is a multisig/timelock rather than a single EOA.",
        ),
        (Some(_), None) => (
            "EIP1967_UUPS_OR_MINIMAL_PROXY",
            "Verify `_authorizeUpgrade` enforces strict governance/multisig authorization.",
        ),
        (None, _) => (
            "NOT_EIP1967_PROXY",
            "No EIP-1967 implementation slot detected at this address.",
        ),
    };

    Ok(ProxyObservation {
        id: Uuid::new_v4().to_string(),
        contract_id,
        address: address.to_string(),
        network: network.to_string(),
        proxy_pattern: pattern.to_string(),
        implementation_address: impl_addr,
        admin_address: admin_addr,
        initialized_state: "ONCHAIN_SLOT_INSPECTED".to_string(),
        risk_notes: risk.to_string(),
        provenance: format!("LIVE_RPC:{rpc_url}"),
        observed_at: Utc::now(),
    })
}

/// Calls Chainlink AggregatorV3Interface `decimals()` (0x313ce567) and `latestRoundData()` (0xfeaf968c)
pub async fn inspect_chainlink_oracle(
    client: &reqwest::Client,
    rpc_url: &str,
    network: &str,
    feed_name: &str,
    feed_address: &str,
    max_staleness_secs: i64,
    project_id: Option<String>,
) -> AppResult<OracleObservation> {
    let dec_res = rpc_call(
        client,
        rpc_url,
        "eth_call",
        json!([{"to": feed_address, "data": "0x313ce567"}, "latest"]),
    )
    .await?;
    let round_res = rpc_call(
        client,
        rpc_url,
        "eth_call",
        json!([{"to": feed_address, "data": "0xfeaf968c"}, "latest"]),
    )
    .await?;

    let decimals = dec_res
        .as_str()
        .and_then(|h| i64::from_str_radix(h.trim_start_matches("0x"), 16).ok());

    let round_hex = round_res.as_str().unwrap_or("").trim_start_matches("0x");
    let mut latest_answer = None;
    let mut updated_at_epoch = None;
    let mut staleness_seconds = None;
    let mut status = "UNREADABLE".to_string();
    let mut risk_notes = "Contract did not return AggregatorV3Interface latestRoundData tuple.".to_string();

    if round_hex.len() >= 320 {
        // 5 x 32-byte words: [0] roundId, [1] answer, [2] startedAt, [3] updatedAt, [4] answeredInRound
        let answer_word = &round_hex[64..128];
        let updated_word = &round_hex[192..256];
        if let Ok(ans) = u128::from_str_radix(answer_word, 16) {
            latest_answer = Some(ans.to_string());
        }
        if let Ok(upd) = i64::from_str_radix(updated_word, 16) {
            updated_at_epoch = Some(upd);
            let now = Utc::now().timestamp();
            let stale = (now - upd).max(0);
            staleness_seconds = Some(stale);
            if stale > max_staleness_secs {
                status = "STALE".to_string();
                risk_notes = format!(
                    "Feed updated {stale}s ago, exceeding configured threshold of {max_staleness_secs}s."
                );
            } else {
                status = "HEALTHY".to_string();
                risk_notes = format!("Fresh price update ({stale}s old, within {max_staleness_secs}s threshold).");
            }
        }
    }

    Ok(OracleObservation {
        id: Uuid::new_v4().to_string(),
        project_id,
        feed_name: feed_name.to_string(),
        feed_address: feed_address.to_string(),
        network: network.to_string(),
        latest_answer,
        decimals,
        updated_at_epoch,
        staleness_seconds,
        status,
        risk_notes,
        provenance: format!("LIVE_RPC:{rpc_url}"),
        observed_at: Utc::now(),
    })
}
