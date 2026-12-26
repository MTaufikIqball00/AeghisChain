use crate::error::ApiError;
use crate::middleware::AuthUser;
use crate::state::AppState;
use aegis_core::{AppError, AuditJob, MonitoredAddress};
use axum::{
    extract::{Path, Query, State},
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

pub fn security_routes() -> Router<AppState> {
    Router::new()
        // Audits & Findings
        .route("/audits", get(list_audits).post(run_audit))
        .route("/findings", get(list_findings))
        .route("/findings/summary", get(findings_summary))
        .route("/findings/{id}/status", patch(update_finding_status))
        .route("/reports/{contract_id}", get(generate_contract_report))
        // Dependencies
        .route("/dependencies", get(list_dependencies))
        .route("/dependencies/scan", post(scan_dependencies))
        // Proxies & Oracles
        .route("/proxies", get(list_proxies))
        .route("/proxies/inspect", post(inspect_proxy))
        .route("/oracles", get(list_oracles))
        .route("/oracles/inspect", post(inspect_oracle))
        // Invariants & Simulations
        .route("/invariants", get(list_invariants))
        .route("/invariants/generate", post(generate_invariants))
        .route("/simulations", get(list_simulations).post(run_simulation))
        // Blockchain & Mempool Monitoring
        .route("/monitoring/addresses", get(list_monitored).post(add_monitored))
        .route("/monitoring/addresses/{id}", delete(delete_monitored))
        .route("/monitoring/poll-block", post(poll_block))
        .route("/monitoring/poll-mempool", post(poll_mempool))
        .route("/monitoring/simulate-tx", post(simulate_live_tx))
        .route("/transactions", get(list_transactions))
        // Forensics
        .route("/forensics/relationships", get(list_forensics))
        .route("/forensics/graph", get(forensics_graph))
        .route("/forensics/derive", post(derive_forensics))
        // Incidents & Patches
        .route("/incidents", get(list_incidents).post(create_incident))
        .route("/incidents/{id}/approve", post(approve_incident))
        .route("/patches", get(list_patches).post(create_patch))
        .route("/patches/{id}/review", post(review_patch))
        // Integrations catalog (free-first verified metadata)
        .route("/integrations", get(list_integrations))
}

#[derive(Deserialize)]
struct RunAuditReq {
    contract_id: String,
    enable_ai: Option<bool>,
}

async fn run_audit(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<RunAuditReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot execute audits".into())));
    }
    let contract = state
        .db
        .get_contract(&req.contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;

    let job_id = Uuid::new_v4().to_string();
    let started_at = Utc::now();

    let det = aegis_audit_engine::run_deterministic_audit(&job_id, &contract);
    let mut all_findings = det.findings;
    let mut analyzers = det.analyzers_run;

    let (ai_assisted, ai_status, ai_notes) = if req.enable_ai.unwrap_or(false) {
        let ai_out = aegis_ai_engine::run_optional_ai_review(
            &state.http_client,
            &state.config,
            &job_id,
            &contract,
        )
        .await;
        if !ai_out.validated_findings.is_empty() {
            analyzers.push(format!("ollama:{}", ai_out.model_used));
            all_findings.extend(ai_out.validated_findings);
        }
        (true, ai_out.provider_status, Some(ai_out.notes))
    } else {
        (false, "DISABLED".to_string(), None)
    };

    let job = AuditJob {
        id: job_id.clone(),
        contract_id: contract.id.clone(),
        status: "COMPLETED".to_string(),
        analyzers_run: serde_json::to_string(&analyzers).unwrap_or_else(|_| "[]".into()),
        ai_assisted,
        ai_provider_status: ai_status,
        findings_count: all_findings.len() as i64,
        summary: det.summary,
        started_at,
        completed_at: Some(Utc::now()),
    };

    state.db.insert_audit_job(&job).await.map_err(ApiError)?;
    state.db.insert_findings(&all_findings).await.map_err(ApiError)?;
    let _ = state
        .db
        .write_audit_log(
            Some(&claims.sub),
            "AUDIT_EXECUTED",
            "audit_job",
            Some(&job.id),
            &format!("contract={} findings={}", contract.filename, all_findings.len()),
        )
        .await;

    Ok(Json(json!({
        "audit_job": job,
        "findings": all_findings,
        "semantic_summary": det.semantic_summary,
        "ai_notes": ai_notes
    })))
}

async fn list_audits(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_audit_jobs(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct FindingsQuery {
    contract_id: Option<String>,
    severity: Option<String>,
    limit: Option<i64>,
}

async fn list_findings(
    State(state): State<AppState>,
    Query(q): Query<FindingsQuery>,
) -> Result<Json<Value>, ApiError> {
    let items = state
        .db
        .list_findings(
            q.contract_id.as_deref(),
            q.severity.as_deref(),
            q.limit.unwrap_or(100).clamp(1, 500),
        )
        .await
        .map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct UpdateFindingStatusReq {
    verification_status: String,
}

async fn update_finding_status(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
    Json(req): Json<UpdateFindingStatusReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot update finding status".into())));
    }
    let allowed = [
        "DETECTED",
        "NEEDS_REVIEW",
        "REPRODUCED_LOCALLY",
        "VERIFIED",
        "FALSE_POSITIVE",
        "FIXED",
        "REGRESSION_TESTED",
    ];
    let st = req.verification_status.to_uppercase();
    if !allowed.contains(&st.as_str()) {
        return Err(ApiError(AppError::Validation("invalid verification_status".into())));
    }
    state.db.update_finding_status(&id, &st).await.map_err(ApiError)?;
    let _ = state
        .db
        .write_audit_log(Some(&claims.sub), "FINDING_STATUS_UPDATED", "finding", Some(&id), &st)
        .await;
    Ok(Json(json!({ "id": id, "verification_status": st })))
}

#[derive(Deserialize)]
struct DepScanReq {
    project_id: String,
    ecosystem: String,
    manifest_content: String,
}

async fn scan_dependencies(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<DepScanReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot scan dependencies".into())));
    }
    let items = aegis_audit_engine::dependencies::scan_manifest(
        &req.project_id,
        &req.ecosystem,
        &req.manifest_content,
    );
    state.db.insert_dependencies(&items).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items, "count": items.len() })))
}

