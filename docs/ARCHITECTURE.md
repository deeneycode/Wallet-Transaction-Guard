# Architecture

## Module Breakdown

### `txguard-core` — Analysis Library

The heart of the project. A pure Rust library with no HTTP concerns.
All modules are independently testable.

```
txguard-core/src/
├── lib.rs          Re-exports public API surface
├── types.rs        All shared domain types (ParsedTransaction, RiskReport, etc.)
├── error.rs        Unified TxGuardError enum + Result alias
├── parser.rs       Transaction deserialisation (legacy + v0)
├── decoder.rs      Instruction-level semantic decoding
├── simulator.rs    JSON-RPC simulateTransaction client
└── analyzer.rs     Heuristic risk scoring engine
```

#### `types.rs`

Defines the complete data model. Every struct derives `Serialize`/`Deserialize`
so it flows through the API without transformation.

Key types:

| Type | Role |
|------|------|
| `ParsedTransaction` | Output of the parser stage |
| `ParsedInstruction` | Single instruction with optional `DecodedAction` |
| `DecodedAction` | Tagged enum of all known instruction types |
| `SimulationResult` | RPC simulation output |
| `RiskReport` | Final risk assessment |
| `RiskWarning` | Individual warning with code, message, and score contribution |

#### `parser.rs`

Accepts base64 input → raw bytes → `VersionedTransaction` (covers both
legacy and v0 wire formats). Falls back to the older `Transaction` type
for maximum compatibility.

Account flag resolution follows the Solana header spec:
- Signers = first `num_required_signatures` accounts
- Writable signers = first `num_required_signatures - num_readonly_signed_accounts`
- Writable non-signers = accounts between signers and `num_readonly_unsigned_accounts` tail

#### `decoder.rs`

Stateless: takes a `&mut ParsedTransaction` and fills `decoded` on each
instruction. Each program has an isolated decoder function:

- `decode_system()` — 4-byte LE tag discriminant
- `decode_spl_token()` — 1-byte tag discriminant
- `decode_ata()` — 0 or 1-byte discriminant
- `decode_compute_budget()` — 1-byte tag

Unknown programs produce `DecodedAction::Unknown { discriminant_hex }` —
never an error.

#### `analyzer.rs`

Rule-based scoring engine. Each rule is a free function:

```
check_unknown_programs()        +25 per unknown program
check_large_sol_transfers()     +20 per transfer ≥ 10 SOL
check_large_token_transfers()   +15 per transfer ≥ 1e12 raw units
check_new_token_accounts()      +5 per new ATA/token account
check_authority_changes()       +30 per SetAuthority instruction
check_dangerous_approvals()     +40 unlimited / +10 large approval
check_mint_instructions()       +15 MintTo, +5 InitializeMint
check_simulation_failure()      +35 if simulation.success == false
check_writable_system_programs() +40 anomaly flag
check_many_instructions()       +5 if > 10 instructions
```

Score is clamped to 100. Severity derived from score:

```
0–30   → Low
31–59  → Medium
60–84  → High
85–100 → Critical
```

#### `simulator.rs`

Thin `reqwest`-based JSON-RPC client. Sends `simulateTransaction` with:
- `sigVerify: false` — works for unsigned test transactions
- `replaceRecentBlockhash: true` — prevents blockhash-expired failures
- `encoding: "base64"`

Simulation failure is treated as a non-fatal warning source rather than
a hard error, so callers always get a complete `AnalysisResult`.

---

### `txguard-api` — HTTP Server

Minimal Axum application. No business logic lives here — it delegates
everything to `txguard-core`.

```
txguard-api/src/
├── main.rs              Router setup, CORS, tracing init
├── error.rs             ApiError → HTTP status + JSON body
└── routes/
    ├── health.rs        GET /health
    ├── analyze.rs       POST /analyze
    └── simulate.rs      POST /simulate
```

Middleware stack (applied via Tower):
1. `TraceLayer` — per-request tracing spans
2. `CorsLayer` — `Any` origin in development
3. `TimeoutLayer` — 30s hard timeout on all requests

---

### `apps/web` — Next.js Frontend

App Router (Next.js 14). All pages are Client Components because they
depend on wallet state and session storage.

```
apps/web/
├── app/
│   ├── layout.tsx        Root layout — providers, navbar, footer
│   ├── page.tsx          Home — transaction input form
│   ├── analyze/
│   │   └── page.tsx      Analysis result view
│   ├── providers.tsx     WalletProvider + ConnectionProvider
│   └── globals.css       Tailwind base + wallet adapter overrides
├── components/
│   ├── Navbar.tsx        Sticky header with WalletMultiButton
│   ├── TransactionInput.tsx  Textarea + RPC selector + submit
│   ├── RiskBadge.tsx     Color-coded score badge (inline + large)
│   ├── RiskReport.tsx    Warning list with severity icons
│   ├── InstructionList.tsx  Expandable instruction cards
│   └── SimulationPanel.tsx  Logs, compute units, balance changes
└── lib/
    ├── types.ts          TypeScript mirrors of Rust types
    └── api.ts            Fetch wrapper for the backend
```

Data flow on the analyze page:

```
Home page
  └─► sessionStorage.set("txguard:pending", {transaction, rpc_url, simulate})
      └─► router.push("/analyze")
          └─► useEffect → analyzeTransaction(req)
              └─► POST /analyze → AnalysisResult
                  └─► render RiskReport + InstructionList + SimulationPanel
```

Session storage is used instead of URL params to avoid exposing
potentially sensitive transaction data in the browser history / server
logs.

---

## Request Lifecycle

```
1. User pastes base64 transaction into TransactionInput
2. Click "Analyze" → sessionStorage write → navigate to /analyze
3. /analyze page mounts → reads sessionStorage → POST /analyze
4. Axum handler receives JSON body
5. TransactionParser::parse_base64() → ParsedTransaction
6. decode_transaction() fills decoded field on each instruction
7. Simulator::simulate_base64() → Option<SimulationResult>
   (network call to Solana RPC; skipped if simulate=false)
8. RiskAnalyzer::analyze() applies 10 rules → RiskReport
9. AnalysisResult returned as JSON
10. Frontend renders:
    - RiskBadge (score + severity)
    - RiskReport (warnings list)
    - InstructionList (expandable per-instruction cards)
    - SimulationPanel (logs, CU, balance changes)
    - Accounts table
    - ALT table (v0 only)
```

---

## Dependency Graph

```
txguard-api
    └── txguard-core
            ├── solana-sdk  (1.18)
            ├── solana-client (1.18)
            ├── solana-program (1.18)
            ├── serde / serde_json
            ├── reqwest (simulator HTTP calls)
            ├── base64
            ├── bincode
            ├── thiserror
            └── tokio
```

All Solana SDK crates are pinned to the same minor version to prevent
linker conflicts from duplicate symbols.
