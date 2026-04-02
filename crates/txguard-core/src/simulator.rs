/// RPC Simulation Engine
///
/// We talk directly to the Solana JSON-RPC endpoint using `reqwest` to call
/// `simulateTransaction`.  This avoids `solana-client` version pinning issues
/// and gives us full control over the request/response structure.
use serde::Deserialize;
use tracing::{debug, warn};

use crate::{
    error::{Result, TxGuardError},
    types::{BalanceChange, SimulationResult},
};

pub const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
pub const DEVNET_RPC_URL: &str = "https://api.devnet.solana.com";
pub const TESTNET_RPC_URL: &str = "https://api.testnet.solana.com";

// ─── RPC response shapes ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct RpcResponse {
    result: Option<RpcResult>,
    error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
struct RpcResult {
    value: SimulateValue,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct SimulateValue {
    err: Option<serde_json::Value>,
    logs: Option<Vec<String>>,
    #[serde(rename = "unitsConsumed")]
    units_consumed: Option<u64>,
    accounts: Option<Vec<Option<AccountData>>>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct AccountData {
    lamports: u64,
    owner: String,
    data: serde_json::Value,
    executable: bool,
    #[serde(rename = "rentEpoch")]
    rent_epoch: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct RpcError {
    message: String,
}

// ─── Public API ───────────────────────────────────────────────────────────────

pub struct Simulator {
    rpc_url: String,
    client: reqwest::Client,
}

impl Simulator {
    pub fn new(rpc_url: impl Into<String>) -> Self {
        Self {
            rpc_url: rpc_url.into(),
            client: reqwest::Client::new(),
        }
    }

    pub fn mainnet() -> Self {
        Self::new(DEFAULT_RPC_URL)
    }

    pub fn devnet() -> Self {
        Self::new(DEVNET_RPC_URL)
    }

    /// Simulate a transaction given its base64 wire encoding.
    ///
    /// We set:
    /// - `sigVerify: false`  — so unsigned test transactions work
    /// - `replaceRecentBlockhash: true` — so stale blockhash doesn't block simulation
    /// - `commitment: "confirmed"`
    pub async fn simulate_base64(&self, base64_tx: &str) -> Result<SimulationResult> {
        debug!(url = %self.rpc_url, "Calling simulateTransaction");

        let payload = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "simulateTransaction",
            "params": [
                base64_tx.trim(),
                {
                    "encoding": "base64",
                    "sigVerify": false,
                    "replaceRecentBlockhash": true,
                    "commitment": "confirmed"
                }
            ]
        });

        let resp = self
            .client
            .post(&self.rpc_url)
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(TxGuardError::Http)?;

        let rpc: RpcResponse = resp.json().await.map_err(TxGuardError::Http)?;

        if let Some(err) = rpc.error {
            return Err(TxGuardError::Rpc(err.message));
        }

        let value = rpc
            .result
            .ok_or_else(|| TxGuardError::Rpc("Empty result from RPC".into()))?
            .value;

        let success = value.err.is_none();
        let error = value.err.as_ref().map(|e| format_rpc_error(e));
        let logs = value.logs.unwrap_or_default();
        let units_consumed = value.units_consumed;

        // We don't request pre-simulation account data in the basic call, so
        // balance_changes is populated from log parsing as a best-effort.
        let balance_changes = parse_balance_changes_from_logs(&logs);

        Ok(SimulationResult {
            success,
            error,
            logs,
            units_consumed,
            balance_changes,
        })
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Converts the RPC error value to a human-readable string.
fn format_rpc_error(err: &serde_json::Value) -> String {
    match err {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(map) => {
            // Many errors look like `{"InstructionError": [0, {"Custom": 1}]}`
            serde_json::to_string(map).unwrap_or_else(|_| "unknown error".into())
        }
        other => other.to_string(),
    }
}

/// Attempt to extract balance change information from simulation logs.
///
/// Solana runtime emits lines like:
///   "Program log: Transfer: 1000000000 lamports from A to B"
/// This is a best-effort extraction; real balance changes require the
/// `accounts` field in the simulate request.
fn parse_balance_changes_from_logs(logs: &[String]) -> Vec<BalanceChange> {
    // At this level we don't have pre-balances, so we return an empty vec.
    // A production implementation would pass `accounts` in the RPC request
    // and diff pre/post values.
    let _ = logs; // suppress unused warning
    vec![]
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_string_error() {
        let err = serde_json::Value::String("InsufficientFunds".into());
        assert_eq!(format_rpc_error(&err), "InsufficientFunds");
    }

    #[test]
    fn format_object_error() {
        let err = serde_json::json!({"InstructionError": [0, {"Custom": 6000}]});
        let result = format_rpc_error(&err);
        assert!(result.contains("InstructionError"));
    }
}
