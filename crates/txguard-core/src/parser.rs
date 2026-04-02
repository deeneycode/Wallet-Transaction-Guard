/// Transaction Parser
///
/// Accepts a raw byte slice (deserialised from base64 input) and produces a
/// `ParsedTransaction`.  We attempt `VersionedTransaction` first (which covers
/// both v0 and legacy wire formats), falling back to the older `Transaction`
/// type for maximum compatibility.
use base64::{engine::general_purpose::STANDARD, Engine as _};
use solana_sdk::{
    message::{MessageHeader, VersionedMessage},
    transaction::{Transaction, VersionedTransaction},
};
use tracing::debug;

use crate::{
    error::{Result, TxGuardError},
    types::{AccountMeta, AddressTableLookup, ParsedInstruction, ParsedTransaction, TransactionVersion},
};

// ─── Well-known program IDs ───────────────────────────────────────────────────

/// Returns a friendly program name for display in the UI.
/// Returns `None` for completely unknown programs.
pub fn program_name(pubkey: &str) -> &'static str {
    match pubkey {
        "11111111111111111111111111111111" => "System Program",
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA" => "SPL Token",
        "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb" => "Token-2022",
        "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJe1bE9" => "Associated Token Account",
        "ComputeBudget111111111111111111111111111111" => "Compute Budget",
        "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr" => "Memo Program v2",
        "Memo1UhkJRfHyvLMcVucJwxXeuD728EqVDDwQDxFMNo" => "Memo Program v1",
        "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4" => "Jupiter v6",
        "JUPyiwrYJFskUPiHa7hkeR8VUtAeFoSYbKedZNsDvCN" => "Jupiter v4",
        "9W959DqEETiGZocYWCQPaJ6sBmUzgfxXfqGeTEdp3aQP" => "Orca Whirlpool",
        "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc" => "Orca Whirlpool v2",
        "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8" => "Raydium AMM v4",
        "EhhTKczWKXk67c6woTYo6oDFkZpbBFBQWAMhzUjKWgfj" => "Raydium AMM v3",
        "srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX" => "Serum DEX v3",
        "So1endDq2YkqhipRh3WViPa8hdiSpxWy6z3Z6tMCpAo" => "Solend",
        "mv3ekLzLbnVPNxjSKvqBpU3ZeZXPQdEC3bp5MDEBG68" => "Mango Markets",
        "namesLPneVptA9Z5rqUDD9tMTWEJwofgaYwp8cawRkX" => "Solana Name Service",
        "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s" => "Metaplex Token Metadata",
        "p1exdMJcjVao65QdewkaZRUnU6VPSXhus9n2GzWfh98" => "Metaplex",
        _ => "Unknown Program",
    }
}

pub fn is_known_program(pubkey: &str) -> bool {
    program_name(pubkey) != "Unknown Program"
}

// ─── Parser ───────────────────────────────────────────────────────────────────

pub struct TransactionParser;

impl TransactionParser {
    /// Entry point: accept base64-encoded wire-format transaction.
    pub fn parse_base64(input: &str) -> Result<ParsedTransaction> {
        let bytes = STANDARD.decode(input.trim()).map_err(TxGuardError::Base64Decode)?;
        Self::parse_bytes(&bytes)
    }

    /// Parse raw bytes (bincode-encoded Solana transaction).
    pub fn parse_bytes(bytes: &[u8]) -> Result<ParsedTransaction> {
        // VersionedTransaction covers both legacy and v0 wire formats.
        if let Ok(versioned) = bincode::deserialize::<VersionedTransaction>(bytes) {
            debug!("Deserialised as VersionedTransaction");
            return Self::from_versioned(versioned);
        }

        // Some older tooling emits the bare Transaction type.
        if let Ok(legacy) = bincode::deserialize::<Transaction>(bytes) {
            debug!("Deserialised as legacy Transaction");
            return Self::from_legacy(legacy);
        }

        Err(TxGuardError::Deserialize(
            "Bytes are not a valid Solana transaction (tried VersionedTransaction and Transaction)".into(),
        ))
    }

