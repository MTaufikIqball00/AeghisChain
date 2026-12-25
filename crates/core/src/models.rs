use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Admin,
    Auditor,
    Responder,
    Viewer,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Admin => "ADMIN",
            Role::Auditor => "AUDITOR",
            Role::Responder => "RESPONDER",
            Role::Viewer => "VIEWER",
        }
    }

    pub fn from_str_checked(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "ADMIN" => Some(Role::Admin),
            "AUDITOR" => Some(Role::Auditor),
            "RESPONDER" => Some(Role::Responder),
            "VIEWER" => Some(Role::Viewer),
            _ => None,
        }
    }

    pub fn can_write_audits(&self) -> bool {
        matches!(self, Role::Admin | Role::Auditor | Role::Responder)
    }

    pub fn can_approve_incidents(&self) -> bool {
        matches!(self, Role::Admin | Role::Responder)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Detected,
    NeedsReview,
    ReproducedLocally,
    Verified,
    FalsePositive,
    Fixed,
    RegressionTested,
}

impl VerificationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Detected => "DETECTED",
            Self::NeedsReview => "NEEDS_REVIEW",
            Self::ReproducedLocally => "REPRODUCED_LOCALLY",
            Self::Verified => "VERIFIED",
            Self::FalsePositive => "FALSE_POSITIVE",
            Self::Fixed => "FIXED",
            Self::RegressionTested => "REGRESSION_TESTED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
            Self::Informational => "INFORMATIONAL",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContractLanguage {
    Solidity,
    RustSolana,
    RustAnchor,
    RustCosmWasm,
    RustUnsupported,
}

impl ContractLanguage {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Solidity => "SOLIDITY",
            Self::RustSolana => "RUST_SOLANA",
            Self::RustAnchor => "RUST_ANCHOR",
            Self::RustCosmWasm => "RUST_COSMWASM",
            Self::RustUnsupported => "RUST_UNSUPPORTED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub network: String,
    pub repository_url: Option<String>,
    pub owner_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractRecord {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub language: String,
    pub framework: String,
    pub filename: String,
    pub source_code: String,
    pub source_sha256: String,
    pub deployed_address: Option<String>,
    pub chain_id: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditJob {
    pub id: String,
    pub contract_id: String,
    pub status: String,
    pub analyzers_run: String,
    pub ai_assisted: bool,
    pub ai_provider_status: String,
    pub findings_count: i64,
    pub summary: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub audit_job_id: String,
    pub contract_id: String,
    pub rule_id: String,
    pub title: String,
    pub category: String,
    pub severity: String,
    pub confidence: f64,
    pub verification_status: String,
    pub file_path: String,
    pub line_start: i64,
    pub line_end: i64,
    pub evidence_snippet: String,
    pub explanation: String,
    pub attack_preconditions: String,
    pub potential_impact: String,
    pub remediation: String,
    pub source_tool: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyFinding {
    pub id: String,
    pub project_id: String,
    pub ecosystem: String,
    pub package_name: String,
    pub version_spec: String,
    pub classification: String,
    pub advisory_id: Option<String>,
    pub severity: String,
    pub description: String,
    pub remediation: String,
    pub scanned_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyObservation {
    pub id: String,
    pub contract_id: Option<String>,
    pub address: String,
    pub network: String,
    pub proxy_pattern: String,
    pub implementation_address: Option<String>,
    pub admin_address: Option<String>,
    pub initialized_state: String,
    pub risk_notes: String,
    pub provenance: String,
    pub observed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleObservation {
    pub id: String,
    pub project_id: Option<String>,
    pub feed_name: String,
    pub feed_address: String,
    pub network: String,
    pub latest_answer: Option<String>,
    pub decimals: Option<i64>,
    pub updated_at_epoch: Option<i64>,
    pub staleness_seconds: Option<i64>,
    pub status: String,
    pub risk_notes: String,
    pub provenance: String,
    pub observed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvariantDef {
    pub id: String,
    pub contract_id: String,
    pub name: String,
    pub property_expression: String,
    pub rationale: String,
    pub status: String,
    pub last_result: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationRun {
    pub id: String,
    pub contract_id: String,
    pub finding_id: Option<String>,
    pub mode: String,
    pub sandbox_type: String,
    pub network_isolated: bool,
    pub status: String,
    pub reproduced: bool,
    pub duration_ms: i64,
    pub execution_log: String,
    pub state_diff_json: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoredAddress {
    pub id: String,
    pub project_id: Option<String>,
    pub label: String,
    pub address: String,
    pub network: String,
    pub watch_type: String,
    pub alert_threshold_wei: String,
    pub active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionEvent {
    pub id: String,
    pub network: String,
    pub tx_hash: String,
    pub block_number: Option<i64>,
    pub from_address: String,
    pub to_address: Option<String>,
    pub value_wei: String,
    pub visibility_scope: String,
    pub risk_score: i64,
    pub risk_reasons: String,
    pub provenance: String,
    pub observed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicRelationship {
    pub id: String,
    pub source_address: String,
    pub source_type: String,
    pub target_address: String,
    pub target_type: String,
    pub relation_type: String,
    pub confidence_label: String,
    pub evidence: String,
    pub provenance: String,
    pub observed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub severity: String,
    pub status: String,
    pub affected_contracts: String,
    pub root_cause: String,
    pub evidence_summary: String,
    pub containment_plan: String,
    pub timeline_json: String,
    pub human_approval_required: bool,
    pub approved_by: Option<String>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchProposal {
    pub id: String,
    pub incident_id: Option<String>,
    pub finding_id: Option<String>,
    pub contract_id: String,
    pub title: String,
    pub unified_diff: String,
    pub regression_test_code: String,
    pub status: String,
    pub reviewed_by: Option<String>,
    pub review_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: String,
    pub actor_id: Option<String>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub details: String,
    pub created_at: DateTime<Utc>,
}
