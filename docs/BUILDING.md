# Building & Running Locally

## Prerequisites

| Dependency | Version | Install |
|---|---|---|
| Rust (stable) | ≥ 1.75 | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Node.js | ≥ 20 LTS | https://nodejs.org or `nvm install 20` |
| npm / pnpm | any | Ships with Node |

No Docker or database required. The backend communicates with public
Solana RPC endpoints over HTTPS.

---

## 1. Clone the Repository

```bash
git clone https://github.com/your-handle/wallet-transaction-guard.git
cd wallet-transaction-guard
```

---

## 2. Run Backend Tests

```bash
# Unit + integration tests for txguard-core
cargo test -p txguard-core

# All workspace tests
cargo test
```

Expected output:

```
running 12 tests
test parser::tests::parse_legacy_transfer ... ok
test parser::tests::roundtrip_account_count ... ok
test parser::tests::reject_garbage_input ... ok
test parser::tests::reject_valid_base64_but_not_tx ... ok
test parser::tests::signer_and_writable_flags ... ok
test parser::tests::program_name_lookup ... ok
test decoder::tests::decode_system_transfer ... ok
test decoder::tests::summary_is_non_empty ... ok
test decoder::tests::unknown_program_falls_back_gracefully ... ok
test analyzer::tests::small_transfer_is_low_risk ... ok
...
test result: ok. 12 passed; 0 failed
```

---

## 3. Start the API Server

```bash
# Development (debug build, recompiles on change with cargo-watch)
cargo run -p txguard-api

# Or: explicit port
PORT=3001 cargo run -p txguard-api

# Release build (recommended for benchmarking)
cargo run --release -p txguard-api
```

The server binds to `0.0.0.0:3001` by default.

Health check:
```bash
curl http://localhost:3001/health
# {"status":"ok","service":"txguard-api","version":"0.1.0"}
```

### Optional: live reload

```bash
cargo install cargo-watch
cargo watch -x 'run -p txguard-api'
```

---

## 4. Start the Frontend

```bash
cd apps/web
npm install         # or: pnpm install

# Development server
npm run dev
# → http://localhost:3000

# Production build
npm run build && npm start
```

### Environment variables (optional)

Create `apps/web/.env.local`:

```env
# Override the API base URL (default: http://localhost:3001)
NEXT_PUBLIC_API_URL=http://localhost:3001

# Override the default Solana RPC used by the wallet adapter
NEXT_PUBLIC_RPC_URL=https://api.devnet.solana.com
```

---

## 5. Run a Manual End-to-End Test

With both servers running:

```bash
# 1. Create a test transaction in Rust
cat <<'EOF' > /tmp/gen_tx.rs
use base64::{engine::general_purpose::STANDARD, Engine as _};
use solana_sdk::{
    message::Message, pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction, transaction::Transaction,
};
fn main() {
    let payer = Keypair::new();
    let recipient = Pubkey::new_unique();
    let ix = system_instruction::transfer(&payer.pubkey(), &recipient, 2_000_000_000);
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], msg, solana_sdk::hash::Hash::default());
    println!("{}", STANDARD.encode(bincode::serialize(&tx).unwrap()));
}
EOF

# (Or paste any base64 transaction you have)
TX_B64="<paste base64 here>"

# 2. Analyze (no simulation for speed)
curl -s -X POST http://localhost:3001/analyze \
  -H "Content-Type: application/json" \
  -d "{\"transaction\": \"$TX_B64\", \"simulate\": false}" \
  | jq '{
      version:    .transaction.version,
      score:      .risk_report.risk_score,
      severity:   .risk_report.severity,
      warnings:   [.risk_report.warnings[].code],
      summary:    .risk_report.summary
    }'
```

---

## 6. Running With a Local Validator (Optional)

```bash
# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Start local test validator
solana-test-validator --reset

# Point the frontend at localhost
echo 'NEXT_PUBLIC_RPC_URL=http://localhost:8899' >> apps/web/.env.local
echo 'NEXT_PUBLIC_API_URL=http://localhost:3001' >> apps/web/.env.local

# Use localnet RPC in API requests
# POST /analyze with "rpc_url": "http://localhost:8899"
```

---

## Common Issues

### `error[E0463]: can't find crate for 'solana_program'`

All three Solana crates must be pinned to the **same** minor version.
Check `Cargo.toml` at the workspace root — they should all be `"1.18"`.

### Wallet adapter SSR errors

The Solana wallet adapter uses `window` and `localStorage` at import time.
All wallet-adapter components are wrapped in `"use client"` and the providers
are loaded client-side via `apps/web/app/providers.tsx`. If you see hydration
errors, ensure the `WalletMultiButton` is inside the `Providers` tree.

### CORS errors in the browser

The API server includes `CorsLayer::new().allow_origin(Any)` in development.
If you're proxying through a custom domain, pass the correct
`NEXT_PUBLIC_API_URL` environment variable.

### `reqwest` TLS errors on older Linux

```bash
cargo add openssl --features vendored -p txguard-core
```
