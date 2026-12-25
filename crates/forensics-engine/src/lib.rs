use aegis_core::{ForensicRelationship, TransactionEvent};
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Derives observed wallet/contract relationships strictly from recorded transaction events.
/// Never infers malicious intent solely from address proximity or shared funding.
pub fn derive_relationships_from_transactions(
    txs: &[TransactionEvent],
) -> Vec<ForensicRelationship> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for tx in txs {
        let Some(ref to) = tx.to_address else {
            continue;
        };
        if tx.from_address.is_empty() || to.is_empty() {
            continue;
        }
        let key = (tx.from_address.to_lowercase(), to.to_lowercase());
        if !seen.insert(key) {
            continue;
        }

        let value_u128 = tx.value_wei.parse::<u128>().unwrap_or(0);
        let rel_type = if value_u128 > 0 {
            "FUNDING_OR_VALUE_TRANSFER"
        } else {
            "CONTRACT_INTERACTION"
        };

        out.push(ForensicRelationship {
            id: Uuid::new_v4().to_string(),
            source_address: tx.from_address.clone(),
            source_type: "WALLET_OR_SENDER".to_string(),
            target_address: to.clone(),
            target_type: "ADDRESS_OR_CONTRACT".to_string(),
            relation_type: rel_type.to_string(),
            confidence_label: "OBSERVED_RELATIONSHIP".to_string(),
            evidence: format!("Observed in tx {} (value_wei={})", tx.tx_hash, tx.value_wei),
            provenance: tx.provenance.clone(),
            observed_at: Utc::now(),
        });
    }

    out
}

pub fn summarize_clusters(relationships: &[ForensicRelationship]) -> serde_json::Value {
    let mut degree: HashMap<String, usize> = HashMap::new();
    for r in relationships {
        *degree.entry(r.source_address.to_lowercase()).or_insert(0) += 1;
        *degree.entry(r.target_address.to_lowercase()).or_insert(0) += 1;
    }
    let mut hubs: Vec<(String, usize)> = degree.into_iter().collect();
    hubs.sort_by(|a, b| b.1.cmp(&a.1));
    hubs.truncate(10);

    serde_json::json!({
        "edge_count": relationships.len(),
        "top_connected_addresses": hubs.into_iter().map(|(addr, deg)| {
            serde_json::json!({ "address": addr, "degree": deg })
        }).collect::<Vec<_>>(),
        "disclaimer": "Graph edges reflect observed on-chain interactions only and do not imply attribution or criminal intent."
    })
}