    // ── Internal helpers ────────────────────────────────────────────────────

    fn from_versioned(tx: VersionedTransaction) -> Result<ParsedTransaction> {
        match tx.message {
            VersionedMessage::Legacy(msg) => {
                let mut parsed = Self::parse_legacy_message_inner(&msg)?;
                parsed.signatures = tx.signatures.iter().map(|s| s.to_string()).collect();
                Ok(parsed)
            }
            VersionedMessage::V0(msg) => {
                let sigs: Vec<String> = tx.signatures.iter().map(|s| s.to_string()).collect();
                Self::parse_v0_message_inner(&msg, sigs)
            }
        }
    }

    fn from_legacy(tx: Transaction) -> Result<ParsedTransaction> {
        let sigs: Vec<String> = tx.signatures.iter().map(|s| s.to_string()).collect();
        let mut parsed = Self::parse_legacy_message_inner(&tx.message)?;
        parsed.signatures = sigs;
        Ok(parsed)
    }

    fn parse_legacy_message_inner(
        msg: &solana_sdk::message::Message,
    ) -> Result<ParsedTransaction> {
        let num_accounts = msg.account_keys.len();
        let header = &msg.header;

        let accounts: Vec<AccountMeta> = msg
            .account_keys
            .iter()
            .enumerate()
            .map(|(i, key)| AccountMeta {
                pubkey: key.to_string(),
                is_signer: is_signer_legacy(i, header),
                is_writable: is_writable_legacy(i, num_accounts, header),
            })
            .collect();

        let instructions = msg
            .instructions
            .iter()
            .map(|ix| {
                let program_id = msg.account_keys[ix.program_id_index as usize].to_string();
                let ix_accounts: Vec<String> = ix
                    .accounts
                    .iter()
                    .map(|&idx| msg.account_keys[idx as usize].to_string())
                    .collect();

                ParsedInstruction {
                    program_id: program_id.clone(),
                    program_name: program_name(&program_id).to_string(),
                    accounts: ix_accounts,
                    data_base64: STANDARD.encode(&ix.data),
                    decoded: None, // filled in by decoder stage
                }
            })
            .collect();

        Ok(ParsedTransaction {
            version: TransactionVersion::Legacy,
            signatures: vec![],
            accounts,
            instructions,
            recent_blockhash: msg.recent_blockhash.to_string(),
            address_table_lookups: vec![],
        })
    }

    fn parse_v0_message_inner(
        msg: &solana_sdk::message::v0::Message,
        signatures: Vec<String>,
    ) -> Result<ParsedTransaction> {
        let num_static = msg.account_keys.len();
        let header = &msg.header;

        let accounts: Vec<AccountMeta> = msg
            .account_keys
            .iter()
            .enumerate()
            .map(|(i, key)| AccountMeta {
                pubkey: key.to_string(),
                is_signer: is_signer_legacy(i, header),
                // For static accounts in v0, writable rules are the same as legacy.
                // ALT-loaded accounts are writable/readonly per their lookup entry.
                is_writable: is_writable_legacy(i, num_static, header),
            })
            .collect();

        let address_table_lookups: Vec<AddressTableLookup> = msg
            .address_table_lookups
            .iter()
            .map(|atl| AddressTableLookup {
                account_key: atl.account_key.to_string(),
                writable_indexes: atl.writable_indexes.clone(),
                readonly_indexes: atl.readonly_indexes.clone(),
            })
            .collect();

        // For instruction account resolution in v0, indexes beyond static accounts
        // refer to ALT-loaded keys.  We record ALT-sourced accounts as a placeholder.
        let instructions = msg
            .instructions
            .iter()
            .map(|ix| {
                let program_id = msg.account_keys[ix.program_id_index as usize].to_string();
                let ix_accounts: Vec<String> = ix
                    .accounts
                    .iter()
                    .map(|&idx| {
                        let idx = idx as usize;
                        if idx < msg.account_keys.len() {
                            msg.account_keys[idx].to_string()
                        } else {
                            // ALT-loaded account — index relative to static count
                            format!("<alt_account_index_{}>", idx)
                        }
                    })
                    .collect();

                ParsedInstruction {
                    program_id: program_id.clone(),
                    program_name: program_name(&program_id).to_string(),
                    accounts: ix_accounts,
                    data_base64: STANDARD.encode(&ix.data),
                    decoded: None,
                }
            })
            .collect();

        Ok(ParsedTransaction {
            version: TransactionVersion::V0,
            signatures,
            accounts,
            instructions,
            recent_blockhash: msg.recent_blockhash.to_string(),
            address_table_lookups,
        })
    }
}

