use anyhow::Result;
use seda_sdk_rs::{elog, get_reveals, log, Process};
use serde::Serialize;

use crate::execution_phase::CommodityResult;

#[derive(Serialize)]
struct TallyOutput {
    commodity: String,
    consensus_price: f64,
    unit: String,
    series_id: String,
    observation_date: String,
    source: String,
    num_executors: usize,
    num_valid: usize,
    price_range_pct: f64,
}

pub fn tally_phase() -> Result<()> {
    let reveals = get_reveals()?;
    let num_executors = reveals.len();

    log!("Tallying {} commodity price reveals", num_executors);

    let mut results: Vec<CommodityResult> = Vec::new();

    for reveal in reveals {
        match serde_json::from_slice::<CommodityResult>(&reveal.body.reveal) {
            Ok(r) => results.push(r),
            Err(e) => { elog!("Failed to parse reveal: {}", e); }
        }
    }

    if results.is_empty() {
        Process::error(b"No valid commodity price reveals received");
    }

    let num_valid = results.len();
    let avg_price = results.iter().map(|r| r.price).sum::<f64>() / num_valid as f64;

    let min_p = results.iter().map(|r| r.price).fold(f64::MAX, f64::min);
    let max_p = results.iter().map(|r| r.price).fold(f64::MIN, f64::max);
    let range_pct = if min_p > 0.0 { (max_p - min_p) / min_p * 100.0 } else { 0.0 };

    log!("{} consensus: {} {}, range: {:.4}%",
        results[0].commodity, avg_price, results[0].unit, range_pct);

    let output = TallyOutput {
        commodity: results[0].commodity.clone(),
        consensus_price: avg_price,
        unit: results[0].unit.clone(),
        series_id: results[0].series_id.clone(),
        observation_date: results[0].observation_date.clone(),
        source: results[0].source.clone(),
        num_executors,
        num_valid,
        price_range_pct: range_pct,
    };

    let json_bytes = serde_json::to_vec(&output)?;
    Process::success(&json_bytes);
}
