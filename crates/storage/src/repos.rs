use crate::Database;
use aegis_core::{
    AppError, AppResult, AuditJob, DependencyFinding, Finding, ForensicRelationship, Incident,
    InvariantDef, MonitoredAddress, OracleObservation, PatchProposal, ProxyObservation,
    SimulationRun, TransactionEvent,
};
use chrono::{DateTime, Utc};
use sqlx::Row;

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

impl Database {
    // --- Audit Jobs & Findings ---

    pub async fn insert_audit_job(&self, job: &AuditJob) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO audit_jobs (id, contract_id, status, analyzers_run, ai_assisted, ai_provider_status, findings_count, summary, started_at, completed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&job.id)
        .bind(&job.contract_id)
        .bind(&job.status)
        .bind(&job.analyzers_run)
        .bind(if job.ai_assisted { 1 } else { 0 })
        .bind(&job.ai_provider_status)
        .bind(job.findings_count)
        .bind(&job.summary)
        .bind(job.started_at.to_rfc3339())
        .bind(job.completed_at.map(|d| d.to_rfc3339()))
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_audit_jobs(&self, limit: i64) -> AppResult<Vec<AuditJob>> {
        let rows = sqlx::query(
            "SELECT id, contract_id, status, analyzers_run, ai_assisted, ai_provider_status, findings_count, summary, started_at, completed_at FROM audit_jobs ORDER BY started_at DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let s_raw: String = r.get("started_at");
                let c_raw: Option<String> = r.get("completed_at");
                let ai_int: i64 = r.get("ai_assisted");
                AuditJob {
                    id: r.get("id"),
                    contract_id: r.get("contract_id"),
                    status: r.get("status"),
                    analyzers_run: r.get("analyzers_run"),
                    ai_assisted: ai_int != 0,
                    ai_provider_status: r.get("ai_provider_status"),
                    findings_count: r.get("findings_count"),
                    summary: r.get("summary"),
                    started_at: parse_dt(&s_raw),
                    completed_at: c_raw.as_deref().map(parse_dt),
                }
            })
            .collect())
    }

    pub async fn insert_findings(&self, findings: &[Finding]) -> AppResult<()> {
        for f in findings {
            sqlx::query(
                "INSERT INTO findings (id, audit_job_id, contract_id, rule_id, title, category, severity, confidence, verification_status, file_path, line_start, line_end, evidence_snippet, explanation, attack_preconditions, potential_impact, remediation, source_tool, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&f.id)
            .bind(&f.audit_job_id)
            .bind(&f.contract_id)
            .bind(&f.rule_id)
            .bind(&f.title)
            .bind(&f.category)
            .bind(&f.severity)
            .bind(f.confidence)
            .bind(&f.verification_status)
            .bind(&f.file_path)
            .bind(f.line_start)
            .bind(f.line_end)
            .bind(&f.evidence_snippet)
            .bind(&f.explanation)
            .bind(&f.attack_preconditions)
            .bind(&f.potential_impact)
            .bind(&f.remediation)
            .bind(&f.source_tool)
            .bind(f.created_at.to_rfc3339())
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_findings(
        &self,
        contract_id: Option<&str>,
        severity: Option<&str>,
        limit: i64,
    ) -> AppResult<Vec<Finding>> {
        let rows = match (contract_id, severity) {
            (Some(cid), Some(sev)) => {
                sqlx::query("SELECT * FROM findings WHERE contract_id = ? AND severity = ? ORDER BY created_at DESC LIMIT ?")
                    .bind(cid)
                    .bind(sev)
                    .bind(limit)
                    .fetch_all(self.pool())
                    .await
            }
            (Some(cid), None) => {
                sqlx::query("SELECT * FROM findings WHERE contract_id = ? ORDER BY created_at DESC LIMIT ?")
                    .bind(cid)
                    .bind(limit)
                    .fetch_all(self.pool())
                    .await
            }
            (None, Some(sev)) => {
                sqlx::query("SELECT * FROM findings WHERE severity = ? ORDER BY created_at DESC LIMIT ?")
                    .bind(sev)
                    .bind(limit)
                    .fetch_all(self.pool())
                    .await
            }
            (None, None) => {
                sqlx::query("SELECT * FROM findings ORDER BY created_at DESC LIMIT ?")
                    .bind(limit)
                    .fetch_all(self.pool())
                    .await
            }
        }
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_finding).collect())
    }

    pub async fn get_finding(&self, id: &str) -> AppResult<Option<Finding>> {
        let row = sqlx::query("SELECT * FROM findings WHERE id = ?")
            .bind(id)
            .fetch_optional(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(row.map(row_to_finding))
    }

    pub async fn update_finding_status(&self, id: &str, status: &str) -> AppResult<()> {
        sqlx::query("UPDATE findings SET verification_status = ? WHERE id = ?")
            .bind(status)
            .bind(id)
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // --- Dependencies ---

    pub async fn insert_dependencies(&self, items: &[DependencyFinding]) -> AppResult<()> {
        for d in items {
            sqlx::query(
                "INSERT INTO dependencies (id, project_id, ecosystem, package_name, version_spec, classification, advisory_id, severity, description, remediation, scanned_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&d.id)
            .bind(&d.project_id)
            .bind(&d.ecosystem)
            .bind(&d.package_name)
            .bind(&d.version_spec)
            .bind(&d.classification)
            .bind(&d.advisory_id)
            .bind(&d.severity)
            .bind(&d.description)
            .bind(&d.remediation)
            .bind(d.scanned_at.to_rfc3339())
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_dependencies(&self, limit: i64) -> AppResult<Vec<DependencyFinding>> {
        let rows = sqlx::query("SELECT * FROM dependencies ORDER BY scanned_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let s: String = r.get("scanned_at");
                DependencyFinding {
                    id: r.get("id"),
                    project_id: r.get("project_id"),
                    ecosystem: r.get("ecosystem"),
                    package_name: r.get("package_name"),
                    version_spec: r.get("version_spec"),
                    classification: r.get("classification"),
                    advisory_id: r.get("advisory_id"),
                    severity: r.get("severity"),
                    description: r.get("description"),
                    remediation: r.get("remediation"),
                    scanned_at: parse_dt(&s),
                }
            })
            .collect())
    }

    // --- Proxies & Oracles ---

    pub async fn insert_proxy_observation(&self, obs: &ProxyObservation) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO proxy_observations (id, contract_id, address, network, proxy_pattern, implementation_address, admin_address, initialized_state, risk_notes, provenance, observed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&obs.id)
        .bind(&obs.contract_id)
        .bind(&obs.address)
        .bind(&obs.network)
        .bind(&obs.proxy_pattern)
        .bind(&obs.implementation_address)
        .bind(&obs.admin_address)
        .bind(&obs.initialized_state)
        .bind(&obs.risk_notes)
        .bind(&obs.provenance)
        .bind(obs.observed_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_proxy_observations(&self, limit: i64) -> AppResult<Vec<ProxyObservation>> {
        let rows = sqlx::query("SELECT * FROM proxy_observations ORDER BY observed_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let o: String = r.get("observed_at");
                ProxyObservation {
                    id: r.get("id"),
                    contract_id: r.get("contract_id"),
                    address: r.get("address"),
                    network: r.get("network"),
                    proxy_pattern: r.get("proxy_pattern"),
                    implementation_address: r.get("implementation_address"),
                    admin_address: r.get("admin_address"),
                    initialized_state: r.get("initialized_state"),
                    risk_notes: r.get("risk_notes"),
                    provenance: r.get("provenance"),
                    observed_at: parse_dt(&o),
                }
            })
            .collect())
    }

    pub async fn insert_oracle_observation(&self, obs: &OracleObservation) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO oracle_observations (id, project_id, feed_name, feed_address, network, latest_answer, decimals, updated_at_epoch, staleness_seconds, status, risk_notes, provenance, observed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&obs.id)
        .bind(&obs.project_id)
        .bind(&obs.feed_name)
        .bind(&obs.feed_address)
        .bind(&obs.network)
        .bind(&obs.latest_answer)
        .bind(obs.decimals)
        .bind(obs.updated_at_epoch)
        .bind(obs.staleness_seconds)
        .bind(&obs.status)
        .bind(&obs.risk_notes)
        .bind(&obs.provenance)
        .bind(obs.observed_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_oracle_observations(&self, limit: i64) -> AppResult<Vec<OracleObservation>> {
        let rows = sqlx::query("SELECT * FROM oracle_observations ORDER BY observed_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let o: String = r.get("observed_at");
                OracleObservation {
                    id: r.get("id"),
                    project_id: r.get("project_id"),
                    feed_name: r.get("feed_name"),
                    feed_address: r.get("feed_address"),
                    network: r.get("network"),
                    latest_answer: r.get("latest_answer"),
                    decimals: r.get("decimals"),
                    updated_at_epoch: r.get("updated_at_epoch"),
                    staleness_seconds: r.get("staleness_seconds"),
                    status: r.get("status"),
                    risk_notes: r.get("risk_notes"),
                    provenance: r.get("provenance"),
                    observed_at: parse_dt(&o),
                }
            })
            .collect())
    }

    // --- Invariants & Simulations ---

    pub async fn insert_invariants(&self, items: &[InvariantDef]) -> AppResult<()> {
        for inv in items {
            sqlx::query(
                "INSERT INTO invariants (id, contract_id, name, property_expression, rationale, status, last_result, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&inv.id)
            .bind(&inv.contract_id)
            .bind(&inv.name)
            .bind(&inv.property_expression)
            .bind(&inv.rationale)
            .bind(&inv.status)
            .bind(&inv.last_result)
            .bind(inv.created_at.to_rfc3339())
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_invariants(&self, limit: i64) -> AppResult<Vec<InvariantDef>> {
        let rows = sqlx::query("SELECT * FROM invariants ORDER BY created_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                InvariantDef {
                    id: r.get("id"),
                    contract_id: r.get("contract_id"),
                    name: r.get("name"),
                    property_expression: r.get("property_expression"),
                    rationale: r.get("rationale"),
                    status: r.get("status"),
                    last_result: r.get("last_result"),
                    created_at: parse_dt(&c),
                }
            })
            .collect())
    }

    pub async fn insert_simulation_run(&self, sim: &SimulationRun) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO simulation_runs (id, contract_id, finding_id, mode, sandbox_type, network_isolated, status, reproduced, duration_ms, execution_log, state_diff_json, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&sim.id)
        .bind(&sim.contract_id)
        .bind(&sim.finding_id)
        .bind(&sim.mode)
        .bind(&sim.sandbox_type)
        .bind(if sim.network_isolated { 1 } else { 0 })
        .bind(&sim.status)
        .bind(if sim.reproduced { 1 } else { 0 })
        .bind(sim.duration_ms)
        .bind(&sim.execution_log)
        .bind(&sim.state_diff_json)
        .bind(sim.created_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_simulation_runs(&self, limit: i64) -> AppResult<Vec<SimulationRun>> {
        let rows = sqlx::query("SELECT * FROM simulation_runs ORDER BY created_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                let iso: i64 = r.get("network_isolated");
                let rep: i64 = r.get("reproduced");
                SimulationRun {
                    id: r.get("id"),
                    contract_id: r.get("contract_id"),
                    finding_id: r.get("finding_id"),
                    mode: r.get("mode"),
                    sandbox_type: r.get("sandbox_type"),
                    network_isolated: iso != 0,
                    status: r.get("status"),
                    reproduced: rep != 0,
                    duration_ms: r.get("duration_ms"),
                    execution_log: r.get("execution_log"),
                    state_diff_json: r.get("state_diff_json"),
                    created_at: parse_dt(&c),
                }
            })
            .collect())
    }

    // --- Monitoring & Transactions ---

    pub async fn insert_monitored_address(&self, m: &MonitoredAddress) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO monitored_addresses (id, project_id, label, address, network, watch_type, alert_threshold_wei, active, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&m.id)
        .bind(&m.project_id)
        .bind(&m.label)
        .bind(&m.address)
        .bind(&m.network)
        .bind(&m.watch_type)
        .bind(&m.alert_threshold_wei)
        .bind(if m.active { 1 } else { 0 })
        .bind(m.created_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_monitored_addresses(&self) -> AppResult<Vec<MonitoredAddress>> {
        let rows = sqlx::query("SELECT * FROM monitored_addresses ORDER BY created_at DESC")
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                let act: i64 = r.get("active");
                MonitoredAddress {
                    id: r.get("id"),
                    project_id: r.get("project_id"),
                    label: r.get("label"),
                    address: r.get("address"),
                    network: r.get("network"),
                    watch_type: r.get("watch_type"),
                    alert_threshold_wei: r.get("alert_threshold_wei"),
                    active: act != 0,
                    created_at: parse_dt(&c),
                }
            })
            .collect())
    }

    pub async fn insert_transaction_events(&self, txs: &[TransactionEvent]) -> AppResult<()> {
        for t in txs {
            sqlx::query(
                "INSERT INTO transaction_events (id, network, tx_hash, block_number, from_address, to_address, value_wei, visibility_scope, risk_score, risk_reasons, provenance, observed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&t.id)
            .bind(&t.network)
            .bind(&t.tx_hash)
            .bind(t.block_number)
            .bind(&t.from_address)
            .bind(&t.to_address)
            .bind(&t.value_wei)
            .bind(&t.visibility_scope)
            .bind(t.risk_score)
            .bind(&t.risk_reasons)
            .bind(&t.provenance)
            .bind(t.observed_at.to_rfc3339())
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_transaction_events(
        &self,
        scope: Option<&str>,
        limit: i64,
    ) -> AppResult<Vec<TransactionEvent>> {
        let rows = if let Some(sc) = scope {
            sqlx::query("SELECT * FROM transaction_events WHERE visibility_scope = ? ORDER BY observed_at DESC LIMIT ?")
                .bind(sc)
                .bind(limit)
                .fetch_all(self.pool())
                .await
        } else {
            sqlx::query("SELECT * FROM transaction_events ORDER BY observed_at DESC LIMIT ?")
                .bind(limit)
                .fetch_all(self.pool())
                .await
        }
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let o: String = r.get("observed_at");
                TransactionEvent {
                    id: r.get("id"),
                    network: r.get("network"),
                    tx_hash: r.get("tx_hash"),
                    block_number: r.get("block_number"),
                    from_address: r.get("from_address"),
                    to_address: r.get("to_address"),
                    value_wei: r.get("value_wei"),
                    visibility_scope: r.get("visibility_scope"),
                    risk_score: r.get("risk_score"),
                    risk_reasons: r.get("risk_reasons"),
                    provenance: r.get("provenance"),
                    observed_at: parse_dt(&o),
                }
            })
            .collect())
    }

    // --- Forensics ---

    pub async fn insert_forensic_relationships(
        &self,
        rels: &[ForensicRelationship],
    ) -> AppResult<()> {
        for r in rels {
            sqlx::query(
                "INSERT INTO forensic_relationships (id, source_address, source_type, target_address, target_type, relation_type, confidence_label, evidence, provenance, observed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&r.id)
            .bind(&r.source_address)
            .bind(&r.source_type)
            .bind(&r.target_address)
            .bind(&r.target_type)
            .bind(&r.relation_type)
            .bind(&r.confidence_label)
            .bind(&r.evidence)
            .bind(&r.provenance)
            .bind(r.observed_at.to_rfc3339())
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_forensic_relationships(
        &self,
        limit: i64,
    ) -> AppResult<Vec<ForensicRelationship>> {
        let rows =
            sqlx::query("SELECT * FROM forensic_relationships ORDER BY observed_at DESC LIMIT ?")
                .bind(limit)
                .fetch_all(self.pool())
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let o: String = r.get("observed_at");
                ForensicRelationship {
                    id: r.get("id"),
                    source_address: r.get("source_address"),
                    source_type: r.get("source_type"),
                    target_address: r.get("target_address"),
                    target_type: r.get("target_type"),
                    relation_type: r.get("relation_type"),
                    confidence_label: r.get("confidence_label"),
                    evidence: r.get("evidence"),
                    provenance: r.get("provenance"),
                    observed_at: parse_dt(&o),
                }
            })
            .collect())
    }

    // --- Incidents & Patch Proposals ---

    pub async fn insert_incident(&self, inc: &Incident) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO incidents (id, project_id, title, severity, status, affected_contracts, root_cause, evidence_summary, containment_plan, timeline_json, human_approval_required, approved_by, approved_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&inc.id)
        .bind(&inc.project_id)
        .bind(&inc.title)
        .bind(&inc.severity)
        .bind(&inc.status)
        .bind(&inc.affected_contracts)
        .bind(&inc.root_cause)
        .bind(&inc.evidence_summary)
        .bind(&inc.containment_plan)
        .bind(&inc.timeline_json)
        .bind(if inc.human_approval_required { 1 } else { 0 })
        .bind(&inc.approved_by)
        .bind(inc.approved_at.map(|d| d.to_rfc3339()))
        .bind(inc.created_at.to_rfc3339())
        .bind(inc.updated_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_incidents(&self, limit: i64) -> AppResult<Vec<Incident>> {
        let rows = sqlx::query("SELECT * FROM incidents ORDER BY created_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                let u: String = r.get("updated_at");
                let a: Option<String> = r.get("approved_at");
                let req_int: i64 = r.get("human_approval_required");
                Incident {
                    id: r.get("id"),
                    project_id: r.get("project_id"),
                    title: r.get("title"),
                    severity: r.get("severity"),
                    status: r.get("status"),
                    affected_contracts: r.get("affected_contracts"),
                    root_cause: r.get("root_cause"),
                    evidence_summary: r.get("evidence_summary"),
                    containment_plan: r.get("containment_plan"),
                    timeline_json: r.get("timeline_json"),
                    human_approval_required: req_int != 0,
                    approved_by: r.get("approved_by"),
                    approved_at: a.as_deref().map(parse_dt),
                    created_at: parse_dt(&c),
                    updated_at: parse_dt(&u),
                }
            })
            .collect())
    }

    pub async fn approve_incident(&self, id: &str, approver_email: &str) -> AppResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE incidents SET status = 'APPROVED_FOR_CONTAINMENT', approved_by = ?, approved_at = ?, updated_at = ? WHERE id = ?",
        )
        .bind(approver_email)
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn insert_patch_proposal(&self, p: &PatchProposal) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO patch_proposals (id, incident_id, finding_id, contract_id, title, unified_diff, regression_test_code, status, reviewed_by, review_notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&p.id)
        .bind(&p.incident_id)
        .bind(&p.finding_id)
        .bind(&p.contract_id)
        .bind(&p.title)
        .bind(&p.unified_diff)
        .bind(&p.regression_test_code)
        .bind(&p.status)
        .bind(&p.reviewed_by)
        .bind(&p.review_notes)
        .bind(p.created_at.to_rfc3339())
        .bind(p.updated_at.to_rfc3339())
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn list_patch_proposals(&self, limit: i64) -> AppResult<Vec<PatchProposal>> {
        let rows = sqlx::query("SELECT * FROM patch_proposals ORDER BY created_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                let u: String = r.get("updated_at");
                PatchProposal {
                    id: r.get("id"),
                    incident_id: r.get("incident_id"),
                    finding_id: r.get("finding_id"),
                    contract_id: r.get("contract_id"),
                    title: r.get("title"),
                    unified_diff: r.get("unified_diff"),
                    regression_test_code: r.get("regression_test_code"),
                    status: r.get("status"),
                    reviewed_by: r.get("reviewed_by"),
                    review_notes: r.get("review_notes"),
                    created_at: parse_dt(&c),
                    updated_at: parse_dt(&u),
                }
            })
            .collect())
    }

    pub async fn review_patch_proposal(
        &self,
        id: &str,
        status: &str,
        reviewer: &str,
        notes: &str,
    ) -> AppResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE patch_proposals SET status = ?, reviewed_by = ?, review_notes = ?, updated_at = ? WHERE id = ?",
        )
        .bind(status)
        .bind(reviewer)
        .bind(notes)
        .bind(&now)
        .bind(id)
        .execute(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    // --- Analytics & Lifecycle Management ---

    pub async fn findings_summary(&self) -> AppResult<serde_json::Value> {
        let sev_rows = sqlx::query("SELECT severity, COUNT(*) as cnt FROM findings GROUP BY severity")
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut by_severity = serde_json::Map::new();
        for key in ["CRITICAL", "HIGH", "MEDIUM", "LOW", "INFORMATIONAL"] {
            by_severity.insert(key.to_string(), serde_json::Value::from(0i64));
        }
        let mut total = 0i64;
        for r in sev_rows {
            let sev: String = r.get("severity");
            let cnt: i64 = r.get("cnt");
            total += cnt;
            by_severity.insert(sev, serde_json::Value::from(cnt));
        }

        let status_rows = sqlx::query(
            "SELECT verification_status, COUNT(*) as cnt FROM findings GROUP BY verification_status",
        )
        .fetch_all(self.pool())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;

        let mut by_status = serde_json::Map::new();
        for key in [
            "DETECTED",
            "NEEDS_REVIEW",
            "REPRODUCED_LOCALLY",
            "VERIFIED",
            "FALSE_POSITIVE",
            "FIXED",
            "REGRESSION_TESTED",
        ] {
            by_status.insert(key.to_string(), serde_json::Value::from(0i64));
        }
        for r in status_rows {
            let st: String = r.get("verification_status");
            let cnt: i64 = r.get("cnt");
            by_status.insert(st, serde_json::Value::from(cnt));
        }

        Ok(serde_json::json!({
            "total": total,
            "by_severity": by_severity,
            "by_status": by_status
        }))
    }

    pub async fn list_invariants_for_contract(&self, contract_id: &str) -> AppResult<Vec<InvariantDef>> {
        let rows = sqlx::query("SELECT * FROM invariants WHERE contract_id = ? ORDER BY created_at DESC")
            .bind(contract_id)
            .fetch_all(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| {
                let c: String = r.get("created_at");
                InvariantDef {
                    id: r.get("id"),
                    contract_id: r.get("contract_id"),
                    name: r.get("name"),
                    property_expression: r.get("property_expression"),
                    rationale: r.get("rationale"),
                    status: r.get("status"),
                    last_result: r.get("last_result"),
                    created_at: parse_dt(&c),
                }
            })
            .collect())
    }

    pub async fn delete_project(&self, id: &str) -> AppResult<u64> {
        let res = sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(id)
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(res.rows_affected())
    }

    pub async fn delete_monitored_address(&self, id: &str) -> AppResult<u64> {
        let res = sqlx::query("DELETE FROM monitored_addresses WHERE id = ?")
            .bind(id)
            .execute(self.pool())
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(res.rows_affected())
    }
}

fn row_to_finding(r: sqlx::sqlite::SqliteRow) -> Finding {
    let c: String = r.get("created_at");
    Finding {
        id: r.get("id"),
        audit_job_id: r.get("audit_job_id"),
        contract_id: r.get("contract_id"),
        rule_id: r.get("rule_id"),
        title: r.get("title"),
        category: r.get("category"),
        severity: r.get("severity"),
        confidence: r.get("confidence"),
        verification_status: r.get("verification_status"),
        file_path: r.get("file_path"),
        line_start: r.get("line_start"),
        line_end: r.get("line_end"),
        evidence_snippet: r.get("evidence_snippet"),
        explanation: r.get("explanation"),
        attack_preconditions: r.get("attack_preconditions"),
        potential_impact: r.get("potential_impact"),
        remediation: r.get("remediation"),
        source_tool: r.get("source_tool"),
        created_at: parse_dt(&c),
    }
}