// ─── Header helpers (works for both legacy and v0 static accounts) ────────────

fn is_signer_legacy(index: usize, header: &MessageHeader) -> bool {
    index < header.num_required_signatures as usize
}

fn is_writable_legacy(index: usize, num_accounts: usize, header: &MessageHeader) -> bool {
    let num_signers = header.num_required_signatures as usize;
    let num_readonly_signed = header.num_readonly_signed_accounts as usize;
    let num_readonly_unsigned = header.num_readonly_unsigned_accounts as usize;

    if index < num_signers {
        // Among signers: first `num_signers - num_readonly_signed` are writable
        index < num_signers - num_readonly_signed
    } else {
        // Among non-signers: first ones are writable, last `num_readonly_unsigned` are not
        index < num_accounts - num_readonly_unsigned
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::{
        message::Message,
        pubkey::Pubkey,
        signature::{Keypair, Signer},
        system_instruction,
        transaction::Transaction,
    };

    fn make_transfer_tx() -> String {
        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 1_000_000);
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        STANDARD.encode(bincode::serialize(&tx).unwrap())
    }

    #[test]
    fn parse_legacy_transfer() {
        let b64 = make_transfer_tx();
        let parsed = TransactionParser::parse_base64(&b64).unwrap();

        assert_eq!(parsed.version, TransactionVersion::Legacy);
        assert_eq!(parsed.instructions.len(), 1);
        assert_eq!(parsed.instructions[0].program_name, "System Program");
    }

    #[test]
    fn roundtrip_account_count() {
        let b64 = make_transfer_tx();
        let parsed = TransactionParser::parse_base64(&b64).unwrap();
        // A simple transfer has 2 static accounts + the system program = 3
        assert_eq!(parsed.accounts.len(), 3);
    }

    #[test]
    fn reject_garbage_input() {
        let result = TransactionParser::parse_base64("not-a-valid-base64!!");
        assert!(result.is_err());
    }

    #[test]
    fn reject_valid_base64_but_not_tx() {
        // Random bytes that happen to be valid base64
        let result = TransactionParser::parse_base64("aGVsbG8gd29ybGQ=");
        assert!(result.is_err());
    }

    #[test]
    fn signer_and_writable_flags() {
        let b64 = make_transfer_tx();
        let parsed = TransactionParser::parse_base64(&b64).unwrap();

        // Index 0 = payer: signer + writable
        assert!(parsed.accounts[0].is_signer);
        assert!(parsed.accounts[0].is_writable);

        // Index 1 = recipient: NOT signer, writable (receives lamports)
        assert!(!parsed.accounts[1].is_signer);
        assert!(parsed.accounts[1].is_writable);

        // Index 2 = system program: NOT signer, NOT writable
        assert!(!parsed.accounts[2].is_signer);
        assert!(!parsed.accounts[2].is_writable);
    }

    #[test]
    fn program_name_lookup() {
        assert_eq!(program_name("11111111111111111111111111111111"), "System Program");
        assert_eq!(
            program_name("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
            "SPL Token"
        );
        assert_eq!(program_name("unknownprogramaddress"), "Unknown Program");
    }
}
