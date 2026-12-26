use crate::error::ApiError;
use crate::middleware::{rate_limit_middleware, AuthUser};
use crate::state::AppState;
use aegis_auth::{hash_password, issue_token, verify_password};
use aegis_core::{AppError, ContractLanguage, Role};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderValue, Method},
    middleware,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::process::Command;
use tower_http::{
    cors::{Any, CorsLayer},
    limit::RequestBodyLimitLayer,
    trace::TraceLayer,
};

pub fn build_router(state: AppState) -> Router {
    let cors_origin = state
        .config
        .cors_allowed_origin
        .parse::<HeaderValue>()
        .ok();

    let cors = if let Some(origin) = cors_origin {
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE, Method::OPTIONS])
            .allow_headers(Any)
    } else {
        CorsLayer::permissive()
    };

    let api_v1 = Router::new()
        .route("/openapi.json", get(openapi_spec))
        .route("/system/health", get(system_health))
        .route("/system/audit-logs", get(list_audit_logs))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/me", get(me))
        .route("/projects", get(list_projects).post(create_project))
        .route("/projects/{id}", get(get_project).delete(delete_project))
        .route("/contracts", get(list_contracts).post(create_contract))
        .route("/contracts/{id}", get(get_contract))
        .merge(crate::security_routes::security_routes());

    Router::new()
        .route("/health", get(liveness))
        .route("/ready", get(readiness))
        .nest("/api/v1", api_v1)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ))
        .layer(RequestBodyLimitLayer::new(2 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn liveness() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "aegischain-api",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

async fn readiness(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    state.db.health_check().await.map_err(ApiError)?;
    Ok(Json(json!({
        "status": "ready",
        "database": "sqlite_connected",
        "timestamp": Utc::now().to_rfc3339()
    })))
}

async fn openapi_spec() -> Json<Value> {
    Json(json!({
        "openapi": "3.0.3",
        "info": {
            "title": "AEGISCHAIN / OmniChain Sentinel API",
            "version": "0.1.0",
            "description": "Evidence-based smart contract security auditor & real-time monitor REST API"
        },
        "paths": {
            "/health": { "get": { "summary": "Liveness check" } },
            "/ready": { "get": { "summary": "Readiness check (DB connectivity)" } },
            "/api/v1/system/health": { "get": { "summary": "System diagnostics, tool availability, and counts" } },
            "/api/v1/auth/register": { "post": { "summary": "Register user account" } },
            "/api/v1/auth/login": { "post": { "summary": "Authenticate and obtain JWT" } },
            "/api/v1/auth/me": { "get": { "summary": "Get authenticated user profile" } },
            "/api/v1/projects": {
                "get": { "summary": "List smart contract projects" },
                "post": { "summary": "Create smart contract project" }
            },
            "/api/v1/projects/{id}": {
                "get": { "summary": "Get project details" },
                "delete": { "summary": "Delete project (RBAC)" }
            },
            "/api/v1/contracts": {
                "get": { "summary": "List registered smart contracts" },
                "post": { "summary": "Register a Solidity or Rust smart contract" }
            },
            "/api/v1/findings/summary": { "get": { "summary": "Live severity and verification status breakdown" } },
            "/api/v1/reports/{contract_id}": { "get": { "summary": "Generate Markdown & JSON security audit report" } },
            "/api/v1/monitoring/simulate-tx": { "post": { "summary": "Live read-only eth_call + eth_estimateGas simulation" } },
            "/api/v1/forensics/graph": { "get": { "summary": "Structured wallet relationship graph nodes and edges" } }
        }
    }))
}

fn check_tool(cmd: &str, arg: &str) -> Value {
    match Command::new(cmd).arg(arg).output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            let line = text.lines().next().unwrap_or("available").trim();
            json!({ "available": true, "version": line })
        }
        _ => json!({ "available": false, "version": Value::Null }),
    }
}

async fn system_health(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let counts = state.db.table_counts().await.map_err(ApiError)?;
    let ollama_ok = state
        .http_client
        .get(format!("{}/api/tags", state.config.ollama_base_url))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false);

    let tools = json!({
        "native_rust_static_analyzer": { "available": true, "version": "0.1.0" },
        "solhint": check_tool("solhint", "--version"),
        "forge": check_tool("forge", "--version"),
        "anvil": check_tool("anvil", "--version"),
        "cargo_audit": check_tool("cargo-audit", "--version"),
        "slither": check_tool("slither", "--version"),
        "docker": check_tool("docker", "--version"),
        "ollama": { "available": ollama_ok, "endpoint": state.config.ollama_base_url, "model": state.config.ollama_model }
    });

    Ok(Json(json!({
        "service": "aegischain-api",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": Utc::now().to_rfc3339(),
        "ports": {
            "api": state.config.api_port,
            "frontend": state.config.frontend_port,
            "anvil": state.config.anvil_port
        },
        "network": {
            "name": state.config.evm_network_name,
            "chain_id": state.config.evm_chain_id,
            "rpc_primary": state.config.evm_rpc_http_url,
            "rpc_fallback": state.config.evm_rpc_fallback_url
        },
        "counts": counts,
        "tools": tools,
        "provenance": "LIVE_BACKEND_INSPECTION"
    })))
}

