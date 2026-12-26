use aegis_core::Finding;
use chrono::Utc;
use regex::Regex;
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

#[allow(clippy::too_many_arguments)]
fn make_finding(
    audit_job_id: &str,
    contract_id: &str,
    file_path: &str,
    line_num: usize,
    evidence: String,
    rule_id: &str,
    title: &str,
    category: &str,
    severity: &str,
    confidence: f64,
    explanation: &str,
    preconditions: &str,
    impact: &str,
    remediation: &str,
) -> Finding {
    Finding {
        id: Uuid::new_v4().to_string(),
        audit_job_id: audit_job_id.to_string(),
        contract_id: contract_id.to_string(),
        rule_id: rule_id.to_string(),
        title: title.to_string(),
        category: category.to_string(),
        severity: severity.to_string(),
        confidence,
        verification_status: "DETECTED".to_string(),
        file_path: file_path.to_string(),
        line_start: line_num as i64,
        line_end: line_num as i64,
        evidence_snippet: evidence,
        explanation: explanation.to_string(),
        attack_preconditions: preconditions.to_string(),
        potential_impact: impact.to_string(),
        remediation: remediation.to_string(),
        source_tool: "aegis-solidity-static-v1".to_string(),
        created_at: Utc::now(),
    }
}

pub fn analyze_solidity(
    audit_job_id: &str,
    contract_id: &str,
    file_path: &str,
    source: &str,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    let fn_re = Regex::new(r"function\s+([A-Za-z0-9_]+)\s*\(([^)]*)\)([^{;]*)").unwrap();
    let ext_call_re = Regex::new(r"\.(call|delegatecall|staticcall)\s*(\{[^}]*\})?\s*\(").unwrap();
    let state_write_re = Regex::new(r"(\[[^\]]+\]\s*[-+]?=|balances\s*\[)").unwrap();

    // Track current function context for multi-line rules (CEI reentrancy, access control)
    let mut current_fn_name = String::new();
    let mut current_fn_has_reentrancy_guard = false;
    let mut current_fn_ext_call_line: Option<usize> = None;

    for (idx, raw_line) in lines.iter().enumerate() {
        let line = raw_line.trim();
        let line_num = idx + 1;
        if line.starts_with("//") || line.starts_with('*') || line.starts_with("/*") {
            continue;
        }

        if let Some(cap) = fn_re.captures(line) {
            current_fn_name = cap.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
            let current_fn_sig = cap.get(3).map(|m| m.as_str()).unwrap_or("");
            current_fn_has_reentrancy_guard = current_fn_sig.contains("nonReentrant");
            current_fn_ext_call_line = None;

            // Rule: Missing access control on sensitive external/public functions
            let sensitive_names = [
                "mint",
                "burn",
                "pause",
                "unpause",
                "upgradeto",
                "setowner",
                "setadmin",
                "setimplementation",
                "sweep",
                "emergencysweep",
                "drain",
            ];
            let fn_lower = current_fn_name.to_lowercase();
            let is_public_ext =
                current_fn_sig.contains("external") || current_fn_sig.contains("public");
            let has_mod = current_fn_sig.contains("onlyOwner")
                || current_fn_sig.contains("onlyRole")
                || current_fn_sig.contains("onlyAdmin")
                || current_fn_sig.contains("onlyGovernance");

            if is_public_ext && !has_mod && sensitive_names.iter().any(|s| fn_lower == *s) {
                // Peek next 6 lines for msg.sender authorization check
                let body_peek = lines[idx..(idx + 7).min(lines.len())].join("\n");
                if !body_peek.contains("msg.sender ==") && !body_peek.contains("hasRole(") {
                    findings.push(make_finding(
                        audit_job_id,
                        contract_id,
                        file_path,
                        line_num,
                        snippet(&lines, idx),
                        "SOL-ACCESS-CTRL-005",
                        &format!("Missing access control on privileged function `{current_fn_name}`"),
                        "Access Control",
                        "HIGH",
                        0.82,
                        "A privileged-sounding external/public function lacks an explicit role modifier or `msg.sender` authorization check in its entry guard.",
                        "Any unprivileged caller can invoke this function directly.",
                        "Unauthorized state mutation, token minting/burning, fund sweep, or contract takeover.",
                        "Restrict the function with `onlyOwner` / OpenZeppelin `AccessControl` (`onlyRole(...)`) and verify authorization before state changes.",
                    ));
                }
            }

            // Rule: Unprotected initialize()
            if fn_lower == "initialize"
                && is_public_ext
                && !current_fn_sig.contains("initializer")
            {
                let body_peek = lines[idx..(idx + 8).min(lines.len())].join("\n");
                if !body_peek.contains("initialized") {
                    findings.push(make_finding(
                        audit_job_id,
                        contract_id,
                        file_path,
                        line_num,
                        snippet(&lines, idx),
                        "SOL-UNINIT-PROXY-009",
                        "Unprotected proxy initializer function",
                        "Proxy & Upgradeability",
                        "CRITICAL",
                        0.88,
                        "`initialize` is callable externally without an `initializer` modifier or `initialized` state guard.",
                        "An attacker front-runs or re-invokes `initialize()` on a proxy or implementation contract.",
                        "Complete takeover of contract ownership or corruption of critical storage variables.",
                        "Use OpenZeppelin `Initializable` with the `initializer` modifier and call `_disableInitializers()` in the implementation constructor.",
                    ));
                }
            }
        }

        // Rule: tx.origin authorization
        if line.contains("tx.origin") {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-TX-ORIGIN-002",
                "Authorization relies on `tx.origin`",
                "Access Control",
                "HIGH",
                0.92,
                "`tx.origin` returns the original EOA that initiated the transaction, making authorization vulnerable to phishing via intermediate malicious contracts.",
                "A privileged owner interacts with an attacker contract that forwards a call to this contract.",
                "Unauthorized execution of privileged actions such as fund withdrawal or ownership transfer.",
                "Replace `tx.origin` with `msg.sender` for authorization checks.",
            ));
        }

        // Rule: External call tracking + unchecked return + delegatecall
        if ext_call_re.is_match(line) {
            current_fn_ext_call_line = Some(line_num);

            if line.contains(".delegatecall(") {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-DELEGATECALL-003",
                    "Use of `delegatecall` requires strict target & storage-layout verification",
                    "Unsafe External Call",
                    "CRITICAL",
                    0.85,
                    "`delegatecall` executes foreign bytecode within the caller's storage context.",
                    "If the target address is user-controlled or upgradeable without authorization, arbitrary storage corruption occurs.",
                    "Complete drainage of funds or permanent hijacking of contract storage.",
                    "Restrict `delegatecall` strictly to immutable/governance-approved implementation addresses and verify EIP-1967 storage slots.",
                ));
            }

            if !line.contains("(bool") && !line.contains("bool ") {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-UNCHECKED-CALL-004",
                    "Unchecked low-level call return value",
                    "Unchecked Return Value",
                    "MEDIUM",
                    0.84,
                    "Low-level `.call`/`.delegatecall`/`.staticcall` returns a boolean success flag that is not captured.",
                    "The external call reverts silently while the calling function continues execution.",
                    "Accounting desynchronization, stuck funds, or broken protocol invariants.",
                    "Capture `(bool success, ) = target.call{...}(...);` and enforce `require(success, \"call failed\");`.",
                ));
            }
        } else if let Some(call_line) = current_fn_ext_call_line {
            // CEI violation: state mutation after external call without nonReentrant
            if !current_fn_has_reentrancy_guard
                && line_num > call_line
                && state_write_re.is_match(line)
                && !line.starts_with("require(")
            {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-REENTRANCY-001",
                    &format!("Potential reentrancy (CEI violation) in `{current_fn_name}`"),
                    "Reentrancy",
                    "CRITICAL",
                    0.90,
                    &format!(
                        "State variable mutation at line {line_num} occurs after an external call at line {call_line} without a `nonReentrant` modifier."
                    ),
                    "Recipient is a contract whose fallback/receive re-enters this function before balances are updated.",
                    "Repeated drainage of contract ETH/token balances exceeding caller's recorded balance.",
                    "Apply the Checks-Effects-Interactions (CEI) pattern (update balances before external calls) and add OpenZeppelin `ReentrancyGuard` (`nonReentrant`).",
                ));
                current_fn_ext_call_line = None;
            }
        }

        // Rule: selfdestruct
        if line.contains("selfdestruct(") || line.contains("suicide(") {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-SELFDESTRUCT-006",
                "Deprecated/dangerous `selfdestruct` usage",
                "Denial of Service",
                "HIGH",
                0.95,
                "`selfdestruct` is deprecated (EIP-6780) and can permanently lock or forcibly redirect contract balances.",
                "Caller triggers `selfdestruct` via misconfigured permissions or unexpected lifecycle path.",
                "Loss of funds or permanent bricking of dependent contracts.",
                "Remove `selfdestruct` and use an explicit pause/withdrawal pattern instead.",
            ));
        }

        // Rule: Weak randomness
        if (line.contains("block.timestamp") || line.contains("blockhash(") || line.contains("block.prevrandao"))
            && (line.contains('%') || line.contains("keccak256"))
        {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-RANDOMNESS-007",
                "Predictable on-chain randomness source",
                "Insecure Randomness",
                "MEDIUM",
                0.78,
                "Block attributes (`block.timestamp`, `blockhash`, `prevrandao`) are predictable or biasable by validators/builders.",
                "Attacker or validator selects favorable block parameters or simulates outcomes.",
                "Manipulation of lottery, minting rarity, or game outcomes.",
                "Use a commit-reveal scheme or verifiable randomness (e.g., Chainlink VRF) for high-value randomness.",
            ));
        }

        // Rule: Chainlink latestRoundData without freshness check
        if line.contains("latestRoundData()") {
            let peek = lines[idx..(idx + 8).min(lines.len())].join("\n");
            if !peek.contains("updatedAt") || !peek.contains("block.timestamp") {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-ORACLE-STALE-008",
                    "Oracle `latestRoundData()` missing staleness/freshness validation",
                    "Oracle Manipulation",
                    "HIGH",
                    0.85,
                    "Price feed data is consumed from `latestRoundData()` without verifying `updatedAt` against a maximum heartbeat threshold and checking `answer > 0`.",
                    "Oracle feed stops updating or experiences L2 sequencer downtime.",
                    "Protocol uses stale or zero prices for liquidations, minting, or swaps.",
                    "Validate `answer > 0`, `updatedAt != 0`, and `block.timestamp - updatedAt <= MAX_STALENESS`.",
                ));
            }
        }

        // Rule: Unchecked arithmetic
        if line.contains("unchecked {") || line.contains("unchecked{") {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-ARITHMETIC-010",
                "Unchecked arithmetic block requires manual overflow/underflow proof",
                "Arithmetic",
                "LOW",
                0.70,
                "Solidity `unchecked` disables automatic overflow/underflow checks.",
                "Inputs reach boundary values not guarded by prior `require` checks.",
                "Silent integer wrap-around leading to accounting corruption.",
                "Ensure mathematical bounds are explicitly enforced before entering `unchecked`, or remove `unchecked` for balance arithmetic.",
            ));
        }

        // Rule: DEX spot price oracle manipulation (flash-loan risk)
        if (line.contains("getReserves()") || line.contains("slot0()"))
            && !source.contains("observe(")
        {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-FLASHLOAN-SPOT-011",
                "DEX spot price (`getReserves`/`slot0`) vulnerable to flash-loan manipulation",
                "Oracle Manipulation",
                "HIGH",
                0.83,
                "Spot reserves or instantaneous Uniswap v3 `slot0` ticks can be skewed within a single transaction using a flash loan.",
                "An attacker borrows liquidity via flash loan to move pool reserves before calling the dependent pricing/liquidation function.",
                "Arbitrary mispricing of collateral, unfair liquidations, or vault drainage.",
                "Use a time-weighted average price (TWAP via `observe()`) or a decentralized oracle feed (e.g., Chainlink) with staleness checks.",
            ));
        }

        // Rule: Signature replay / zero-address ecrecover
        if line.contains("ecrecover(") {
            let has_replay_guard = source.contains("nonce")
                || source.contains("block.chainid")
                || source.contains("DOMAIN_SEPARATOR");
            let peek = lines[idx..(idx + 6).min(lines.len())].join("\n");
            let checks_zero = peek.contains("address(0)");
            if !has_replay_guard || !checks_zero {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-SIG-REPLAY-012",
                    "Signature verification via `ecrecover` missing replay or zero-address protection",
                    "Signature & Replay",
                    "HIGH",
                    0.86,
                    "Raw `ecrecover` returns `address(0)` on invalid signatures and can be replayed across transactions or chains if nonces and `block.chainid` (EIP-712) are absent.",
                    "An attacker replays a previously captured signature or supplies malformed signature bytes resolving to `address(0)`.",
                    "Unauthorized execution of meta-transactions, permits, or voucher claims.",
                    "Use OpenZeppelin `ECDSA.recover` with EIP-712 domain separator (`block.chainid`, `address(this)`) and per-user monotonic nonces, and enforce `signer != address(0)`.",
                ));
            }
        }

        // Rule: Unbounded loop with external call / ETH transfer (DoS)
        if line.starts_with("for (") || line.starts_with("for(") {
            let loop_peek = lines[idx..(idx + 9).min(lines.len())].join("\n");
            if loop_peek.contains(".call") || loop_peek.contains(".transfer(") || loop_peek.contains(".send(") {
                findings.push(make_finding(
                    audit_job_id,
                    contract_id,
                    file_path,
                    line_num,
                    snippet(&lines, idx),
                    "SOL-DOS-LOOP-013",
                    "External call or ETH transfer inside loop risks Denial of Service",
                    "Denial of Service",
                    "MEDIUM",
                    0.78,
                    "Iterating over recipients while performing external calls or transfers allows a single reverting recipient or growing array to block execution or exceed the block gas limit.",
                    "A malicious recipient reverts in `receive()`, or the array grows unboundedly.",
                    "Permanent locking of payouts or protocol settlement functions.",
                    "Replace push-based loop payouts with a pull-payment pattern (`withdraw()`) where each recipient claims individually.",
                ));
            }
        }

        // Rule: Floating pragma
        if line.starts_with("pragma solidity ^") {
            findings.push(make_finding(
                audit_job_id,
                contract_id,
                file_path,
                line_num,
                snippet(&lines, idx),
                "SOL-FLOATING-PRAGMA-015",
                "Floating Solidity compiler pragma (`^`)",
                "Compiler Configuration",
                "LOW",
                0.70,
                "A floating pragma allows compilation with newer compiler versions that may introduce unexpected behavior differences from audited bytecode.",
                "Deployment build uses a different compiler patch/minor release than the audited test build.",
                "Subtle behavioral divergence or compiler regression in production bytecode.",
                "Lock the pragma to a specific audited compiler version (e.g., `pragma solidity 0.8.24;`).",
            ));
        }
    }

    // Contract-level Rule: Upgradeable contract missing storage gap
    if (source.contains("Upgradeable") || source.contains("Initializable"))
        && !source.contains("__gap")
    {
        findings.push(make_finding(
            audit_job_id,
            contract_id,
            file_path,
            1,
            snippet(&lines, 0),
            "SOL-STORAGE-GAP-014",
            "Upgradeable contract missing `__gap` storage layout reservation",
            "Proxy & Upgradeability",
            "MEDIUM",
            0.75,
            "Base upgradeable contracts without a `uint256[50] private __gap;` slot reservation risk storage collisions in child contracts during future upgrades.",
            "A new state variable is added to a base upgradeable contract in a subsequent implementation.",
            "Silent corruption of child contract storage slots after proxy upgrade.",
            "Add `uint256[50] private __gap;` at the end of upgradeable base contracts or adopt ERC-7201 namespaced storage layouts.",
        ));
    }

    findings
}
