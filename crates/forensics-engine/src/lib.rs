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

/// Builds a structured node-and-edge graph payload capped to the top 30 hubs for smooth SVG rendering.
pub fn build_graph_payload(relationships: &[ForensicRelationship]) -> serde_json::Value {
    let mut in_deg: HashMap<String, usize> = HashMap::new();
    let mut out_deg: HashMap<String, usize> = HashMap::new();
    let mut types: HashMap<String, String> = HashMap::new();

    for r in relationships {
        let src = r.source_address.to_lowercase();
        let dst = r.target_address.to_lowercase();
        *out_deg.entry(src.clone()).or_insert(0) += 1;
        *in_deg.entry(dst.clone()).or_insert(0) += 1;
        types.entry(src).or_insert_with(|| r.source_type.clone());
        types.entry(dst).or_insert_with(|| r.target_type.clone());
    }

    let mut nodes_vec: Vec<(String, usize, usize, usize, String)> = types
        .into_iter()
        .map(|(addr, ntype)| {
            let ind = *in_deg.get(&addr).unwrap_or(&0);
            let outd = *out_deg.get(&addr).unwrap_or(&0);
            (addr, ind + outd, ind, outd, ntype)
        })
        .collect();
    nodes_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    nodes_vec.truncate(30);

    let included: HashSet<String> = nodes_vec.iter().map(|n| n.0.clone()).collect();
    let nodes_json: Vec<serde_json::Value> = nodes_vec
        .into_iter()
        .map(|(addr, deg, ind, outd, ntype)| {
            let short_label = if addr.len() > 12 {
                format!("{}...{}", &addr[..6], &addr[addr.len() - 4..])
            } else {
                addr.clone()
            };
            serde_json::json!({
                "id": addr,
                "short_label": short_label,
                "degree": deg,
                "in_degree": ind,
                "out_degree": outd,
                "node_type": ntype
            })
        })
        .collect();

    let edges_json: Vec<serde_json::Value> = relationships
        .iter()
        .filter(|r| {
            included.contains(&r.source_address.to_lowercase())
                && included.contains(&r.target_address.to_lowercase())
        })
        .map(|r| {
            serde_json::json!({
                "id": r.id,
                "source": r.source_address.to_lowercase(),
                "target": r.target_address.to_lowercase(),
                "relation_type": r.relation_type,
                "confidence_label": r.confidence_label,
                "evidence": r.evidence,
                "provenance": r.provenance
            })
        })
        .collect();

    serde_json::json!({
        "nodes": nodes_json,
        "edges": edges_json,
        "cluster_summary": summarize_clusters(relationships)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_payload_nodes_and_degrees() {
        let txs = vec![
            TransactionEvent {
                id: "1".into(),
                network: "ethereum-sepolia".into(),
                tx_hash: "0xaaa".into(),
                block_number: Some(100),
                from_address: "0x1111111111111111".into(),
                to_address: Some("0x2222222222222222".into()),
                value_wei: "1000".into(),
                visibility_scope: "CONFIRMED_PUBLIC_BLOCK".into(),
                risk_score: 0,
                risk_reasons: "[]".into(),
                provenance: "TEST".into(),
                observed_at: Utc::now(),
            },
            TransactionEvent {
                id: "2".into(),
                network: "ethereum-sepolia".into(),
                tx_hash: "0xbbb".into(),
                block_number: Some(101),
                from_address: "0x1111111111111111".into(),
                to_address: Some("0x3333333333333333".into()),
                value_wei: "0".into(),
                visibility_scope: "CONFIRMED_PUBLIC_BLOCK".into(),
                risk_score: 0,
                risk_reasons: "[]".into(),
                provenance: "TEST".into(),
                observed_at: Utc::now(),
            },
        ];
        let rels = derive_relationships_from_transactions(&txs);
        assert_eq!(rels.len(), 2);
        let graph = build_graph_payload(&rels);
        assert_eq!(graph["nodes"].as_array().unwrap().len(), 3);
        assert_eq!(graph["edges"].as_array().unwrap().len(), 2);
        assert_eq!(graph["nodes"][0]["id"], "0x1111111111111111");
        assert_eq!(graph["nodes"][0]["degree"], 2);
    }
}
