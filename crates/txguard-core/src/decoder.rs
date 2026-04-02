/// Instruction Decoder
///
/// Takes a `ParsedTransaction` (with `decoded: None` on every instruction) and
/// fills in the `decoded` field with a typed `DecodedAction`.
///
/// Each program gets its own decoder function.  Unknown programs fall back to
/// `DecodedAction::Unknown` which at least exposes the discriminant.
use base64::{engine::general_purpose::STANDARD, Engine as _};
use tracing::warn;

use crate::types::{DecodedAction, ParsedInstruction, ParsedTransaction};

// ─── Well-known program IDs ──────────────────────────────────────────────────

const SYSTEM_PROGRAM: &str = "11111111111111111111111111111111";
const SPL_TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
const ATA_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJe1bE9";
const COMPUTE_BUDGET: &str = "ComputeBudget111111111111111111111111111111";

// ─── Public API ───────────────────────────────────────────────────────────────

/// Decode every instruction in the transaction in-place.
/// Never returns an error — unknown/malformed instructions produce `DecodedAction::Unknown`.
pub fn decode_transaction(tx: &mut ParsedTransaction) {
    for ix in tx.instructions.iter_mut() {
        let raw = match STANDARD.decode(&ix.data_base64) {
            Ok(b) => b,
            Err(e) => {
                warn!("base64 decode failed for instruction: {}", e);
                ix.decoded = Some(unknown_action(&[]));
                continue;
            }
        };

        ix.decoded = Some(match ix.program_id.as_str() {
            SYSTEM_PROGRAM => decode_system(&raw, &ix.accounts),
            SPL_TOKEN | TOKEN_2022 => decode_spl_token(&raw, &ix.accounts),
            ATA_PROGRAM => decode_ata(&raw, &ix.accounts),
            COMPUTE_BUDGET => decode_compute_budget(&raw),
            _ => unknown_action(&raw),
        });
    }
}

// ─── System Program ──────────────────────────────────────────────────────────
//
// Wire format: 4-byte little-endian instruction type tag, followed by payload.
// Reference: https://github.com/solana-labs/solana/blob/master/sdk/program/src/system_instruction.rs

fn decode_system(data: &[u8], accounts: &[String]) -> DecodedAction {
    if data.len() < 4 {
        return unknown_action(data);
    }
    let tag = u32::from_le_bytes(data[..4].try_into().unwrap());

    match tag {
        // CreateAccount: lamports(u64) + space(u64) + owner(Pubkey/32 bytes)
        0 => {
            if data.len() < 4 + 8 + 8 + 32 {
                return unknown_action(data);
            }
            let lamports = u64::from_le_bytes(data[4..12].try_into().unwrap());
            let space = u64::from_le_bytes(data[12..20].try_into().unwrap());
            let owner = bs58_from_bytes(&data[20..52]);
            DecodedAction::SystemCreateAccount {
                funder: nth_account(accounts, 0),
                new_account: nth_account(accounts, 1),
                lamports,
                space,
                owner,
            }
        }

        // Assign: owner(Pubkey/32 bytes)
        1 => {
            if data.len() < 4 + 32 {
                return unknown_action(data);
            }
            let owner = bs58_from_bytes(&data[4..36]);
            DecodedAction::SystemAssign {
                account: nth_account(accounts, 0),
                owner,
            }
        }

        // Transfer: lamports(u64)
        2 => {
            if data.len() < 4 + 8 {
                return unknown_action(data);
            }
            let lamports = u64::from_le_bytes(data[4..12].try_into().unwrap());
            let sol = lamports as f64 / 1_000_000_000.0;
            DecodedAction::SystemTransfer {
                from: nth_account(accounts, 0),
                to: nth_account(accounts, 1),
                lamports,
                sol,
            }
        }

        _ => unknown_action(data),
    }
}

// ─── SPL Token Program ────────────────────────────────────────────────────────
//
// Wire format: 1-byte instruction tag, followed by payload.
// Reference: https://github.com/solana-labs/solana-program-library/blob/master/token/program/src/instruction.rs

