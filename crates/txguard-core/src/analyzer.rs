/// Risk Analysis Engine
///
/// Applies a set of heuristic rules to a decoded transaction and optional
/// simulation result, returning a `RiskReport` with a 0–100 risk score and
/// a list of typed warnings.
///
/// Design goal: each rule is isolated and easy to add/remove.  The score is
/// the *clamped sum* of individual warning contributions.
use std::collections::HashSet;
use crate::{
    parser::is_known_program,
    types::{
        AnalysisResult, DecodedAction, ParsedTransaction, RiskReport, RiskSeverity, RiskWarning,
        SimulationResult,
    },
};

// ─── Thresholds ───────────────────────────────────────────────────────────────

/// SOL amount above which a transfer is flagged as "large"
const LARGE_SOL_THRESHOLD: f64 = 10.0;
/// Token raw-units above which a transfer is flagged (before decimals)
const LARGE_TOKEN_UNITS: u64 = 1_000_000_000_000; // 1e12 raw units
/// Token delegated amount above which an approval is flagged
const LARGE_APPROVAL_UNITS: u64 = u64::MAX / 2;

// ─── Public API ───────────────────────────────────────────────────────────────

pub struct RiskAnalyzer;

impl RiskAnalyzer {
    pub fn analyze(
        tx: &ParsedTransaction,
        simulation: Option<&SimulationResult>,
    ) -> RiskReport {
        let mut warnings: Vec<RiskWarning> = Vec::new();

        // --- Rule set ------------------------------------------------------------
        check_unknown_programs(tx, &mut warnings);
        check_large_sol_transfers(tx, &mut warnings);
        check_large_token_transfers(tx, &mut warnings);
        check_new_token_accounts(tx, &mut warnings);
        check_authority_changes(tx, &mut warnings);
        check_dangerous_approvals(tx, &mut warnings);
        check_mint_instructions(tx, &mut warnings);
        check_simulation_failure(simulation, &mut warnings);
        check_writable_system_programs(tx, &mut warnings);
        check_many_instructions(tx, &mut warnings);

        // --- Aggregate score ------------------------------------------------------
        let raw_score: u32 = warnings.iter().map(|w| w.score_contribution as u32).sum();
        let risk_score = raw_score.min(100) as u8;
        let severity = RiskSeverity::from_score(risk_score);

        let summary = build_summary(risk_score, &warnings, tx);

        RiskReport {
            risk_score,
            severity,
            warnings,
            summary,
        }
    }

    /// Convenience wrapper that constructs the full `AnalysisResult`.
    pub fn build_result(
        tx: ParsedTransaction,
        simulation: Option<SimulationResult>,
    ) -> AnalysisResult {
        let report = Self::analyze(&tx, simulation.as_ref());
        AnalysisResult {
            transaction: tx,
            simulation,
            risk_report: report,
        }
    }
}

// ─── Individual Rules ─────────────────────────────────────────────────────────

/// Programs not in the known-good list increase risk.
fn check_unknown_programs(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    let unknown: Vec<&str> = tx
        .instructions
        .iter()
        .map(|ix| ix.program_id.as_str())
        .filter(|id| !is_known_program(id))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    for program_id in unknown {
        warnings.push(RiskWarning {
            code: "UNKNOWN_PROGRAM".into(),
            message: format!(
                "Instruction targets unknown program {}…{} — verify before signing",
                &program_id[..8],
                &program_id[program_id.len() - 4..]
            ),
            severity: RiskSeverity::High,
            score_contribution: 25,
        });
    }
}

/// Flags SOL transfers above `LARGE_SOL_THRESHOLD`.
fn check_large_sol_transfers(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    for ix in &tx.instructions {
        if let Some(DecodedAction::SystemTransfer { sol, to, .. }) = &ix.decoded {
            if *sol >= LARGE_SOL_THRESHOLD {
                warnings.push(RiskWarning {
                    code: "LARGE_SOL_TRANSFER".into(),
                    message: format!(
                        "Transaction transfers {:.2} SOL to {}… — unusually large amount",
                        sol,
                        &to[..8]
                    ),
                    severity: RiskSeverity::Medium,
                    score_contribution: 20,
                });
            }
        }
    }
}

/// Flags token transfers with very large amounts.
fn check_large_token_transfers(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    for ix in &tx.instructions {
        let (amount, destination) = match &ix.decoded {
            Some(DecodedAction::TokenTransfer { amount, destination, .. }) => {
                (*amount, destination.clone())
            }
            Some(DecodedAction::TokenTransferChecked { amount, destination, .. }) => {
                (*amount, destination.clone())
            }
            _ => continue,
        };

        if amount >= LARGE_TOKEN_UNITS {
            warnings.push(RiskWarning {
                code: "LARGE_TOKEN_TRANSFER".into(),
                message: format!(
                    "Token transfer of {} raw units to {}… — verify decimals and amount",
                    amount,
                    &destination[..8]
                ),
                severity: RiskSeverity::Medium,
                score_contribution: 15,
            });
        }
    }
}

