use aegis_core::DependencyFinding;
use chrono::Utc;
use uuid::Uuid;

/// Analyzes submitted package.json or Cargo.toml/Cargo.lock manifests deterministically.
pub fn scan_manifest(
    project_id: &str,
    ecosystem: &str,
    manifest_content: &str,
) -> Vec<DependencyFinding> {
    let mut out = Vec::new();
    let eco = ecosystem.to_lowercase();

    if eco == "npm" || eco == "solidity" {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(manifest_content) {
            for section in ["dependencies", "devDependencies"] {
                if let Some(obj) = json.get(section).and_then(|v| v.as_object()) {
                    for (pkg, ver_val) in obj {
                        let ver = ver_val.as_str().unwrap_or("");
                        if ver == "*" || ver == "latest" || ver.starts_with("http://") || ver.starts_with("git+") {
                            out.push(DependencyFinding {
                                id: Uuid::new_v4().to_string(),
                                project_id: project_id.to_string(),
                                ecosystem: "npm".to_string(),
                                package_name: pkg.clone(),
                                version_spec: ver.to_string(),
                                classification: "UNVERIFIED_OR_UNPINNED".to_string(),
                                advisory_id: None,
                                severity: "HIGH".to_string(),
                                description: "Unpinned wildcard or remote URL dependency can silently pull compromised code.".to_string(),
                                remediation: "Pin to an exact audited semver version with lockfile integrity hashes.".to_string(),
                                scanned_at: Utc::now(),
                            });
                        } else if pkg == "@openzeppelin/contracts" && (ver.contains("4.0.") || ver.contains("4.1.") || ver.contains("4.2.") || ver.contains("3.")) {
                            out.push(DependencyFinding {
                                id: Uuid::new_v4().to_string(),
                                project_id: project_id.to_string(),
                                ecosystem: "npm".to_string(),
                                package_name: pkg.clone(),
                                version_spec: ver.to_string(),
                                classification: "KNOWN_VULNERABLE".to_string(),
                                advisory_id: Some("GHSA-OZ-LEGACY".to_string()),
                                severity: "HIGH".to_string(),
                                description: "Legacy OpenZeppelin Contracts version has known historical advisories (e.g., Governor/ECDSA/Merkle/ERC2771 fixes in newer releases).".to_string(),
                                remediation: "Upgrade `@openzeppelin/contracts` to a maintained 4.9.x or 5.x release.".to_string(),
                                scanned_at: Utc::now(),
                            });
                        }
                    }
                }
            }
        }
    } else if eco == "cargo" || eco == "rust" {
        for line in manifest_content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || !trimmed.contains('=') {
                continue;
            }
            if trimmed.contains("git =") && !trimmed.contains("rev =") {
                let pkg = trimmed.split('=').next().unwrap_or("unknown").trim();
                out.push(DependencyFinding {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    ecosystem: "cargo".to_string(),
                    package_name: pkg.to_string(),
                    version_spec: "git-unpinned".to_string(),
                    classification: "SUSPICIOUS_OR_UNPINNED".to_string(),
                    advisory_id: None,
                    severity: "MEDIUM".to_string(),
                    description: "Cargo git dependency without a pinned `rev` commit hash.".to_string(),
                    remediation: "Pin git dependencies to an explicit commit `rev` or use crates.io versioned releases.".to_string(),
                    scanned_at: Utc::now(),
                });
            }
            if trimmed.contains("anchor-lang") && (trimmed.contains("0.24") || trimmed.contains("0.25") || trimmed.contains("0.26")) {
                out.push(DependencyFinding {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    ecosystem: "cargo".to_string(),
                    package_name: "anchor-lang".to_string(),
                    version_spec: trimmed.to_string(),
                    classification: "UNMAINTAINED_OR_OUTDATED".to_string(),
                    advisory_id: None,
                    severity: "MEDIUM".to_string(),
                    description: "Outdated `anchor-lang` version lacks newer account constraint and security fixes.".to_string(),
                    remediation: "Upgrade to a maintained `anchor-lang` release (>= 0.29 / 0.30).".to_string(),
                    scanned_at: Utc::now(),
                });
            }
        }
    }

    out
}
