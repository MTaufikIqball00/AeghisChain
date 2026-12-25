PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY NOT NULL,
    email TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'AUDITOR',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    network TEXT NOT NULL DEFAULT 'ethereum-sepolia',
    repository_url TEXT,
    owner_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_projects_owner ON projects(owner_id);

CREATE TABLE IF NOT EXISTS contracts (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    language TEXT NOT NULL,
    framework TEXT NOT NULL,
    filename TEXT NOT NULL,
    source_code TEXT NOT NULL,
    source_sha256 TEXT NOT NULL,
    deployed_address TEXT,
    chain_id INTEGER,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_contracts_project ON contracts(project_id);

CREATE TABLE IF NOT EXISTS audit_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    contract_id TEXT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    status TEXT NOT NULL,
    analyzers_run TEXT NOT NULL,
    ai_assisted INTEGER NOT NULL DEFAULT 0,
    ai_provider_status TEXT NOT NULL DEFAULT 'DISABLED',
    findings_count INTEGER NOT NULL DEFAULT 0,
    summary TEXT NOT NULL DEFAULT '',
    started_at TEXT NOT NULL,
    completed_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_audit_jobs_contract ON audit_jobs(contract_id);

CREATE TABLE IF NOT EXISTS findings (
    id TEXT PRIMARY KEY NOT NULL,
    audit_job_id TEXT NOT NULL REFERENCES audit_jobs(id) ON DELETE CASCADE,
    contract_id TEXT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    rule_id TEXT NOT NULL,
    title TEXT NOT NULL,
    category TEXT NOT NULL,
    severity TEXT NOT NULL,
    confidence REAL NOT NULL,
    verification_status TEXT NOT NULL DEFAULT 'DETECTED',
    file_path TEXT NOT NULL,
    line_start INTEGER NOT NULL,
    line_end INTEGER NOT NULL,
    evidence_snippet TEXT NOT NULL,
    explanation TEXT NOT NULL,
    attack_preconditions TEXT NOT NULL,
    potential_impact TEXT NOT NULL,
    remediation TEXT NOT NULL,
    source_tool TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_findings_contract ON findings(contract_id);
CREATE INDEX IF NOT EXISTS idx_findings_severity ON findings(severity);

CREATE TABLE IF NOT EXISTS dependencies (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    ecosystem TEXT NOT NULL,
    package_name TEXT NOT NULL,
    version_spec TEXT NOT NULL,
    classification TEXT NOT NULL,
    advisory_id TEXT,
    severity TEXT NOT NULL,
    description TEXT NOT NULL,
    remediation TEXT NOT NULL,
    scanned_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_dependencies_project ON dependencies(project_id);

CREATE TABLE IF NOT EXISTS proxy_observations (
    id TEXT PRIMARY KEY NOT NULL,
    contract_id TEXT REFERENCES contracts(id) ON DELETE SET NULL,
    address TEXT NOT NULL,
    network TEXT NOT NULL,
    proxy_pattern TEXT NOT NULL,
    implementation_address TEXT,
    admin_address TEXT,
    initialized_state TEXT NOT NULL,
    risk_notes TEXT NOT NULL,
    provenance TEXT NOT NULL,
    observed_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS oracle_observations (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    feed_name TEXT NOT NULL,
    feed_address TEXT NOT NULL,
    network TEXT NOT NULL,
    latest_answer TEXT,
    decimals INTEGER,
    updated_at_epoch INTEGER,
    staleness_seconds INTEGER,
    status TEXT NOT NULL,
    risk_notes TEXT NOT NULL,
    provenance TEXT NOT NULL,
    observed_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS invariants (
    id TEXT PRIMARY KEY NOT NULL,
    contract_id TEXT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    property_expression TEXT NOT NULL,
    rationale TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'CANDIDATE',
    last_result TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS simulation_runs (
    id TEXT PRIMARY KEY NOT NULL,
    contract_id TEXT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    finding_id TEXT REFERENCES findings(id) ON DELETE SET NULL,
    mode TEXT NOT NULL,
    sandbox_type TEXT NOT NULL,
    network_isolated INTEGER NOT NULL DEFAULT 1,
    status TEXT NOT NULL,
    reproduced INTEGER NOT NULL DEFAULT 0,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    execution_log TEXT NOT NULL,
    state_diff_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS monitored_addresses (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    label TEXT NOT NULL,
    address TEXT NOT NULL,
    network TEXT NOT NULL,
    watch_type TEXT NOT NULL,
    alert_threshold_wei TEXT NOT NULL DEFAULT '0',
    active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS transaction_events (
    id TEXT PRIMARY KEY NOT NULL,
    network TEXT NOT NULL,
    tx_hash TEXT NOT NULL,
    block_number INTEGER,
    from_address TEXT NOT NULL,
    to_address TEXT,
    value_wei TEXT NOT NULL,
    visibility_scope TEXT NOT NULL,
    risk_score INTEGER NOT NULL DEFAULT 0,
    risk_reasons TEXT NOT NULL DEFAULT '[]',
    provenance TEXT NOT NULL,
    observed_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tx_events_hash ON transaction_events(tx_hash);

CREATE TABLE IF NOT EXISTS forensic_relationships (
    id TEXT PRIMARY KEY NOT NULL,
    source_address TEXT NOT NULL,
    source_type TEXT NOT NULL,
    target_address TEXT NOT NULL,
    target_type TEXT NOT NULL,
    relation_type TEXT NOT NULL,
    confidence_label TEXT NOT NULL,
    evidence TEXT NOT NULL,
    provenance TEXT NOT NULL,
    observed_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_forensic_src ON forensic_relationships(source_address);
CREATE INDEX IF NOT EXISTS idx_forensic_dst ON forensic_relationships(target_address);

CREATE TABLE IF NOT EXISTS incidents (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    severity TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'OPEN',
    affected_contracts TEXT NOT NULL DEFAULT '[]',
    root_cause TEXT NOT NULL DEFAULT '',
    evidence_summary TEXT NOT NULL DEFAULT '',
    containment_plan TEXT NOT NULL DEFAULT '',
    timeline_json TEXT NOT NULL DEFAULT '[]',
    human_approval_required INTEGER NOT NULL DEFAULT 1,
    approved_by TEXT,
    approved_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS patch_proposals (
    id TEXT PRIMARY KEY NOT NULL,
    incident_id TEXT REFERENCES incidents(id) ON DELETE SET NULL,
    finding_id TEXT REFERENCES findings(id) ON DELETE SET NULL,
    contract_id TEXT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    unified_diff TEXT NOT NULL,
    regression_test_code TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'DRAFT',
    reviewed_by TEXT,
    review_notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id TEXT PRIMARY KEY NOT NULL,
    actor_id TEXT,
    action TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id TEXT,
    details TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_audit_logs_created ON audit_logs(created_at);