/// Creating new token accounts may indicate account farming or phishing setup.
fn check_new_token_accounts(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    let count = tx.instructions.iter().filter(|ix| {
        matches!(
            &ix.decoded,
            Some(DecodedAction::CreateAssociatedTokenAccount { .. })
                | Some(DecodedAction::TokenInitializeAccount { .. })
        )
    }).count();

    if count > 0 {
        warnings.push(RiskWarning {
            code: "NEW_TOKEN_ACCOUNT".into(),
            message: format!(
                "{} new token account(s) will be created — ensure you recognise the mint(s)",
                count
            ),
            severity: RiskSeverity::Low,
            score_contribution: 5 * count as u8,
        });
    }
}

/// Authority changes (SetAuthority) are high-risk — they can transfer ownership.
fn check_authority_changes(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    for ix in &tx.instructions {
        if let Some(DecodedAction::TokenSetAuthority {
            account,
            authority_type,
            new_authority,
        }) = &ix.decoded
        {
            let target = new_authority.as_deref().unwrap_or("None (revoked)");
            warnings.push(RiskWarning {
                code: "AUTHORITY_CHANGE".into(),
                message: format!(
                    "{} authority on account {}… changed → {} — this can be irreversible",
                    authority_type,
                    &account[..8],
                    if target == "None (revoked)" { target.to_string() } else { format!("{}…", &target[..8]) }
                ),
                severity: RiskSeverity::High,
                score_contribution: 30,
            });
        }
    }
}

/// Unlimited or very large token approvals are a common phishing vector.
fn check_dangerous_approvals(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    for ix in &tx.instructions {
        if let Some(DecodedAction::TokenApprove { delegate, amount, .. }) = &ix.decoded {
            if *amount >= LARGE_APPROVAL_UNITS {
                warnings.push(RiskWarning {
                    code: "UNLIMITED_TOKEN_APPROVAL".into(),
                    message: format!(
                        "Effectively unlimited token approval granted to delegate {}… — \
                         this is a common phishing vector",
                        &delegate[..8]
                    ),
                    severity: RiskSeverity::Critical,
                    score_contribution: 40,
                });
            } else {
                warnings.push(RiskWarning {
                    code: "TOKEN_APPROVAL".into(),
                    message: format!(
                        "Token approval of {} units to {}… — delegate can spend without further confirmation",
                        amount,
                        &delegate[..8]
                    ),
                    severity: RiskSeverity::Medium,
                    score_contribution: 10,
                });
            }
        }
    }
}

/// Minting new tokens changes total supply.
fn check_mint_instructions(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    for ix in &tx.instructions {
        if let Some(DecodedAction::TokenMintTo { mint, amount, .. }) = &ix.decoded {
            warnings.push(RiskWarning {
                code: "MINT_TOKENS".into(),
                message: format!(
                    "Minting {} new tokens of mint {}… — increases total supply",
                    amount,
                    &mint[..8]
                ),
                severity: RiskSeverity::Medium,
                score_contribution: 15,
            });
        }
        if let Some(DecodedAction::TokenInitializeMint { .. }) = &ix.decoded {
            warnings.push(RiskWarning {
                code: "NEW_MINT".into(),
                message: "New token mint is being initialised — verify you intend to create a new token".into(),
                severity: RiskSeverity::Low,
                score_contribution: 5,
            });
        }
    }
}

/// A failed simulation means the transaction will definitely fail on-chain.
fn check_simulation_failure(
    simulation: Option<&SimulationResult>,
    warnings: &mut Vec<RiskWarning>,
) {
    if let Some(sim) = simulation {
        if !sim.success {
            let error = sim.error.as_deref().unwrap_or("unknown error");
            warnings.push(RiskWarning {
                code: "SIMULATION_FAILED".into(),
                message: format!("Simulation failed: {} — transaction will be rejected on-chain", error),
                severity: RiskSeverity::Critical,
                score_contribution: 35,
            });
        }
    }
}

