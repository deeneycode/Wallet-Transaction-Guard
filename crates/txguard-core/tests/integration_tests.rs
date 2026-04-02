/// Integration tests for txguard-core
///
/// These tests exercise the full pipeline: parse → decode → analyze.
/// They run without any network calls (simulation is exercised separately
/// with mocked data since we don't call real devnet in unit tests).
use base64::{engine::general_purpose::STANDARD, Engine as _};
use solana_sdk::{
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use txguard_core::{
    decode_transaction, RiskAnalyzer, RiskSeverity, SimulationResult, TransactionParser,
};

// ─── Fixture builders ─────────────────────────────────────────────────────────

fn valid_small_transfer() -> String {
    let payer = Keypair::new();
    let recipient = Pubkey::new_unique();
    // 0.001 SOL — clearly safe
    let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 1_000_000);
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
    STANDARD.encode(bincode::serialize(&tx).unwrap())
}

fn suspicious_large_transfer() -> String {
    let payer = Keypair::new();
    let recipient = Pubkey::new_unique();
    // 50 SOL — triggers LARGE_SOL_TRANSFER
    let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 50_000_000_000);
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
    STANDARD.encode(bincode::serialize(&tx).unwrap())
}

fn multi_instruction_transfer() -> String {
    let payer = Keypair::new();
    // 15 instructions — triggers MANY_INSTRUCTIONS
    let ixs: Vec<_> = (0..15)
        .map(|_| system_instruction::transfer(&payer.pubkey(), &Pubkey::new_unique(), 1_000))
        .collect();
    let msg = Message::new(&ixs, Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
    STANDARD.encode(bincode::serialize(&tx).unwrap())
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[test]
fn full_pipeline_valid_transfer() {
    let b64 = valid_small_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);
    let report = RiskAnalyzer::analyze(&parsed, None);

    assert_eq!(report.severity, RiskSeverity::Low);
    assert!(report.risk_score < 31);
    assert!(!report.summary.is_empty());
}

#[test]
fn full_pipeline_suspicious_transfer() {
    let b64 = suspicious_large_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);
    let report = RiskAnalyzer::analyze(&parsed, None);

    assert!(
        report.warnings.iter().any(|w| w.code == "LARGE_SOL_TRANSFER"),
        "Expected LARGE_SOL_TRANSFER warning"
    );
    assert!(report.risk_score >= 20);
}

#[test]
fn full_pipeline_many_instructions() {
    let b64 = multi_instruction_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);
    let report = RiskAnalyzer::analyze(&parsed, None);

    assert!(
        report.warnings.iter().any(|w| w.code == "MANY_INSTRUCTIONS"),
        "Expected MANY_INSTRUCTIONS warning"
    );
}

#[test]
fn failed_simulation_is_critical() {
    let b64 = valid_small_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);

    let failing_sim = SimulationResult {
        success: false,
        error: Some("InstructionError: Custom(3)".into()),
        logs: vec!["Program log: AnchorError occurred.".into()],
        units_consumed: Some(5000),
        balance_changes: vec![],
    };

    let report = RiskAnalyzer::analyze(&parsed, Some(&failing_sim));
    assert!(
        report.warnings.iter().any(|w| w.code == "SIMULATION_FAILED"),
        "Expected SIMULATION_FAILED warning"
    );
    assert!(report.risk_score >= 35);
}

#[test]
fn build_result_combines_all_fields() {
    let b64 = valid_small_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);

    let result = RiskAnalyzer::build_result(parsed, None);

    assert!(!result.transaction.instructions.is_empty());
    assert!(result.simulation.is_none());
    assert!(result.risk_report.risk_score <= 100);
}

#[test]
fn instruction_summaries_are_populated() {
    let b64 = valid_small_transfer();
    let mut parsed = TransactionParser::parse_base64(&b64).expect("parse failed");
    decode_transaction(&mut parsed);

    for ix in &parsed.instructions {
        if let Some(action) = &ix.decoded {
            let summary = action.summary();
            assert!(!summary.is_empty(), "summary should not be empty");
        }
    }
}
