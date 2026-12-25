use aegis_core::{AppConfig, AppError, AppResult, TransactionEvent};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveBlockSnapshot {
    pub network: String,
    pub chain_id: u64,
    pub rpc_used: String,
    pub block_number: u64,
    pub block_hash: String,
    pub timestamp_epoch: u64,
    pub tx_count: usize,
    pub transactions: Vec<TransactionEvent>,
    pub mempool_visibility_note: String,
}

async fn post_rpc(client: &reqwest::Client, url: &str, method: &str, params: Value) -> AppResult<Value> {
    let resp = client
        .post(url)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params
        }))
        .send()
        .await
        .map_err(|e| AppError::External(format!("RPC {url} error: {e}")))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::External(format!("RPC JSON decode error: {e}")))?;
    if let Some(err) = body.get("error") {
        return Err(AppError::External(format!("RPC returned error: {err}")));
    }
    Ok(body.get("result").cloned().unwrap_or(Value::Null))
}

fn parse_hex_u64(v: Option<&str>) -> u64 {
    v.and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0)
}

fn parse_hex_u128(v: Option<&str>) -> u128 {
    v.and_then(|s| u128::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0)
}

/// Deterministic risk scoring for observed EVM transactions.
pub fn score_transaction(
    to_addr: Option<&str>,
    value_wei: u128,
    input_hex: &str,
    watched_addresses: &[String],
) -> (i64, Vec<String>) {
    let mut score = 0i64;
    let mut reasons = Vec::new();

    if value_wei >= 1_000_000_000_000_000_000u128 {
        score += 30;
        reasons.push("LARGE_VALUE_TRANSFER (>= 1 ETH)".to_string());
    }

    if to_addr.is_none() {
        score += 20;
        reasons.push("CONTRACT_DEPLOYMENT".to_string());
    }

    let sig = input_hex.get(0..10).unwrap_or("");
    match sig {
        "0x095ea7b3" => {
            if input_hex.contains("ffffffffffffffffffffffffffffffff") {
                score += 35;
                reasons.push("UNLIMITED_ERC20_APPROVAL".to_string());
            }
        }
        "0x3659cfe6" | "0x4f1ef286" => {
            score += 45;
            reasons.push("PROXY_UPGRADE_CALL (upgradeTo/upgradeToAndCall)".to_string());
        }
        "0xf2fde38b" => {
            score += 40;
            reasons.push("OWNERSHIP_TRANSFER (transferOwnership)".to_string());
        }
        "0x8456cb59" => {
            score += 25;
            reasons.push("CONTRACT_PAUSE_CALL".to_string());
        }
        _ => {}
    }

    if let Some(to) = to_addr {
        if watched_addresses
            .iter()
            .any(|w| w.eq_ignore_ascii_case(to))
        {
            score += 25;
            reasons.push("WATCHED_CONTRACT_INTERACTION".to_string());
        }
    }

    (score.min(100), reasons)
}

