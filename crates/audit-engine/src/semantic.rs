use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionSurface {
    pub name: String,
    pub visibility: String,
    pub privileged: bool,
    pub external_calls: bool,
    pub moves_value: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticSummary {
    pub language: String,
    pub function_count: usize,
    pub privileged_functions: Vec<String>,
    pub external_call_sites: usize,
    pub value_transfer_sites: usize,
    pub proxy_indicators: Vec<String>,
    pub oracle_indicators: Vec<String>,
    pub functions: Vec<FunctionSurface>,
}

pub fn analyze_semantics(language: &str, source: &str) -> SemanticSummary {
    let mut functions = Vec::new();
    let mut privileged_functions = Vec::new();
    let mut external_call_sites = 0usize;
    let mut value_transfer_sites = 0usize;
    let mut proxy_indicators = Vec::new();
    let mut oracle_indicators = Vec::new();

    if source.contains("delegatecall") {
        proxy_indicators.push("delegatecall_present".to_string());
    }
    if source.contains("UUPSUpgradeable") || source.contains("_authorizeUpgrade") {
        proxy_indicators.push("uups_pattern".to_string());
    }
    if source.contains("TransparentUpgradeableProxy") {
        proxy_indicators.push("transparent_proxy_pattern".to_string());
    }
    if source.contains("BeaconProxy") || source.contains("UpgradeableBeacon") {
        proxy_indicators.push("beacon_proxy_pattern".to_string());
    }
    if source.contains("latestRoundData") || source.contains("AggregatorV3Interface") {
        oracle_indicators.push("chainlink_aggregator_v3".to_string());
    }
    if source.contains("getReserves") || source.contains("slot0") {
        oracle_indicators.push("dex_spot_price_source".to_string());
    }

    for line in source.lines() {
        let l = line.trim();
        if l.contains(".call") || l.contains(".delegatecall") || l.contains("invoke(") || l.contains("invoke_signed(") {
            external_call_sites += 1;
        }
        if l.contains("value:") || l.contains(".transfer(") || l.contains(".transferFrom(") || l.contains("lamports") {
            value_transfer_sites += 1;
        }
    }

    if language == "SOLIDITY" {
        let fn_re = Regex::new(r"function\s+([A-Za-z0-9_]+)\s*\([^)]*\)([^{;]*)").unwrap();
        for cap in fn_re.captures_iter(source) {
            let name = cap.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
            let tail = cap.get(2).map(|m| m.as_str()).unwrap_or("");
            let visibility = if tail.contains("external") {
                "external"
            } else if tail.contains("public") {
                "public"
            } else if tail.contains("internal") {
                "internal"
            } else {
                "private"
            }
            .to_string();
            let privileged = tail.contains("onlyOwner")
                || tail.contains("onlyRole")
                || tail.contains("onlyAdmin")
                || name.to_lowercase().contains("admin")
                || name.to_lowercase().contains("upgrade")
                || name.to_lowercase().contains("owner");
            if privileged {
                privileged_functions.push(name.clone());
            }
            functions.push(FunctionSurface {
                name,
                visibility,
                privileged,
                external_calls: tail.contains("payable"),
                moves_value: tail.contains("payable"),
            });
        }
    } else {
        let fn_re = Regex::new(r"pub\s+fn\s+([A-Za-z0-9_]+)\s*\(").unwrap();
        for cap in fn_re.captures_iter(source) {
            let name = cap.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
            let privileged = name.contains("admin") || name.contains("authority") || name.contains("init");
            if privileged {
                privileged_functions.push(name.clone());
            }
            functions.push(FunctionSurface {
                name,
                visibility: "pub".to_string(),
                privileged,
                external_calls: false,
                moves_value: false,
            });
        }
    }

    SemanticSummary {
        language: language.to_string(),
        function_count: functions.len(),
        privileged_functions,
        external_call_sites,
        value_transfer_sites,
        proxy_indicators,
        oracle_indicators,
        functions,
    }
}
