use axum::Json;
use tracing::instrument;
use txguard_core::{simulator::DEFAULT_RPC_URL, SimulateRequest, SimulationResult, Simulator};

use crate::error::{ApiError, ApiResult};

/// POST /simulate
///
/// Directly calls `simulateTransaction` on the requested RPC endpoint.
/// Useful when the caller already knows the risk profile and just wants
/// simulation logs/balance changes.
#[instrument(skip(req))]
pub async fn simulate(Json(req): Json<SimulateRequest>) -> ApiResult<Json<SimulationResult>> {
    if req.transaction.trim().is_empty() {
        return Err(ApiError::BadRequest("transaction field is required".into()));
    }

    let rpc_url = req.rpc_url.as_deref().unwrap_or(DEFAULT_RPC_URL);
    let simulator = Simulator::new(rpc_url);

    let result = simulator.simulate_base64(&req.transaction).await?;
    Ok(Json(result))
}