async fn list_dependencies(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_dependencies(100).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct InspectProxyReq {
    address: String,
    contract_id: Option<String>,
}

async fn inspect_proxy(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<InspectProxyReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot inspect proxies".into())));
    }
    let obs = aegis_audit_engine::proxy_oracle::inspect_eip1967_proxy(
        &state.http_client,
        &state.config.evm_rpc_http_url,
        &state.config.evm_network_name,
        req.address.trim(),
        req.contract_id,
    )
    .await
    .map_err(ApiError)?;
    state.db.insert_proxy_observation(&obs).await.map_err(ApiError)?;
    Ok(Json(json!({ "observation": obs })))
}

async fn list_proxies(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_proxy_observations(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct InspectOracleReq {
    feed_name: String,
    feed_address: String,
    max_staleness_secs: Option<i64>,
    project_id: Option<String>,
}

async fn inspect_oracle(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<InspectOracleReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot inspect oracles".into())));
    }
    let obs = aegis_audit_engine::proxy_oracle::inspect_chainlink_oracle(
        &state.http_client,
        &state.config.evm_rpc_http_url,
        &state.config.evm_network_name,
        req.feed_name.trim(),
        req.feed_address.trim(),
        req.max_staleness_secs.unwrap_or(3600),
        req.project_id,
    )
    .await
    .map_err(ApiError)?;
    state.db.insert_oracle_observation(&obs).await.map_err(ApiError)?;
    Ok(Json(json!({ "observation": obs })))
}

async fn list_oracles(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_oracle_observations(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct GenInvariantsReq {
    contract_id: String,
}

async fn generate_invariants(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<GenInvariantsReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot generate invariants".into())));
    }
    let contract = state
        .db
        .get_contract(&req.contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;
    let invs = aegis_simulation_engine::generate_candidate_invariants(&contract);
    state.db.insert_invariants(&invs).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": invs })))
}

async fn list_invariants(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_invariants(100).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct RunSimReq {
    contract_id: String,
    finding_id: Option<String>,
    mode: Option<String>,
}

async fn run_simulation(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<RunSimReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot run simulations".into())));
    }
    let contract = state
        .db
        .get_contract(&req.contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;

    let finding = if let Some(ref fid) = req.finding_id {
        state.db.get_finding(fid).await.map_err(ApiError)?
    } else {
        None
    };

    let sim = aegis_simulation_engine::run_isolated_simulation(
        &contract,
        finding.as_ref(),
        req.mode.as_deref().unwrap_or("EXPLOIT_REPRODUCTION"),
    );
    state.db.insert_simulation_run(&sim).await.map_err(ApiError)?;

    if sim.reproduced {
        if let Some(ref f) = finding {
            let _ = state
                .db
                .update_finding_status(&f.id, "REPRODUCED_LOCALLY")
                .await;
        }
    }

    Ok(Json(json!({ "simulation": sim })))
}

async fn list_simulations(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_simulation_runs(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct AddMonitoredReq {
    label: String,
    address: String,
    watch_type: Option<String>,
    alert_threshold_wei: Option<String>,
    project_id: Option<String>,
}

async fn add_monitored(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<AddMonitoredReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot add monitored addresses".into())));
    }
    let m = MonitoredAddress {
        id: Uuid::new_v4().to_string(),
        project_id: req.project_id,
        label: req.label.trim().to_string(),
        address: req.address.trim().to_string(),
        network: state.config.evm_network_name.clone(),
        watch_type: req.watch_type.unwrap_or_else(|| "CONTRACT".to_string()),
        alert_threshold_wei: req.alert_threshold_wei.unwrap_or_else(|| "0".to_string()),
        active: true,
        created_at: Utc::now(),
    };
    state.db.insert_monitored_address(&m).await.map_err(ApiError)?;
    Ok(Json(json!({ "monitored_address": m })))
}

async fn list_monitored(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_monitored_addresses().await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

async fn poll_block(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
) -> Result<Json<Value>, ApiError> {
    let watched: Vec<String> = state
        .db
        .list_monitored_addresses()
        .await
        .map_err(ApiError)?
        .into_iter()
        .map(|m| m.address)
        .collect();

    let snap = aegis_monitor_engine::poll_latest_block(
        &state.http_client,
        &state.config,
        &watched,
        25,
    )
    .await
    .map_err(ApiError)?;
    state
        .db
        .insert_transaction_events(&snap.transactions)
        .await
        .map_err(ApiError)?;

    Ok(Json(json!({ "snapshot": snap })))
}

async fn poll_mempool(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
) -> Result<Json<Value>, ApiError> {
    let watched: Vec<String> = state
        .db
        .list_monitored_addresses()
        .await
        .map_err(ApiError)?
        .into_iter()
        .map(|m| m.address)
        .collect();

    let txs = aegis_monitor_engine::poll_pending_transactions(
        &state.http_client,
        &state.config,
        &watched,
        25,
    )
    .await
    .map_err(ApiError)?;
    state.db.insert_transaction_events(&txs).await.map_err(ApiError)?;
    Ok(Json(json!({
        "items": txs,
        "count": txs.len(),
        "visibility_disclaimer": "Shared public RPC pending view only; private MEV/builder orderflow is not visible."
    })))
}

#[derive(Deserialize)]
struct TxQuery {
    scope: Option<String>,
    limit: Option<i64>,
}

async fn list_transactions(
    State(state): State<AppState>,
    Query(q): Query<TxQuery>,
) -> Result<Json<Value>, ApiError> {
    let items = state
        .db
        .list_transaction_events(q.scope.as_deref(), q.limit.unwrap_or(50).clamp(1, 200))
        .await
        .map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

async fn list_forensics(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_forensic_relationships(100).await.map_err(ApiError)?;
    let summary = aegis_forensics_engine::summarize_clusters(&items);
    Ok(Json(json!({ "items": items, "cluster_summary": summary })))
}

async fn derive_forensics(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
) -> Result<Json<Value>, ApiError> {
    let txs = state.db.list_transaction_events(None, 100).await.map_err(ApiError)?;
    let rels = aegis_forensics_engine::derive_relationships_from_transactions(&txs);
    state.db.insert_forensic_relationships(&rels).await.map_err(ApiError)?;
    let summary = aegis_forensics_engine::summarize_clusters(&rels);
    Ok(Json(json!({ "derived_count": rels.len(), "items": rels, "cluster_summary": summary })))
}

#[derive(Deserialize)]
struct CreateIncidentReq {
    finding_id: String,
}

async fn create_incident(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateIncidentReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot open incidents".into())));
    }
    let finding = state
        .db
        .get_finding(&req.finding_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("finding not found".into())))?;
    let contract = state
        .db
        .get_contract(&finding.contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;

    let incident = aegis_incident_engine::draft_incident_from_finding(
        Some(contract.project_id.clone()),
        &contract,
        &finding,
    );
    state.db.insert_incident(&incident).await.map_err(ApiError)?;
    let _ = state
        .db
        .write_audit_log(Some(&claims.sub), "INCIDENT_CREATED", "incident", Some(&incident.id), &incident.title)
        .await;
    Ok(Json(json!({ "incident": incident })))
}

async fn list_incidents(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_incidents(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

async fn approve_incident(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_approve_incidents() {
        return Err(ApiError(AppError::Forbidden(
            "only ADMIN or RESPONDER can approve incident containment".into(),
        )));
    }
    state.db.approve_incident(&id, &claims.email).await.map_err(ApiError)?;
    let _ = state
        .db
        .write_audit_log(Some(&claims.sub), "INCIDENT_HUMAN_APPROVED", "incident", Some(&id), &claims.email)
        .await;
    Ok(Json(json!({ "id": id, "status": "APPROVED_FOR_CONTAINMENT", "approved_by": claims.email })))
}

#[derive(Deserialize)]
struct CreatePatchReq {
    finding_id: String,
    incident_id: Option<String>,
}

async fn create_patch(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreatePatchReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden("role cannot draft patches".into())));
    }
    let finding = state
        .db
        .get_finding(&req.finding_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("finding not found".into())))?;
    let contract = state
        .db
        .get_contract(&finding.contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;

    let patch = aegis_incident_engine::draft_patch_proposal(&contract, &finding, req.incident_id);
    state.db.insert_patch_proposal(&patch).await.map_err(ApiError)?;
    Ok(Json(json!({ "patch": patch })))
}

async fn list_patches(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_patch_proposals(50).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct ReviewPatchReq {
    decision: String,
    notes: Option<String>,
}

async fn review_patch(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
    Json(req): Json<ReviewPatchReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_approve_incidents() {
        return Err(ApiError(AppError::Forbidden(
            "only ADMIN or RESPONDER can approve/reject patches".into(),
        )));
    }
    let status = match req.decision.to_uppercase().as_str() {
        "APPROVE" | "APPROVED" => "HUMAN_APPROVED_READY_FOR_PR",
        "REJECT" | "REJECTED" => "REJECTED",
        _ => return Err(ApiError(AppError::Validation("decision must be APPROVE or REJECT".into()))),
    };
    state
        .db
        .review_patch_proposal(&id, status, &claims.email, req.notes.as_deref().unwrap_or(""))
        .await
        .map_err(ApiError)?;
    Ok(Json(json!({ "id": id, "status": status, "reviewed_by": claims.email })))
}

async fn findings_summary(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let summary = state.db.findings_summary().await.map_err(ApiError)?;
    Ok(Json(summary))
}

async fn generate_contract_report(
    State(state): State<AppState>,
    Path(contract_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let contract = state
        .db
        .get_contract(&contract_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".into())))?;
    let findings = state
        .db
        .list_findings(Some(&contract_id), None, 500)
        .await
        .map_err(ApiError)?;
    let invariants = state
        .db
        .list_invariants_for_contract(&contract_id)
        .await
        .map_err(ApiError)?;
    let semantic = aegis_audit_engine::semantic::analyze_semantics(
        &contract.language,
        &contract.source_code,
    );
    let markdown = aegis_audit_engine::report::generate_markdown_report(
        &contract,
        &findings,
        &semantic,
        &invariants,
    );

    Ok(Json(json!({
        "contract_id": contract.id,
        "filename": contract.filename,
        "generated_at": Utc::now().to_rfc3339(),
        "findings_count": findings.len(),
        "semantic_summary": semantic,
        "markdown": markdown
    })))
}

async fn delete_monitored(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden(
            "role cannot remove monitored addresses".into(),
        )));
    }
    let affected = state
        .db
        .delete_monitored_address(&id)
        .await
        .map_err(ApiError)?;
    if affected == 0 {
        return Err(ApiError(AppError::NotFound(
            "monitored address not found".into(),
        )));
    }
    Ok(Json(json!({ "deleted": true, "id": id })))
}

#[derive(Deserialize)]
struct SimulateTxReq {
    from: Option<String>,
    to: String,
    data: Option<String>,
    value_hex: Option<String>,
}

async fn simulate_live_tx(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
    Json(req): Json<SimulateTxReq>,
) -> Result<Json<Value>, ApiError> {
    let to = req.to.trim();
    if !to.starts_with("0x") || to.len() != 42 {
        return Err(ApiError(AppError::Validation(
            "target address `to` must be a valid 42-char 0x EVM address".into(),
        )));
    }
    let data = req.data.as_deref().unwrap_or("0x");
    let sim = aegis_monitor_engine::simulate_eth_call(
        &state.http_client,
        &state.config,
        req.from.as_deref(),
        to,
        data,
        req.value_hex.as_deref(),
    )
    .await
    .map_err(ApiError)?;

    Ok(Json(json!({ "simulation": sim })))
}

async fn forensics_graph(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state
        .db
        .list_forensic_relationships(150)
        .await
        .map_err(ApiError)?;
    Ok(Json(aegis_forensics_engine::build_graph_payload(&items)))
}

async fn list_integrations(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "policy": "FREE_FIRST_ZERO_MANDATORY_PAID",
        "providers": [
            {
                "name": "PublicNode (Allnodes) Ethereum Sepolia",
                "category": "EVM RPC (Primary)",
                "endpoint": state.config.evm_rpc_http_url,
                "free_availability": "100% Free Public (No API key)",
                "limitations": "Shared rate limits; shared-node pending mempool only (no private MEV orderflow).",
                "tested": true
            },
            {
                "name": "dRPC Ethereum Sepolia",
                "category": "EVM RPC (Fallback)",
                "endpoint": state.config.evm_rpc_fallback_url,
                "free_availability": "Free Public Gateway",
                "limitations": "Compute-Unit (CU) metered; HTTP 429 under heavy streaming.",
                "tested": true
            },
            {
                "name": "Ollama Local Inference",
                "category": "Optional Local AI",
                "endpoint": state.config.ollama_base_url,
                "free_availability": "100% Free Local Open-Weight Models",
                "limitations": "Optional; platform operates deterministically without LLM if Ollama is stopped.",
                "tested": true
            },
            {
                "name": "SQLite Embedded (via SQLx)",
                "category": "Database & Forensics Graph",
                "endpoint": state.config.database_url,
                "free_availability": "100% Free Local Embedded",
                "limitations": "Single-node local storage; PostgreSQL migration path supported for multi-node.",
                "tested": true
            }
        ]
    }))
}
