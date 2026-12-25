mod error;
mod middleware;
mod routes;
mod security_routes;
mod state;

use aegis_core::AppConfig;
use aegis_storage::Database;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "aegis_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config = AppConfig::from_env();
    let db = Database::connect(&config.database_url).await?;
    let addr: SocketAddr = format!("{}:{}", config.api_host, config.api_port).parse()?;
    let state = state::AppState::new(config, db);
    let app = routes::build_router(state);

    tracing::info!(%addr, "starting AEGISCHAIN Rust API server");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_auth_project_and_contract_flow() {
        let mut cfg = AppConfig::from_env();
        cfg.database_url = "sqlite::memory:".to_string();
        let db = Database::connect(&cfg.database_url).await.unwrap();
        let app = routes::build_router(state::AppState::new(cfg, db));

        // 1. Register first user (becomes ADMIN)
        let reg_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/register")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "email": "sec@aegischain.local",
                            "display_name": "Lead Auditor",
                            "password": "StrongPassword123!"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reg_res.status(), StatusCode::OK);
        let body_bytes = axum::body::to_bytes(reg_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let reg_json: Value = serde_json::from_slice(&body_bytes).unwrap();
        let token = reg_json["token"].as_str().unwrap().to_string();
        assert_eq!(reg_json["user"]["role"], "ADMIN");

        // 2. Create project
        let proj_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/projects")
                    .header("content-type", "application/json")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::from(
                        json!({
                            "name": "Sepolia Vault",
                            "description": "Treasury vault audit",
                            "network": "ethereum-sepolia"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(proj_res.status(), StatusCode::OK);
        let proj_bytes = axum::body::to_bytes(proj_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let proj_json: Value = serde_json::from_slice(&proj_bytes).unwrap();
        let project_id = proj_json["project"]["id"].as_str().unwrap().to_string();

        // 3. Reject path traversal filename
        let bad_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/contracts")
                    .header("content-type", "application/json")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::from(
                        json!({
                            "project_id": project_id,
                            "name": "Bad",
                            "filename": "../evil.sol",
                            "source_code": "pragma solidity ^0.8.20; contract Bad {}"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);

        // 4. Register valid Solidity contract
        let ok_res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/contracts")
                    .header("content-type", "application/json")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::from(
                        json!({
                            "project_id": project_id,
                            "name": "Vault",
                            "filename": "Vault.sol",
                            "source_code": "pragma solidity ^0.8.20; contract Vault {}"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_res.status(), StatusCode::OK);
    }
}
