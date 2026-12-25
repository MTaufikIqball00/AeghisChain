use crate::error::ApiError;
use crate::state::AppState;
use aegis_auth::{verify_token, Claims};
use aegis_core::AppError;
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, request::Parts},
    middleware::Next,
    response::Response,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                ApiError(AppError::Unauthorized(
                    "missing Authorization header".to_string(),
                ))
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .ok_or_else(|| {
                ApiError(AppError::Unauthorized(
                    "expected Bearer token".to_string(),
                ))
            })?;

        let claims = verify_token(token, &state.config.jwt_secret).map_err(ApiError)?;
        Ok(AuthUser(claims))
    }
}

#[derive(Clone)]
pub struct RateLimiter {
    max_per_minute: u32,
    buckets: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
}

impl RateLimiter {
    pub fn new(max_per_minute: u32) -> Self {
        Self {
            max_per_minute: max_per_minute.max(10),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn check(&self, key: &str) -> bool {
        let mut guard = self.buckets.lock().await;
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let entry = guard.entry(key.to_string()).or_default();
        entry.retain(|t| now.duration_since(*t) < window);
        if entry.len() as u32 >= self.max_per_minute {
            return false;
        }
        entry.push(now);
        true
    }
}

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let key = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("local-client")
        .to_string();

    if !state.rate_limiter.check(&key).await {
        return Err(ApiError(AppError::RateLimited));
    }
    Ok(next.run(req).await)
}