#[derive(Deserialize)]
struct RegisterReq {
    email: String,
    display_name: String,
    password: String,
    role: Option<String>,
}

#[derive(Serialize)]
struct AuthResponse {
    token: String,
    user: aegis_core::User,
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterReq>,
) -> Result<Json<AuthResponse>, ApiError> {
    let email = req.email.trim().to_lowercase();
    if !email.contains('@') || email.len() < 5 {
        return Err(ApiError(AppError::Validation("invalid email".to_string())));
    }
    if req.display_name.trim().is_empty() {
        return Err(ApiError(AppError::Validation(
            "display_name is required".to_string(),
        )));
    }
    let existing_count = state.db.count_users().await.map_err(ApiError)?;
    let role = if existing_count == 0 {
        Role::Admin.as_str().to_string()
    } else {
        req.role
            .as_deref()
            .and_then(Role::from_str_checked)
            .filter(|r| *r != Role::Admin)
            .unwrap_or(Role::Auditor)
            .as_str()
            .to_string()
    };

    let hash = hash_password(&req.password).map_err(ApiError)?;
    let user = state
        .db
        .create_user(&email, req.display_name.trim(), &hash, &role)
        .await
        .map_err(ApiError)?;
    let token = issue_token(
        &user.id,
        &user.email,
        &user.role,
        &state.config.jwt_secret,
        state.config.jwt_expiry_hours,
    )
    .map_err(ApiError)?;

    let _ = state
        .db
        .write_audit_log(
            Some(&user.id),
            "USER_REGISTERED",
            "user",
            Some(&user.id),
            &format!("role={}", user.role),
        )
        .await;

    Ok(Json(AuthResponse { token, user }))
}

#[derive(Deserialize)]
struct LoginReq {
    email: String,
    password: String,
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> Result<Json<AuthResponse>, ApiError> {
    let email = req.email.trim().to_lowercase();
    let (user, hash) = state
        .db
        .find_user_by_email(&email)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::Unauthorized("invalid credentials".to_string())))?;

    if !verify_password(&req.password, &hash).map_err(ApiError)? {
        return Err(ApiError(AppError::Unauthorized(
            "invalid credentials".to_string(),
        )));
    }

    let token = issue_token(
        &user.id,
        &user.email,
        &user.role,
        &state.config.jwt_secret,
        state.config.jwt_expiry_hours,
    )
    .map_err(ApiError)?;

    let _ = state
        .db
        .write_audit_log(
            Some(&user.id),
            "USER_LOGIN",
            "user",
            Some(&user.id),
            "jwt_issued",
        )
        .await;

    Ok(Json(AuthResponse { token, user }))
}

async fn me(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<Value>, ApiError> {
    let user = state
        .db
        .find_user_by_id(&claims.sub)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("user not found".to_string())))?;
    Ok(Json(json!({ "user": user })))
}

#[derive(Deserialize)]
struct Pagination {
    limit: Option<i64>,
    offset: Option<i64>,
    project_id: Option<String>,
}

async fn list_projects(
    State(state): State<AppState>,
    Query(p): Query<Pagination>,
) -> Result<Json<Value>, ApiError> {
    let limit = p.limit.unwrap_or(50).clamp(1, 200);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = state.db.list_projects(limit, offset).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items, "limit": limit, "offset": offset })))
}

#[derive(Deserialize)]
struct CreateProjectReq {
    name: String,
    description: Option<String>,
    network: Option<String>,
    repository_url: Option<String>,
}

async fn create_project(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateProjectReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden(
            "role cannot create projects".to_string(),
        )));
    }
    if req.name.trim().is_empty() {
        return Err(ApiError(AppError::Validation(
            "project name is required".to_string(),
        )));
    }
    let project = state
        .db
        .create_project(
            req.name.trim(),
            req.description.as_deref().unwrap_or("").trim(),
            req.network
                .as_deref()
                .unwrap_or(&state.config.evm_network_name),
            req.repository_url.as_deref(),
            &claims.sub,
        )
        .await
        .map_err(ApiError)?;

    let _ = state
        .db
        .write_audit_log(
            Some(&claims.sub),
            "PROJECT_CREATED",
            "project",
            Some(&project.id),
            &project.name,
        )
        .await;

    Ok(Json(json!({ "project": project })))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let project = state
        .db
        .get_project(&id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("project not found".to_string())))?;
    Ok(Json(json!({ "project": project })))
}

