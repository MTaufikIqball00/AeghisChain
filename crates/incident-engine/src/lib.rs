use aegis_core::{ContractRecord, Finding, Incident, PatchProposal};
use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

/// Creates an incident record with mandatory human-approval gate (`human_approval_required = true`).
pub fn draft_incident_from_finding(
    project_id: Option<String>,
    contract: &ContractRecord,
    finding: &Finding,
) -> Incident {
    let now = Utc::now();
    let timeline = json!([
        {
            "timestamp": now.to_rfc3339(),
            "event": "INCIDENT_OPENED",
            "details": format!("Created from finding {} ({}) at {}:{}", finding.rule_id, finding.severity, finding.file_path, finding.line_start)
        },
        {
            "timestamp": now.to_rfc3339(),
            "event": "HUMAN_APPROVAL_REQUIRED",
            "details": "Containment and on-chain pause/upgrade actions require explicit human responder approval."
        }
    ]);

    Incident {
        id: Uuid::new_v4().to_string(),
        project_id,
        title: format!("[{}] {} in {}", finding.severity, finding.title, contract.name),
        severity: finding.severity.clone(),
        status: "AWAITING_HUMAN_APPROVAL".to_string(),
        affected_contracts: json!([contract.filename]).to_string(),
        root_cause: finding.explanation.clone(),
        evidence_summary: finding.evidence_snippet.clone(),
        containment_plan: format!(
            "1. Review finding evidence at {}:{}.\n2. If deployed on-chain, prepare multisig/guardian pause proposal (DO NOT auto-execute).\n3. Apply remediation: {}\n4. Run regression tests before approving deployment.",
            finding.file_path, finding.line_start, finding.remediation
        ),
        timeline_json: timeline.to_string(),
        human_approval_required: true,
        approved_by: None,
        approved_at: None,
        created_at: now,
        updated_at: now,
    }
}

/// Generates a draft patch proposal and regression test for human review (never auto-merged).
pub fn draft_patch_proposal(
    contract: &ContractRecord,
    finding: &Finding,
    incident_id: Option<String>,
) -> PatchProposal {
    let now = Utc::now();
    let (diff, test_code) = match finding.rule_id.as_str() {
        "SOL-REENTRANCY-001" => (
            format!(
                "--- a/{0}\n+++ b/{0}\n@@ -{1},5 +{1},6 @@\n // Apply Checks-Effects-Interactions + ReentrancyGuard\n+balances[msg.sender] -= amount;\n (bool ok, ) = msg.sender.call{{value: amount}}(\"\");\n require(ok, \"transfer failed\");\n-balances[msg.sender] -= amount;\n",
                contract.filename, finding.line_start
            ),
            format!(
                "// Foundry Regression Test for {}\nfunction test_ReentrancyBlocked() public {{\n    // Deploy attacker contract attempting reentrant withdraw\n    // Assert second nested call reverts and vault solvency holds\n}}\n",
                contract.name
            ),
        ),
        "SOL-TX-ORIGIN-002" => (
            format!(
                "--- a/{0}\n+++ b/{0}\n@@ -{1},3 +{1},3 @@\n-require(tx.origin == owner, \"not owner\");\n+require(msg.sender == owner, \"not owner\");\n",
                contract.filename, finding.line_start
            ),
            format!(
                "// Foundry Regression Test for {}\nfunction test_TxOriginPhishingRejected() public {{\n    // Call via intermediate contract while owner is tx.origin\n    // Expect revert with \"not owner\"\n}}\n",
                contract.name
            ),
        ),
        _ => (
            format!(
                "--- a/{0}\n+++ b/{0}\n@@ -{1},1 +{1},2 @@\n+// TODO(human-review): {2}\n",
                contract.filename, finding.line_start, finding.remediation
            ),
            format!(
                "// Regression test template for {} ({})\n// Verify fix for line {}\n",
                contract.name, finding.rule_id, finding.line_start
            ),
        ),
    };

    PatchProposal {
        id: Uuid::new_v4().to_string(),
        incident_id,
        finding_id: Some(finding.id.clone()),
        contract_id: contract.id.clone(),
        title: format!("Patch Proposal: Fix {} in {}", finding.rule_id, contract.filename),
        unified_diff: diff,
        regression_test_code: test_code,
        status: "DRAFT_PENDING_HUMAN_REVIEW".to_string(),
        reviewed_by: None,
        review_notes: None,
        created_at: now,
        updated_at: now,
    }
}