fn decode_spl_token(data: &[u8], accounts: &[String]) -> DecodedAction {
    if data.is_empty() {
        return unknown_action(data);
    }
    let tag = data[0];

    match tag {
        // InitializeMint: decimals(u8) + mint_authority(Pubkey) + freeze_authority(COption<Pubkey>)
        0 => {
            if data.len() < 1 + 1 + 32 {
                return unknown_action(data);
            }
            let decimals = data[1];
            let mint_authority = bs58_from_bytes(&data[2..34]);
            let freeze_authority = if data.len() >= 1 + 1 + 32 + 4 + 32 {
                let present = u32::from_le_bytes(data[34..38].try_into().unwrap());
                if present == 1 {
                    Some(bs58_from_bytes(&data[38..70]))
                } else {
                    None
                }
            } else {
                None
            };
            DecodedAction::TokenInitializeMint {
                mint: nth_account(accounts, 0),
                decimals,
                mint_authority,
                freeze_authority,
            }
        }

        // InitializeAccount
        1 => DecodedAction::TokenInitializeAccount {
            account: nth_account(accounts, 0),
            mint: nth_account(accounts, 1),
            owner: nth_account(accounts, 2),
        },

        // Transfer: amount(u64)
        3 => {
            if data.len() < 1 + 8 {
                return unknown_action(data);
            }
            let amount = u64::from_le_bytes(data[1..9].try_into().unwrap());
            DecodedAction::TokenTransfer {
                source: nth_account(accounts, 0),
                destination: nth_account(accounts, 1),
                authority: nth_account(accounts, 2),
                amount,
            }
        }

        // Approve: amount(u64)
        4 => {
            if data.len() < 1 + 8 {
                return unknown_action(data);
            }
            let amount = u64::from_le_bytes(data[1..9].try_into().unwrap());
            DecodedAction::TokenApprove {
                source: nth_account(accounts, 0),
                delegate: nth_account(accounts, 1),
                owner: nth_account(accounts, 2),
                amount,
            }
        }

        // Revoke
        5 => DecodedAction::TokenRevokeApproval {
            source: nth_account(accounts, 0),
            owner: nth_account(accounts, 1),
        },

        // SetAuthority: authority_type(u8) + new_authority(COption<Pubkey>)
        6 => {
            if data.len() < 1 + 1 + 4 {
                return unknown_action(data);
            }
            let authority_type_byte = data[1];
            let authority_type = match authority_type_byte {
                0 => "MintTokens",
                1 => "FreezeAccount",
                2 => "AccountOwner",
                3 => "CloseAccount",
                _ => "Unknown",
            };
            let present = u32::from_le_bytes(data[2..6].try_into().unwrap());
            let new_authority = if present == 1 && data.len() >= 1 + 1 + 4 + 32 {
                Some(bs58_from_bytes(&data[6..38]))
            } else {
                None
            };
            DecodedAction::TokenSetAuthority {
                account: nth_account(accounts, 0),
                new_authority,
                authority_type: authority_type.to_string(),
            }
        }

        // MintTo: amount(u64)
        7 => {
            if data.len() < 1 + 8 {
                return unknown_action(data);
            }
            let amount = u64::from_le_bytes(data[1..9].try_into().unwrap());
            DecodedAction::TokenMintTo {
                mint: nth_account(accounts, 0),
                destination: nth_account(accounts, 1),
                authority: nth_account(accounts, 2),
                amount,
            }
        }

        // Burn: amount(u64)
        8 => {
            if data.len() < 1 + 8 {
                return unknown_action(data);
            }
            let amount = u64::from_le_bytes(data[1..9].try_into().unwrap());
            DecodedAction::TokenBurn {
                account: nth_account(accounts, 0),
                mint: nth_account(accounts, 1),
                authority: nth_account(accounts, 2),
                amount,
            }
        }

        // CloseAccount
        9 => DecodedAction::TokenCloseAccount {
            account: nth_account(accounts, 0),
            destination: nth_account(accounts, 1),
            authority: nth_account(accounts, 2),
        },

        // TransferChecked: amount(u64) + decimals(u8)
        12 => {
            if data.len() < 1 + 8 + 1 {
                return unknown_action(data);
            }
            let amount = u64::from_le_bytes(data[1..9].try_into().unwrap());
            let decimals = data[9];
            DecodedAction::TokenTransferChecked {
                source: nth_account(accounts, 0),
                mint: nth_account(accounts, 1),
                destination: nth_account(accounts, 2),
                authority: nth_account(accounts, 3),
                amount,
                decimals,
            }
        }

        _ => unknown_action(data),
    }
}

// ─── Associated Token Account Program ─────────────────────────────────────────

