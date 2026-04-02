# Wallet Transaction Guard 🛡️

> Decode, simulate, and risk-analyze Solana transactions before you sign.

**TxGuard** is a full-stack application that accepts a raw Solana transaction
(base64 wire format), runs it through a multi-stage analysis pipeline, and
returns a structured risk report — complete with decoded instructions, simulation
logs, and a 0–100 risk score.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         User's Browser                          │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │              Next.js App (apps/web)                      │   │
│  │  ┌───────────┐  ┌──────────────┐  ┌──────────────────┐  │   │
│  │  │ TxInput   │  │ RiskReport   │  │ SimulationPanel  │  │   │
│  │  │ (paste)   │  │ (warnings)   │  │ (logs / CU)      │  │   │
│  │  └─────┬─────┘  └──────────────┘  └──────────────────┘  │   │
│  └────────┼────────────────────────────────────────────────┘   │
│           │  POST /analyze {transaction, rpc_url, simulate}     │
└───────────┼─────────────────────────────────────────────────────┘
            │
┌───────────▼─────────────────────────────────────────────────────┐
│               txguard-api  (Axum, port 3001)                    │
│                                                                  │
│  POST /analyze ──► TransactionParser                            │
│                        │                                        │
│                        ▼                                        │
│                   decode_transaction                            │
│                        │                                        │
│                        ▼                                        │
│                   Simulator ──► Solana RPC                      │
│                        │                                        │
│                        ▼                                        │
│                   RiskAnalyzer ──► RiskReport                   │
│                        │                                        │
│                        ▼                                        │
│                   AnalysisResult (JSON)                         │
└─────────────────────────────────────────────────────────────────┘
            │
┌───────────▼─────────────────────────────────────────────────────┐
│          txguard-core  (pure Rust library)                      │
│                                                                  │
│  parser.rs   — base64 → ParsedTransaction (legacy + v0)        │
│  decoder.rs  — instructions → DecodedAction                    │
│  simulator.rs — JSON-RPC simulateTransaction                    │
│  analyzer.rs — heuristic risk scoring                           │
│  types.rs    — shared domain types                              │
└─────────────────────────────────────────────────────────────────┘
```

## Features

- **Transaction Parser** — handles both legacy and v0 (versioned) transactions,
  resolves account writable/signer flags, and surfaces ALT references.
- **Instruction Decoder** — System Program, SPL Token (all common instructions),
  Associated Token Account, and Compute Budget; falls back to raw discriminant hex.
- **Risk Analyzer** — 10 heuristic rules producing a scored warning list:
  - Unknown programs
  - Large SOL / token transfers  
  - Unlimited token approvals (phishing vector)
  - Authority changes (SetAuthority)
  - New token account creation
  - Failed simulation
  - Writable system programs (anomaly)
  - Many instructions (obfuscation pattern)
- **Simulation** — calls `simulateTransaction` via direct JSON-RPC, returning
  program logs and compute unit consumption.
- **Clean UI** — Next.js 14 App Router, TailwindCSS, Solana Wallet Adapter.

## Quick Start

### Prerequisites

| Tool | Version |
|------|---------|
| Rust | stable ≥ 1.75 |
| Node | ≥ 20 |
| pnpm / npm | any |

### 1. Clone and build the Rust backend

```bash
git clone https://github.com/your-handle/wallet-transaction-guard.git
cd wallet-transaction-guard

# Run tests
cargo test

# Start the API server
cargo run -p txguard-api
# → Listening on http://0.0.0.0:3001
```

### 2. Start the frontend

```bash
cd apps/web
npm install
npm run dev
# → http://localhost:3000
```

### 3. Analyze a transaction

```bash
# Generate fixture transactions
cargo script fixtures/gen_fixtures.rs

# Analyze via curl
curl -s -X POST http://localhost:3001/analyze \
  -H "Content-Type: application/json" \
  -d "{\"transaction\": \"$(cat fixtures/suspicious_transfer.b64)\", \"simulate\": false}" \
  | jq '{score: .risk_report.risk_score, severity: .risk_report.severity, warnings: [.risk_report.warnings[].code]}'
```

### 4. Or use the UI

1. Open http://localhost:3000
2. Paste a base64 transaction
3. Click **Analyze Transaction**

## Project Structure

```
wallet-transaction-guard/
├── crates/
│   ├── txguard-core/          # Core analysis library (Rust)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── types.rs       # All domain types
│   │   │   ├── parser.rs      # Transaction parser
│   │   │   ├── decoder.rs     # Instruction decoder
│   │   │   ├── analyzer.rs    # Risk scoring engine
│   │   │   ├── simulator.rs   # RPC simulation client
│   │   │   └── error.rs
│   │   └── tests/
│   │       └── integration_tests.rs
│   └── txguard-api/           # Axum HTTP server (Rust)
│       └── src/
│           ├── main.rs
│           ├── error.rs
│           └── routes/
│               ├── analyze.rs
│               ├── simulate.rs
│               └── health.rs
├── apps/
│   └── web/                   # Next.js frontend (TypeScript)
│       ├── app/
│       ├── components/
│       └── lib/
├── fixtures/                  # Test transactions
└── docs/                      # Architecture & setup docs
```

## API Reference

### `POST /analyze`

```json
{
  "transaction": "<base64>",
  "rpc_url": "https://api.mainnet-beta.solana.com",
  "simulate": true
}
```

Returns `AnalysisResult`:

```json
{
  "transaction": { "version": "legacy", "instructions": [...], ... },
  "simulation": { "success": true, "logs": [...], "units_consumed": 5000 },
  "risk_report": {
    "risk_score": 25,
    "severity": "low",
    "warnings": [],
    "summary": "Low-risk transaction..."
  }
}
```

### `POST /simulate`

Raw simulation only. Same `transaction` / `rpc_url` params, returns `SimulationResult`.

### `GET /health`

Returns `{"status": "ok", "version": "0.1.0"}`.

## Risk Score Reference

| Score | Severity | Typical cause |
|-------|----------|---------------|
| 0–30  | Low      | Known programs, small transfers |
| 31–59 | Medium   | Large transfer, new ATA |
| 60–84 | High     | Unknown program, authority change |
| 85–100 | Critical | Unlimited approval, simulation failure |

## Contributing

1. Fork the repo
2. `cargo test` must pass
3. New risk rules go in `analyzer.rs` as isolated functions
4. Update `SECURITY.md` for any threat-model changes

## License

MIT
