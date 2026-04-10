use anyhow::Result;
use seda_sdk_rs::http::HttpFetchOptions;
use seda_sdk_rs::{http_fetch, log, Process};
use serde::{Deserialize, Serialize};

/// FRED Commodity Price Oracle
///
/// A single oracle program that prices multiple commodities via the
/// FRED API. The data request specifies which commodity to fetch.
///
/// Supported commodities:
///   "coffee"  → PCOFFOTMUSDM  (Global Arabica, US cents/lb)
///   "eggs"    → APU0000708111 (Grade A Large, USD/dozen)
///   "oj"      → APU0000713111 (Frozen Concentrate, USD/16oz)
///
/// Input:  { commodity, fred_api_key }
/// Output: { commodity, price, unit, series_id, observation_date, source, confidence }

const FRED_BASE: &str = "https://api.stlouisfed.org/fred/series/observations";

#[derive(Deserialize)]
struct CommodityInput {
    commodity: String,
    fred_api_key: String,
}

struct CommodityConfig {
    series_id: &'static str,
    name: &'static str,
    unit: &'static str,
}

fn resolve_commodity(input: &str) -> Option<CommodityConfig> {
    match input.to_lowercase().trim() {
        "coffee" | "arabica" => Some(CommodityConfig {
            series_id: "PCOFFOTMUSDM",
            name: "Coffee (Arabica)",
            unit: "US cents per lb",
        }),
        "eggs" | "egg" => Some(CommodityConfig {
            series_id: "APU0000708111",
            name: "Eggs (Grade A Large)",
            unit: "USD per dozen",
        }),
        "oj" | "orange juice" | "orangejuice" => Some(CommodityConfig {
            series_id: "APU0000713111",
            name: "Orange Juice (Frozen Concentrate)",
            unit: "USD per 16oz",
        }),
        _ => None,
    }
}

#[derive(Serialize, Deserialize)]
pub struct CommodityResult {
    pub commodity: String,
    pub price: f64,
    pub unit: String,
    pub series_id: String,
    pub observation_date: String,
    pub source: String,
    pub confidence: f64,
}

fn get_options() -> Option<HttpFetchOptions> {
    None
}

pub fn execution_phase() -> Result<()> {
    let raw_input = String::from_utf8(Process::get_inputs())?;
    let input: CommodityInput = serde_json::from_str(raw_input.trim())?;

    let config = match resolve_commodity(&input.commodity) {
        Some(c) => c,
        None => {
            let msg = format!(
                "Unknown commodity: '{}'. Supported: coffee, eggs, oj",
                input.commodity
            );
            Process::error(msg.as_bytes());
        }
    };

    log!("FRED Commodity Oracle — fetching {} ({})", config.name, config.series_id);

    let fred_url = format!(
        "{}?series_id={}&api_key={}&file_type=json&sort_order=desc&limit=3",
        FRED_BASE, config.series_id, input.fred_api_key
    );
    let fred_resp = http_fetch(&fred_url, get_options());

    if !fred_resp.is_ok() {
        Process::error(b"FRED API request failed");
    }

    let (price, date) = match parse_fred_price(&fred_resp.bytes) {
        Some(v) => v,
        None => {
            Process::error(b"Failed to parse FRED price data");
        }
    };

    log!("{}: {} {} as of {}", config.name, price, config.unit, date);

    let result = CommodityResult {
        commodity: config.name.to_string(),
        price,
        unit: config.unit.to_string(),
        series_id: config.series_id.to_string(),
        observation_date: date,
        source: format!("FRED {} (BLS/IMF)", config.series_id),
        confidence: 1.0,
    };

    let json_bytes = serde_json::to_vec(&result)?;
    Process::success(&json_bytes);
}

fn parse_fred_price(bytes: &[u8]) -> Option<(f64, String)> {
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let observations = v["observations"].as_array()?;

    for obs in observations {
        let val_str = obs["value"].as_str()?;
        if val_str != "." {
            let price = val_str.parse::<f64>().ok()?;
            let date = obs["date"].as_str().unwrap_or("unknown").to_string();
            return Some((price, date));
        }
    }
    None
}
