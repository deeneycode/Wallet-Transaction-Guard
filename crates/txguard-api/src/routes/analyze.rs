use axum::Json;
use tracing::{info, instrument};
use txguard_core::{
    decode_transaction, AnalysisResult, AnalyzeRequest, RiskAnalyzer, Simulator,
    TransactionParser,
    simulator::DEFAULT_RPC_URL,
};

use crate::error::{ApiError, ApiResult};

/// POST /analyze
///
/// Accepts a base64 transaction, runs the full pipeline:
///   parse → decode → simulate (optional) → analyze
/// Returns a complete `AnalysisResult` as JSON.
#[instrument(skip(req), fields(simulate = ?req.simulate))]
pub async fn analyze(Json(req): Json<AnalyzeRequest>) -> ApiResult<Json<AnalysisResult>> {
    if req.transaction.trim().is_empty() {
        return Err(ApiError::BadRequest("transaction field is required".into()));
    }

    info!("Parsing transaction");
    let mut parsed = TransactionParser::parse_base64(&req.transaction)?;

    info!(
        version = ?parsed.version,
        instructions = parsed.instructions.len(),
        "Decoding instructions"
    );
    decode_transaction(&mut parsed);

    let should_simulate = req.simulate.unwrap_or(true);
    let simulation = if should_simulate {
        let rpc_url = req
            .rpc_url
            .as_deref()
            .unwrap_or(DEFAULT_RPC_URL);

        info!(rpc_url, "Running simulation");
        let simulator = Simulator::new(rpc_url);

        match simulator.simulate_base64(&req.transaction).await {
            Ok(sim) => {
                info!(success = sim.success, "Simulation complete");
                Some(sim)
            }
            Err(e) => {
                // Simulation failure is non-fatal; we still return analysis
                tracing::warn!("Simulation error (non-fatal): {}", e);
                None
            }
        }
    } else {
        None
    };

    let result = RiskAnalyzer::build_result(parsed, simulation);
    info!(risk_score = result.risk_report.risk_score, "Analysis complete");

    Ok(Json(result))
}
