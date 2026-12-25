use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api_host: String,
    pub api_port: u16,
    pub frontend_port: u16,
    pub anvil_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub cors_allowed_origin: String,
    pub rate_limit_per_minute: u32,
    pub evm_network_name: String,
    pub evm_chain_id: u64,
    pub evm_rpc_http_url: String,
    pub evm_rpc_fallback_url: String,
    pub evm_rpc_ws_url: String,
    pub ai_provider: String,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub ai_timeout_seconds: u64,
    pub simulation_timeout_seconds: u64,
    pub simulation_allow_network: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            api_host: env::var("API_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            api_port: env::var("API_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8100),
            frontend_port: env::var("FRONTEND_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3100),
            anvil_port: env::var("ANVIL_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8545),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://data/aegischain.db?mode=rwc".to_string()),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| {
                "dev-only-change-me-at-least-32-bytes-long-secret-key".to_string()
            }),
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(24),
            cors_allowed_origin: env::var("CORS_ALLOWED_ORIGIN")
                .unwrap_or_else(|_| "http://127.0.0.1:3100".to_string()),
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(180),
            evm_network_name: env::var("EVM_NETWORK_NAME")
                .unwrap_or_else(|_| "ethereum-sepolia".to_string()),
            evm_chain_id: env::var("EVM_CHAIN_ID")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(11155111),
            evm_rpc_http_url: env::var("EVM_RPC_HTTP_URL")
                .unwrap_or_else(|_| "https://ethereum-sepolia-rpc.publicnode.com".to_string()),
            evm_rpc_fallback_url: env::var("EVM_RPC_FALLBACK_URL")
                .unwrap_or_else(|_| "https://sepolia.drpc.org".to_string()),
            evm_rpc_ws_url: env::var("EVM_RPC_WS_URL")
                .unwrap_or_else(|_| "wss://ethereum-sepolia-rpc.publicnode.com".to_string()),
            ai_provider: env::var("AI_PROVIDER").unwrap_or_else(|_| "ollama".to_string()),
            ollama_base_url: env::var("OLLAMA_BASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:11434".to_string()),
            ollama_model: env::var("OLLAMA_MODEL")
                .unwrap_or_else(|_| "qwen2.5-coder:3b".to_string()),
            ai_timeout_seconds: env::var("AI_TIMEOUT_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
            simulation_timeout_seconds: env::var("SIMULATION_TIMEOUT_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
            simulation_allow_network: env::var("SIMULATION_ALLOW_NETWORK")
                .ok()
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        }
    }
}
