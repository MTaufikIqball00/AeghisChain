use aegis_core::Finding;
use chrono::Utc;
use uuid::Uuid;

fn snippet(lines: &[&str], line_idx: usize) -> String {
    let start = line_idx.saturating_sub(1);
    let end = (line_idx + 2).min(lines.len());
    lines[start..end]
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{:>4} | {}", start + i + 1, l))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn analyze_rust_contract(
    audit_job_id: &str,
    contract_id: &str,
    file_path: &str,
    language: &str,
    source: &str,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    if language == "RUST_UNSUPPORTED" {
        findings.push(Finding {
            id: Uuid::new_v4().to_string(),
            audit_job_id: audit_job_id.to_string(),
            contract_id: contract_id.to_string(),
            rule_id: "RUST-FW-UNSUPPORTED".to_string(),
            title: "Unsupported Rust smart contract framework".to_string(),
            category: "Framework Compatibility".to_string(),
            severity: "INFORMATIONAL".to_string(),
            confidence: 1.0,
            verification_status: "NEEDS_REVIEW".to_string(),
            file_path: file_path.to_string(),
            line_start: 1,
            line_end: 1,
            evidence_snippet: lines.first().copied().unwrap_or("").to_string(),
            explanation: "This Rust file does not match Anchor (`anchor_lang`), native Solana (`solana_program`), or CosmWasm (`cosmwasm_std`) signatures. Framework-specific vulnerability checks were skipped rather than guessing.".to_string(),
            attack_preconditions: "N/A".to_string(),
            potential_impact: "Limited automated coverage.".to_string(),
            remediation: "Verify target runtime and use framework-appropriate audit tooling.".to_string(),
            source_tool: "aegis-rust-framework-detector".to_string(),
            created_at: Utc::now(),
        });
        return findings;
    }

    for (idx, raw) in lines.iter().enumerate() {
        let line = raw.trim();
        let line_num = (idx + 1) as i64;
        if line.starts_with("//") {
            continue;
        }

        if language == "RUST_ANCHOR" || language == "RUST_SOLANA" {
            // Unchecked AccountInfo without /// CHECK:
            if line.contains("AccountInfo<") {
                let prev = if idx > 0 { lines[idx - 1] } else { "" };
                if !prev.contains("CHECK:") {
                    findings.push(Finding {
                        id: Uuid::new_v4().to_string(),
                        audit_job_id: audit_job_id.to_string(),
                        contract_id: contract_id.to_string(),
                        rule_id: "SOLANA-ACCOUNT-CHECK-001".to_string(),
                        title: "Unvalidated `AccountInfo` missing owner/signer safety check".to_string(),
                        category: "Access Control".to_string(),
                        severity: "HIGH".to_string(),
                        confidence: 0.85,
                        verification_status: "DETECTED".to_string(),
                        file_path: file_path.to_string(),
                        line_start: line_num,
                        line_end: line_num,
                        evidence_snippet: snippet(&lines, idx),
                        explanation: "Raw `AccountInfo` bypasses Anchor's automatic owner, discriminator, and signer validations.".to_string(),
                        attack_preconditions: "Attacker passes a spoofed or attacker-owned account in the instruction accounts list.".to_string(),
                        potential_impact: "Unauthorized state mutation or fund theft.".to_string(),
                        remediation: "Use typed Anchor `Account<'info, T>` or `Signer<'info>`, or explicitly validate `account.owner` and `account.is_signer` with a documented `/// CHECK:` invariant.".to_string(),
                        source_tool: "aegis-rust-solana-static-v1".to_string(),
                        created_at: Utc::now(),
                    });
                }
            }

            // Missing signer check on authority field
            if (line.contains("pub authority:") || line.contains("pub admin:"))
                && !line.contains("Signer<")
            {
                findings.push(Finding {
                    id: Uuid::new_v4().to_string(),
                    audit_job_id: audit_job_id.to_string(),
                    contract_id: contract_id.to_string(),
                    rule_id: "SOLANA-MISSING-SIGNER-002".to_string(),
                    title: "Authority/admin account is not constrained as `Signer`".to_string(),
                    category: "Access Control".to_string(),
                    severity: "CRITICAL".to_string(),
                    confidence: 0.90,
                    verification_status: "DETECTED".to_string(),
                    file_path: file_path.to_string(),
                    line_start: line_num,
                    line_end: line_num,
                    evidence_snippet: snippet(&lines, idx),
                    explanation: "An authority/admin account is declared without `Signer<'info>`, allowing any caller to supply the authority pubkey without signing.".to_string(),
                    attack_preconditions: "Attacker passes the victim authority's public key without holding the private key.".to_string(),
                    potential_impact: "Complete bypass of admin/authority access control.".to_string(),
                    remediation: "Change the field type to `Signer<'info>` and pair it with `has_one = authority` on the target state account.".to_string(),
                    source_tool: "aegis-rust-solana-static-v1".to_string(),
                    created_at: Utc::now(),
                });
            }

            // Arbitrary CPI
            if line.contains("invoke(") || line.contains("invoke_signed(") {
                findings.push(Finding {
                    id: Uuid::new_v4().to_string(),
                    audit_job_id: audit_job_id.to_string(),
                    contract_id: contract_id.to_string(),
                    rule_id: "SOLANA-CPI-CHECK-003".to_string(),
                    title: "Cross-Program Invocation (CPI) target program ID must be verified".to_string(),
                    category: "Unsafe External Call".to_string(),
                    severity: "MEDIUM".to_string(),
                    confidence: 0.78,
                    verification_status: "NEEDS_REVIEW".to_string(),
                    file_path: file_path.to_string(),
                    line_start: line_num,
                    line_end: line_num,
                    evidence_snippet: snippet(&lines, idx),
                    explanation: "Raw `invoke`/`invoke_signed` calls can be redirected to malicious programs if the target program ID is not pinned.".to_string(),
                    attack_preconditions: "Attacker substitutes a malicious program account for the expected CPI target.".to_string(),
                    potential_impact: "Arbitrary execution with program PDA signer privileges.".to_string(),
                    remediation: "Verify `target_program.key() == &expected_program::ID` or use Anchor `Program<'info, T>`.".to_string(),
                    source_tool: "aegis-rust-solana-static-v1".to_string(),
                    created_at: Utc::now(),
                });
            }
        }

        if language == "RUST_COSMWASM"
            && line.contains("fn execute_")
            && (line.contains("admin") || line.contains("update_config") || line.contains("withdraw"))
        {
            let peek = lines[idx..(idx + 10).min(lines.len())].join("\n");
            if !peek.contains("info.sender") {
                findings.push(Finding {
                    id: Uuid::new_v4().to_string(),
                    audit_job_id: audit_job_id.to_string(),
                    contract_id: contract_id.to_string(),
                    rule_id: "COSMWASM-AUTH-001".to_string(),
                    title: "CosmWasm execute handler lacks `info.sender` authorization check".to_string(),
                    category: "Access Control".to_string(),
                    severity: "HIGH".to_string(),
                    confidence: 0.82,
                    verification_status: "DETECTED".to_string(),
                    file_path: file_path.to_string(),
                    line_start: line_num,
                    line_end: line_num,
                    evidence_snippet: snippet(&lines, idx),
                    explanation: "Privileged CosmWasm execute handler does not verify `info.sender` against stored admin/config.".to_string(),
                    attack_preconditions: "Any account submits the ExecuteMsg.".to_string(),
                    potential_impact: "Unauthorized configuration update or fund withdrawal.".to_string(),
                    remediation: "Check `if info.sender != config.admin { return Err(ContractError::Unauthorized {}); }` before mutating state.".to_string(),
                    source_tool: "aegis-rust-cosmwasm-static-v1".to_string(),
                    created_at: Utc::now(),
                });
            }
        }
    }

    findings
}
