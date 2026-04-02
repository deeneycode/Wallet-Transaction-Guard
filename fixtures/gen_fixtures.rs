#!/usr/bin/env -S cargo +stable script
// fixtures/gen_fixtures.rs
//
// Generates the three fixture transaction files used in tests and the README demo.
// Run with:  cargo run --manifest-path fixtures/Cargo.toml
//
// This is a standalone Rust script (not part of the workspace) so it can be run
// independently without compiling the full project.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use solana_sdk::{
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use std::fs;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();

    // ── 1. Valid small transfer ────────────────────────────────────────────────
    {
        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 500_000_000); // 0.5 SOL
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());
        let path = dir.join("valid_transfer.b64");
        fs::write(&path, &b64).unwrap();
        println!("Wrote {}", path.display());
    }

    // ── 2. Suspicious large transfer ──────────────────────────────────────────
    {
        let payer = Keypair::new();
        let recipient = Pubkey::new_unique();
        let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 50_000_000_000); // 50 SOL
        let msg = Message::new(&[ix], Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());
        let path = dir.join("suspicious_transfer.b64");
        fs::write(&path, &b64).unwrap();
        println!("Wrote {}", path.display());
    }

    // ── 3. Many instructions (obfuscation pattern) ────────────────────────────
    {
        let payer = Keypair::new();
        let ixs: Vec<_> = (0..15)
            .map(|_| system_instruction::transfer(&payer.pubkey(), &Pubkey::new_unique(), 1_000))
            .collect();
        let msg = Message::new(&ixs, Some(&payer.pubkey()));
        let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
        let b64 = STANDARD.encode(bincode::serialize(&tx).unwrap());
        let path = dir.join("many_instructions.b64");
        fs::write(&path, &b64).unwrap();
        println!("Wrote {}", path.display());
    }

    println!("Done. Use these .b64 files as input to POST /analyze.");
}
