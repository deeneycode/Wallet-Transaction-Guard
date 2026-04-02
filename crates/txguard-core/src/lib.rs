/// txguard-core — transaction analysis engine
///
/// Public API surface:
/// - `TransactionParser::parse_base64()`  → `ParsedTransaction`
/// - `decode_transaction()`               → fills `decoded` on each instruction
/// - `RiskAnalyzer::analyze()`            → `RiskReport`
/// - `RiskAnalyzer::build_result()`       → `AnalysisResult`
/// - `Simulator::new(rpc_url).simulate_base64()` → `SimulationResult`
pub mod analyzer;
pub mod decoder;
pub mod error;
pub mod parser;
pub mod simulator;
pub mod types;

// Re-export the most commonly used items for convenience.
pub use analyzer::RiskAnalyzer;
pub use decoder::decode_transaction;
pub use error::{Result, TxGuardError};
pub use parser::TransactionParser;
pub use simulator::Simulator;
pub use types::*;