/// Transactions that mark well-known read-only programs (system program, etc.)
/// as writable are suspicious.
fn check_writable_system_programs(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    const IMMUTABLE_PROGRAMS: &[&str] = &[
        "11111111111111111111111111111111",
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
        "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJe1bE9",
        "ComputeBudget111111111111111111111111111111",
    ];

    for account in &tx.accounts {
        if account.is_writable && IMMUTABLE_PROGRAMS.contains(&account.pubkey.as_str()) {
            warnings.push(RiskWarning {
                code: "WRITABLE_SYSTEM_PROGRAM".into(),
                message: format!(
                    "System program {} is marked writable — this is abnormal",
                    &account.pubkey[..8]
                ),
                severity: RiskSeverity::Critical,
                score_contribution: 40,
            });
        }
    }
}

/// Transactions with many instructions may be obfuscating their true intent.
fn check_many_instructions(tx: &ParsedTransaction, warnings: &mut Vec<RiskWarning>) {
    if tx.instructions.len() > 10 {
        warnings.push(RiskWarning {
            code: "MANY_INSTRUCTIONS".into(),
            message: format!(
                "Transaction contains {} instructions — review each carefully",
                tx.instructions.len()
            ),
            severity: RiskSeverity::Low,
            score_contribution: 5,
        });
    }
}

// ─── Summary Builder ─────────────────────────────────────────────────────────

fn build_summary(score: u8, warnings: &[RiskWarning], tx: &ParsedTransaction) -> String {
    if score == 0 {
        return format!(
            "Low-risk transaction with {} instruction(s). No suspicious patterns detected.",
            tx.instructions.len()
        );
    }

    let top = warnings
        .iter()
        .max_by_key(|w| w.score_contribution)
        .map(|w| w.message.clone())
        .unwrap_or_default();

    let severity_label = RiskSeverity::from_score(score);
    let label = match severity_label {
        RiskSeverity::Low => "Low-risk",
        RiskSeverity::Medium => "Moderate risk",
        RiskSeverity::High => "HIGH RISK",
        RiskSeverity::Critical => "⚠️ CRITICAL RISK",
    };

    format!(
        "{} (score {}/100) — {} warning(s). Top concern: {}",
        label,
        score,
        warnings.len(),
        top
    )
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::TransactionParser;
    use crate::decoder::decode_transaction;
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use solana_sdk::{
        message::Message,
        pubkey::Pubkey,
        signature::{Keypair, Signer},
        system_instruction,
        transaction::Transaction,
    };

    fn analyzed_transfer(lamports: u64) -> RiskReport {
        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, lamports);
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());

        let mut parsed = TransactionParser::parse_base64(&b64).unwrap();
        decode_transaction(&mut parsed);
        RiskAnalyzer::analyze(&parsed, None)
    }

    #[test]
    fn small_transfer_is_low_risk() {
        let report = analyzed_transfer(100_000); // 0.0001 SOL
        assert!(report.risk_score < 31, "score={}", report.risk_score);
        assert_eq!(report.severity, RiskSeverity::Low);
        assert!(
            report.warnings.iter().all(|w| w.code != "LARGE_SOL_TRANSFER"),
            "should not flag small transfer"
        );
    }

    #[test]
    fn large_sol_transfer_flagged() {
        let report = analyzed_transfer(50_000_000_000); // 50 SOL
        assert!(
            report.warnings.iter().any(|w| w.code == "LARGE_SOL_TRANSFER"),
            "should flag large SOL transfer"
        );
        assert!(report.risk_score >= 20);
    }

    #[test]
    fn simulation_failure_raises_score() {
        let sim = SimulationResult {
            success: false,
            error: Some("InsufficientFunds".into()),
            logs: vec![],
            units_consumed: None,
            balance_changes: vec![],
        };

        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 1_000);
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());

        let mut parsed = TransactionParser::parse_base64(&b64).unwrap();
        decode_transaction(&mut parsed);

        let report = RiskAnalyzer::analyze(&parsed, Some(&sim));
        assert!(
            report.warnings.iter().any(|w| w.code == "SIMULATION_FAILED"),
            "should flag simulation failure"
        );
        assert!(report.risk_score >= 35);
    }

    #[test]
    fn score_is_capped_at_100() {
        // Simulate a transaction with multiple critical warnings
        let sim = SimulationResult {
            success: false,
            error: Some("Error".into()),
            logs: vec![],
            units_consumed: None,
            balance_changes: vec![],
        };

        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        // 100 SOL — triggers LARGE_SOL_TRANSFER
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 100_000_000_000);
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());
        let mut parsed = TransactionParser::parse_base64(&b64).unwrap();
        decode_transaction(&mut parsed);

        let report = RiskAnalyzer::analyze(&parsed, Some(&sim));
        assert!(report.risk_score <= 100, "score must be capped at 100");
    }

    #[test]
    fn summary_is_populated() {
        let report = analyzed_transfer(50_000_000_000);
        assert!(!report.summary.is_empty());
    }
}