fn decode_ata(data: &[u8], accounts: &[String]) -> DecodedAction {
    // v1 has no discriminant (empty data) = Create
    // v1.1 has a 1-byte discriminant: 0 = Create, 1 = CreateIdempotent
    let idempotent = match data.first() {
        None | Some(0) => false,
        Some(1) => true,
        _ => false,
    };

    DecodedAction::CreateAssociatedTokenAccount {
        payer: nth_account(accounts, 0),
        associated_token_account: nth_account(accounts, 1),
        wallet: nth_account(accounts, 2),
        mint: nth_account(accounts, 3),
        idempotent,
    }
}

// ─── Compute Budget ───────────────────────────────────────────────────────────
//
// Wire format: 1-byte tag, then payload.

fn decode_compute_budget(data: &[u8]) -> DecodedAction {
    if data.is_empty() {
        return unknown_action(data);
    }
    match data[0] {
        // SetComputeUnitLimit: units(u32)
        2 => {
            if data.len() < 5 {
                return unknown_action(data);
            }
            let units = u32::from_le_bytes(data[1..5].try_into().unwrap());
            DecodedAction::SetComputeUnitLimit { units }
        }
        // SetComputeUnitPrice: micro_lamports(u64)
        3 => {
            if data.len() < 9 {
                return unknown_action(data);
            }
            let micro_lamports = u64::from_le_bytes(data[1..9].try_into().unwrap());
            DecodedAction::SetComputeUnitPrice { micro_lamports }
        }
        _ => unknown_action(data),
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn unknown_action(data: &[u8]) -> DecodedAction {
    let disc: String = data
        .iter()
        .take(8)
        .map(|b| format!("{:02x}", b))
        .collect();
    DecodedAction::Unknown { discriminant_hex: disc }
}

fn nth_account(accounts: &[String], n: usize) -> String {
    accounts
        .get(n)
        .cloned()
        .unwrap_or_else(|| format!("<missing_account_{}>", n))
}

fn bs58_from_bytes(bytes: &[u8]) -> String {
    // solana_sdk already pulls in bs58 transitively; use it directly.
    bs58::encode(bytes).into_string()
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::TransactionParser;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use solana_sdk::{
        message::Message,
        pubkey::Pubkey,
        signature::{Keypair, Signer},
        system_instruction,
        transaction::Transaction,
    };

    fn parse_and_decode(b64: &str) -> ParsedTransaction {
        let mut tx = TransactionParser::parse_base64(b64).unwrap();
        decode_transaction(&mut tx);
        tx
    }

    fn make_transfer_b64() -> String {
        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 2_000_000_000); // 2 SOL
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        STANDARD.encode(bincode::serialize(&tx).unwrap())
    }

    #[test]
    fn decode_system_transfer() {
        let b64 = make_transfer_b64();
        let tx = parse_and_decode(&b64);
        let ix = &tx.instructions[0];

        match ix.decoded.as_ref().unwrap() {
            DecodedAction::SystemTransfer { lamports, sol, .. } => {
                assert_eq!(*lamports, 2_000_000_000);
                assert!((sol - 2.0).abs() < 1e-9, "sol should be 2.0");
            }
            other => panic!("Unexpected decoded action: {:?}", other),
        }
    }

    #[test]
    fn summary_is_non_empty() {
        let b64 = make_transfer_b64();
        let tx = parse_and_decode(&b64);
        let summary = tx.instructions[0].decoded.as_ref().unwrap().summary();
        assert!(!summary.is_empty());
        assert!(summary.contains("SOL"), "summary should mention SOL");
    }

    #[test]
    fn unknown_program_falls_back_gracefully() {
        // Inject a fake instruction with unknown program
        let mut ix = ParsedInstruction {
            program_id: "unknownprogramid111111111111111111111111111".to_string(),
            program_name: "Unknown Program".to_string(),
            accounts: vec![],
            data_base64: STANDARD.encode([0xde, 0xad, 0xbe, 0xef]),
            decoded: None,
        };
        let mut fake_tx = ParsedTransaction {
            version: crate::types::TransactionVersion::Legacy,
            signatures: vec![],
            accounts: vec![],
            instructions: vec![ix],
            recent_blockhash: String::new(),
            address_table_lookups: vec![],
        };
        decode_transaction(&mut fake_tx);

        match fake_tx.instructions[0].decoded.as_ref().unwrap() {
            DecodedAction::Unknown { discriminant_hex } => {
                assert_eq!(discriminant_hex, "deadbeef");
            }
            other => panic!("Expected Unknown, got {:?}", other),
        }
    }
}
