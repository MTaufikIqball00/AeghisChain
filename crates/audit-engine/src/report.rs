use crate::semantic::SemanticSummary;
use aegis_core::{ContractRecord, Finding, InvariantDef};
use chrono::Utc;

/// Generates a deterministic, evidence-backed Markdown security audit report.
pub fn generate_markdown_report(
    contract: &ContractRecord,
    findings: &[Finding],
    semantic: &SemanticSummary,
    invariants: &[InvariantDef],
) -> String {
    let crit = findings.iter().filter(|f| f.severity == "CRITICAL").count();
    let high = findings.iter().filter(|f| f.severity == "HIGH").count();
    let med = findings.iter().filter(|f| f.severity == "MEDIUM").count();
    let low = findings.iter().filter(|f| f.severity == "LOW").count();
    let info = findings.iter().filter(|f| f.severity == "INFORMATIONAL").count();

    let mut md = String::new();
    md.push_str(&format!("# AEGISCHAIN Security Audit Report — `{}`\n\n", contract.filename));
    md.push_str(&format!("- **Contract Name**: {}\n", contract.name));
    md.push_str(&format!("- **Framework / Language**: {} (`{}`)\n", contract.framework, contract.language));
    md.push_str(&format!("- **Source SHA-256**: `{}`\n", contract.source_sha256));
    md.push_str(&format!("- **Generated At (UTC)**: {}\n", Utc::now().to_rfc3339()));
    md.push_str("- **Provenance**: Deterministic AEGISCHAIN Audit Engine (No fabricated metrics)\n\n");

    md.push_str("## 1. Executive Severity Summary\n\n");
    md.push_str("| Severity | Count |\n|---|---:|\n");
    md.push_str(&format!("| CRITICAL | {crit} |\n"));
    md.push_str(&format!("| HIGH | {high} |\n"));
    md.push_str(&format!("| MEDIUM | {med} |\n"));
    md.push_str(&format!("| LOW | {low} |\n"));
    md.push_str(&format!("| INFORMATIONAL | {info} |\n"));
    md.push_str(&format!("| **TOTAL** | **{}** |\n\n", findings.len()));

    md.push_str("## 2. Semantic Attack Surface\n\n");
    md.push_str(&format!("- **Functions Detected**: {}\n", semantic.function_count));
    md.push_str(&format!(
        "- **Privileged Functions**: {}\n",
        if semantic.privileged_functions.is_empty() {
            "None detected".to_string()
        } else {
            semantic.privileged_functions.join(", ")
        }
    ));
    md.push_str(&format!("- **External Call Sites**: {}\n", semantic.external_call_sites));
    md.push_str(&format!("- **Value Transfer Sites**: {}\n", semantic.value_transfer_sites));
    if !semantic.proxy_indicators.is_empty() {
        md.push_str(&format!("- **Proxy Indicators**: {}\n", semantic.proxy_indicators.join(", ")));
    }
    if !semantic.oracle_indicators.is_empty() {
        md.push_str(&format!("- **Oracle Indicators**: {}\n", semantic.oracle_indicators.join(", ")));
    }
    md.push('\n');

    md.push_str("## 3. Detailed Security Findings\n\n");
    if findings.is_empty() {
        md.push_str("No vulnerabilities flagged by deterministic rules.\n\n");
    } else {
        for (i, f) in findings.iter().enumerate() {
            md.push_str(&format!(
                "### 3.{} [{}] {} (`{}`)\n\n",
                i + 1,
                f.severity,
                f.title,
                f.rule_id
            ));
            md.push_str(&format!(
                "- **Location**: `{}:{}`\n- **Category**: {}\n- **Verification Status**: `{}`\n- **Confidence**: {:.0}%\n- **Tool**: `{}`\n\n",
                f.file_path,
                f.line_start,
                f.category,
                f.verification_status,
                f.confidence * 100.0,
                f.source_tool
            ));
            md.push_str("```solidity\n");
            md.push_str(&f.evidence_snippet);
            md.push_str("\n```\n\n");
            md.push_str(&format!("**Explanation**: {}\n\n", f.explanation));
            md.push_str(&format!("**Attack Preconditions**: {}\n\n", f.attack_preconditions));
            md.push_str(&format!("**Potential Impact**: {}\n\n", f.potential_impact));
            md.push_str(&format!("**Recommended Remediation**: {}\n\n", f.remediation));
        }
    }

    md.push_str("## 4. Candidate Protocol Invariants\n\n");
    if invariants.is_empty() {
        md.push_str("No candidate invariants generated yet.\n");
    } else {
        for inv in invariants {
            md.push_str(&format!(
                "- **`{}`** (`{}`): `{}` — {}\n",
                inv.name, inv.status, inv.property_expression, inv.rationale
            ));
        }
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run_deterministic_audit;

    #[test]
    fn test_markdown_report_contains_required_sections() {
        let contract = ContractRecord {
            id: "c1".into(),
            project_id: "p1".into(),
            name: "Vault".into(),
            language: "SOLIDITY".into(),
            framework: "EVM/Solidity".into(),
            filename: "Vault.sol".into(),
            source_code: "pragma solidity ^0.8.20;\ncontract Vault { function sweep(address to) external { require(tx.origin == msg.sender); } }".into(),
            source_sha256: "deadbeef12345678".into(),
            deployed_address: None,
            chain_id: None,
            created_at: Utc::now(),
        };
        let audit = run_deterministic_audit("j1", &contract);
        let md = generate_markdown_report(&contract, &audit.findings, &audit.semantic_summary, &[]);
        assert!(md.contains("# AEGISCHAIN Security Audit Report"));
        assert!(md.contains("deadbeef12345678"));
        assert!(md.contains("SOL-TX-ORIGIN-002"));
        assert!(md.contains("## 2. Semantic Attack Surface"));
    }
}