async fn delete_project(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden(
            "role cannot delete projects".to_string(),
        )));
    }
    let affected = state.db.delete_project(&id).await.map_err(ApiError)?;
    if affected == 0 {
        return Err(ApiError(AppError::NotFound("project not found".to_string())));
    }
    let _ = state
        .db
        .write_audit_log(
            Some(&claims.sub),
            "PROJECT_DELETED",
            "project",
            Some(&id),
            "deleted",
        )
        .await;
    Ok(Json(json!({ "deleted": true, "id": id })))
}

fn detect_language_and_framework(filename: &str, source: &str) -> (ContractLanguage, &'static str) {
    let lower = filename.to_lowercase();
    if lower.ends_with(".sol") || source.contains("pragma solidity") {
        return (ContractLanguage::Solidity, "EVM/Solidity");
    }
    if lower.ends_with(".rs") || source.contains("fn ") {
        if source.contains("anchor_lang") || source.contains("#[program]") {
            return (ContractLanguage::RustAnchor, "Solana/Anchor");
        }
        if source.contains("solana_program") || source.contains("entrypoint!") {
            return (ContractLanguage::RustSolana, "Solana/Native");
        }
        if source.contains("cosmwasm_std") || source.contains("#[entry_point]") {
            return (ContractLanguage::RustCosmWasm, "CosmWasm");
        }
        return (ContractLanguage::RustUnsupported, "Rust/Unsupported-Framework");
    }
    (ContractLanguage::Solidity, "EVM/Solidity")
}

fn sanitize_filename(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
    {
        return Err(AppError::Validation(
            "invalid filename (path traversal characters not permitted)".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

#[derive(Deserialize)]
struct CreateContractReq {
    project_id: String,
    name: String,
    filename: String,
    source_code: String,
    deployed_address: Option<String>,
    chain_id: Option<i64>,
}

async fn create_contract(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateContractReq>,
) -> Result<Json<Value>, ApiError> {
    if !claims.parsed_role().can_write_audits() {
        return Err(ApiError(AppError::Forbidden(
            "role cannot register contracts".to_string(),
        )));
    }
    let _ = state
        .db
        .get_project(&req.project_id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("project not found".to_string())))?;

    let safe_filename = sanitize_filename(&req.filename).map_err(ApiError)?;
    if req.source_code.trim().is_empty() {
        return Err(ApiError(AppError::Validation(
            "source_code cannot be empty".to_string(),
        )));
    }

    let (lang, framework) = detect_language_and_framework(&safe_filename, &req.source_code);
    let mut hasher = Sha256::new();
    hasher.update(req.source_code.as_bytes());
    let sha = hex::encode(hasher.finalize());

    let contract = state
        .db
        .create_contract(
            &req.project_id,
            req.name.trim(),
            lang.as_str(),
            framework,
            &safe_filename,
            &req.source_code,
            &sha,
            req.deployed_address.as_deref(),
            req.chain_id,
        )
        .await
        .map_err(ApiError)?;

    let _ = state
        .db
        .write_audit_log(
            Some(&claims.sub),
            "CONTRACT_REGISTERED",
            "contract",
            Some(&contract.id),
            &format!("{} ({})", contract.filename, contract.framework),
        )
        .await;

    Ok(Json(json!({ "contract": contract })))
}

async fn list_contracts(
    State(state): State<AppState>,
    Query(p): Query<Pagination>,
) -> Result<Json<Value>, ApiError> {
    let limit = p.limit.unwrap_or(50).clamp(1, 200);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = state
        .db
        .list_contracts(p.project_id.as_deref(), limit, offset)
        .await
        .map_err(ApiError)?;
    Ok(Json(json!({ "items": items, "limit": limit, "offset": offset })))
}

async fn get_contract(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let contract = state
        .db
        .get_contract(&id)
        .await
        .map_err(ApiError)?
        .ok_or_else(|| ApiError(AppError::NotFound("contract not found".to_string())))?;
    Ok(Json(json!({ "contract": contract })))
}

async fn list_audit_logs(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
) -> Result<Json<Value>, ApiError> {
    let items = state.db.list_audit_logs(100).await.map_err(ApiError)?;
    Ok(Json(json!({ "items": items })))
}