/// Fetches the latest confirmed block from primary free RPC (PublicNode) with automatic fallback (dRPC).
pub async fn poll_latest_block(
    client: &reqwest::Client,
    config: &AppConfig,
    watched_addresses: &[String],
    max_txs: usize,
) -> AppResult<LiveBlockSnapshot> {
    let (rpc_used, block) = match post_rpc(
        client,
        &config.evm_rpc_http_url,
        "eth_getBlockByNumber",
        json!(["latest", true]),
    )
    .await
    {
        Ok(val) if !val.is_null() => (config.evm_rpc_http_url.clone(), val),
        _ => {
            let val = post_rpc(
                client,
                &config.evm_rpc_fallback_url,
                "eth_getBlockByNumber",
                json!(["latest", true]),
            )
            .await?;
            (config.evm_rpc_fallback_url.clone(), val)
        }
    };

    let block_number = parse_hex_u64(block.get("number").and_then(|v| v.as_str()));
    let block_hash = block
        .get("hash")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let timestamp_epoch = parse_hex_u64(block.get("timestamp").and_then(|v| v.as_str()));

    let raw_txs = block
        .get("transactions")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let tx_count = raw_txs.len();

    let mut events = Vec::new();
    for tx in raw_txs.into_iter().take(max_txs) {
        let tx_hash = tx.get("hash").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let from = tx.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let to = tx.get("to").and_then(|v| v.as_str()).map(|s| s.to_string());
        let val_u128 = parse_hex_u128(tx.get("value").and_then(|v| v.as_str()));
        let input = tx.get("input").and_then(|v| v.as_str()).unwrap_or("0x");

        let (risk_score, reasons) = score_transaction(to.as_deref(), val_u128, input, watched_addresses);
        events.push(TransactionEvent {
            id: Uuid::new_v4().to_string(),
            network: config.evm_network_name.clone(),
            tx_hash,
            block_number: Some(block_number as i64),
            from_address: from,
            to_address: to,
            value_wei: val_u128.to_string(),
            visibility_scope: "CONFIRMED_PUBLIC_BLOCK".to_string(),
            risk_score,
            risk_reasons: serde_json::to_string(&reasons).unwrap_or_else(|_| "[]".to_string()),
            provenance: format!("LIVE_RPC:{rpc_used}"),
            observed_at: Utc::now(),
        });
    }

    Ok(LiveBlockSnapshot {
        network: config.evm_network_name.clone(),
        chain_id: config.evm_chain_id,
        rpc_used,
        block_number,
        block_hash,
        timestamp_epoch,
        tx_count,
        transactions: events,
        mempool_visibility_note: "Pending transaction feeds on free public RPCs reflect only the connected node's shared public mempool; private builder/MEV orderflow is not visible.".to_string(),
    })
}

/// Queries pending block transactions (`eth_getBlockByNumber("pending", true)`) when supported by the free RPC.
pub async fn poll_pending_transactions(
    client: &reqwest::Client,
    config: &AppConfig,
    watched_addresses: &[String],
    max_txs: usize,
) -> AppResult<Vec<TransactionEvent>> {
    let (rpc_used, block) = match post_rpc(
        client,
        &config.evm_rpc_http_url,
        "eth_getBlockByNumber",
        json!(["pending", true]),
    )
    .await
    {
        Ok(val) if !val.is_null() => (config.evm_rpc_http_url.clone(), val),
        _ => {
            let val = post_rpc(
                client,
                &config.evm_rpc_fallback_url,
                "eth_getBlockByNumber",
                json!(["pending", true]),
            )
            .await?;
            (config.evm_rpc_fallback_url.clone(), val)
        }
    };

    let raw_txs = block
        .get("transactions")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut events = Vec::new();
    for tx in raw_txs.into_iter().take(max_txs) {
        if !tx.is_object() {
            continue;
        }
        let tx_hash = tx.get("hash").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let from = tx.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let to = tx.get("to").and_then(|v| v.as_str()).map(|s| s.to_string());
        let val_u128 = parse_hex_u128(tx.get("value").and_then(|v| v.as_str()));
        let input = tx.get("input").and_then(|v| v.as_str()).unwrap_or("0x");
        let (risk_score, reasons) = score_transaction(to.as_deref(), val_u128, input, watched_addresses);

        events.push(TransactionEvent {
            id: Uuid::new_v4().to_string(),
            network: config.evm_network_name.clone(),
            tx_hash,
            block_number: None,
            from_address: from,
            to_address: to,
            value_wei: val_u128.to_string(),
            visibility_scope: "SHARED_NODE_PENDING_MEMPOOL".to_string(),
            risk_score,
            risk_reasons: serde_json::to_string(&reasons).unwrap_or_else(|_| "[]".to_string()),
            provenance: format!("LIVE_RPC:{rpc_used}"),
            observed_at: Utc::now(),
        });
    }
    Ok(events)
}
