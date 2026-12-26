pub mod dependencies;
pub mod proxy_oracle;
pub mod report;
pub mod rust_contracts;
pub mod semantic;
pub mod solidity;

use aegis_core::{ContractRecord, Finding};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditExecutionResult {
    pub analyzers_run: Vec<String>,
    pub findings: Vec<Finding>,
    pub semantic_summary: semantic::SemanticSummary,
    pub summary: String,
}

pub fn run_deterministic_audit(audit_job_id: &str, contract: &ContractRecord) -> AuditExecutionResult {
    let mut analyzers_run = vec!["aegis-semantic-analyzer".to_string()];
    let mut findings = Vec::new();

    match contract.language.as_str() {
        "SOLIDITY" => {
            analyzers_run.push("aegis-solidity-static-v1".to_string());
            findings.extend(solidity::analyze_solidity(
                audit_job_id,
                &contract.id,
                &contract.filename,
                &contract.source_code,
            ));
        }
        "RUST_ANCHOR" | "RUST_SOLANA" | "RUST_COSMWASM" | "RUST_UNSUPPORTED" => {
            analyzers_run.push(format!("aegis-rust-static-{}", contract.language.to_lowercase()));
            findings.extend(rust_contracts::analyze_rust_contract(
                audit_job_id,
                &contract.id,
                &contract.filename,
                &contract.language,
                &contract.source_code,
            ));
        }
        _ => {
            analyzers_run.push("aegis-generic-fallback".to_string());
        }
    }

    let semantic_summary = semantic::analyze_semantics(&contract.language, &contract.source_code);

    let crit = findings.iter().filter(|f| f.severity == "CRITICAL").count();
    let high = findings.iter().filter(|f| f.severity == "HIGH").count();
    let med = findings.iter().filter(|f| f.severity == "MEDIUM").count();
    let low = findings.iter().filter(|f| f.severity == "LOW").count();

    let summary = format!(
        "Deterministic audit completed for {} ({}). Findings: {} total (Critical: {}, High: {}, Medium: {}, Low: {}).",
        contract.filename,
        contract.framework,
        findings.len(),
        crit,
        high,
        med,
        low
    );

    AuditExecutionResult {
        analyzers_run,
        findings,
        semantic_summary,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn sample_contract(name: &str, lang: &str, fw: &str, src: &str) -> ContractRecord {
        ContractRecord {
            id: "c1".to_string(),
            project_id: "p1".to_string(),
            name: name.to_string(),
            language: lang.to_string(),
            framework: fw.to_string(),
            filename: name.to_string(),
            source_code: src.to_string(),
            source_sha256: "abc".to_string(),
            deployed_address: None,
            chain_id: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn test_vulnerable_solidity_detects_reentrancy_and_tx_origin() {
        let src = r#"
pragma solidity ^0.8.20;
contract VulnerableVault {
    mapping(address => uint256) public balances;
    address public owner;
    function withdraw(uint256 amount) external {
        require(balances[msg.sender] >= amount, "insufficient");
        (bool ok, ) = msg.sender.call{value: amount}("");
        require(ok, "failed");
        balances[msg.sender] -= amount;
    }
    function emergencySweep(address to) external {
        require(tx.origin == owner, "not owner");
        (bool ok, ) = to.call{value: address(this).balance}("");
        require(ok);
    }
}
"#;
        let res = run_deterministic_audit("job1", &sample_contract("VulnerableVault.sol", "SOLIDITY", "EVM/Solidity", src));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-REENTRANCY-001"));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-TX-ORIGIN-002"));
    }

    #[test]
    fn test_secure_solidity_has_no_high_or_critical_false_positives() {
        let src = r#"
pragma solidity ^0.8.20;
contract SecureVault {
    mapping(address => uint256) public balances;
    address public owner;
    bool private locked;
    modifier nonReentrant() {
        require(!locked, "reentrant");
        locked = true;
        _;
        locked = false;
    }
    modifier onlyOwner() {
        require(msg.sender == owner, "not owner");
        _;
    }
    function withdraw(uint256 amount) external nonReentrant {
        require(balances[msg.sender] >= amount, "insufficient");
        balances[msg.sender] -= amount;
        (bool ok, ) = msg.sender.call{value: amount}("");
        require(ok, "failed");
    }
}
"#;
        let res = run_deterministic_audit("job2", &sample_contract("SecureVault.sol", "SOLIDITY", "EVM/Solidity", src));
        let high_or_crit = res
            .findings
            .iter()
            .filter(|f| f.severity == "CRITICAL" || f.severity == "HIGH")
            .count();
        assert_eq!(high_or_crit, 0, "unexpected high/crit findings: {:?}", res.findings);
    }

    #[test]
    fn test_expanded_solidity_rules_detect_flashloan_sig_dos_and_gap() {
        let src = r#"
pragma solidity ^0.8.20;
contract RiskyUpgradeable is Initializable {
    address[] public payees;
    function spotPrice(address pair) external view returns (uint256) {
        (uint112 r0, uint112 r1, ) = IPair(pair).getReserves();
        return uint256(r0) / uint256(r1);
    }
    function claim(bytes32 h, uint8 v, bytes32 r, bytes32 s) external view returns (address) {
        return ecrecover(h, v, r, s);
    }
    function payoutAll() external {
        for (uint256 i = 0; i < payees.length; i++) {
            payable(payees[i]).transfer(1 ether);
        }
    }
}
"#;
        let res = run_deterministic_audit("job3", &sample_contract("RiskyUpgradeable.sol", "SOLIDITY", "EVM/Solidity", src));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-FLASHLOAN-SPOT-011"));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-SIG-REPLAY-012"));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-DOS-LOOP-013"));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-STORAGE-GAP-014"));
        assert!(res.findings.iter().any(|f| f.rule_id == "SOL-FLOATING-PRAGMA-015"));
    }
}
