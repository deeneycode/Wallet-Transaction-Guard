# API Reference

Base URL: `http://localhost:3001` (development)

All endpoints accept and return `application/json`.
Errors follow a consistent `{"error": {"code": "...", "message": "..."}}` shape.

---

## `GET /health`

Service liveness check. Used by load balancers and the frontend.

**Response 200**

```json
{
  "status": "ok",
  "service": "txguard-api",
  "version": "0.1.0"
}
```

---

## `POST /analyze`

Full analysis pipeline: parse → decode → simulate → risk score.

**Request body**

```json
{
  "transaction": "<base64-encoded wire-format transaction>",
  "rpc_url":     "https://api.mainnet-beta.solana.com",
  "simulate":    true
}
```

| Field | Type | Required | Default | Notes |
|---|---|---|---|---|
| `transaction` | `string` | ✅ | — | Base64 standard-alphabet, wire format |
| `rpc_url` | `string` | ❌ | mainnet-beta | Any Solana JSON-RPC endpoint |
| `simulate` | `bool` | ❌ | `true` | Set `false` to skip simulation (faster) |

**Response 200 — `AnalysisResult`**

```jsonc
{
  "transaction": {
    "version": "legacy",          // "legacy" | "v0"
    "signatures": ["5Kv3..."],
    "accounts": [
      { "pubkey": "Gw...", "is_signer": true,  "is_writable": true  },
      { "pubkey": "Bx...", "is_signer": false, "is_writable": true  },
      { "pubkey": "11...", "is_signer": false, "is_writable": false }
    ],
    "instructions": [
      {
        "program_id":   "11111111111111111111111111111111",
        "program_name": "System Program",
        "accounts":     ["Gw...", "Bx..."],
        "data_base64":  "AgAAAADAlpg...",
        "decoded": {
          "type":     "system_transfer",
          "from":     "Gw...",
          "to":       "Bx...",
          "lamports": 2000000000,
          "sol":      2.0
        }
      }
    ],
    "recent_blockhash":       "9WM5...",
    "address_table_lookups":  []       // Non-empty for v0 transactions
  },

  "simulation": {
    "success":        true,
    "error":          null,
    "logs":           ["Program 11111... invoke [1]", "..."],
    "units_consumed": 150,
    "balance_changes": []
  },

  "risk_report": {
    "risk_score": 0,
    "severity":   "low",
    "warnings":   [],
    "summary":    "Low-risk transaction with 1 instruction(s)."
  }
}
```

**Error responses**

| Status | Code | Cause |
|---|---|---|
| 400 | `BAD_REQUEST` | Missing or empty `transaction` field |
| 422 | `ANALYSIS_ERROR` | Base64 decode failed / not a valid transaction |
| 500 | `INTERNAL_ERROR` | Unexpected server error |

**Example**

```bash
curl -s -X POST http://localhost:3001/analyze \
  -H "Content-Type: application/json" \
  -d '{
    "transaction": "<base64>",
    "rpc_url": "https://api.devnet.solana.com",
    "simulate": false
  }' | jq .risk_report
```

---

## `POST /simulate`

Runs `simulateTransaction` on the specified RPC and returns the raw result.
Useful when you already have the decoded transaction and only want logs.

**Request body**

```json
{
  "transaction": "<base64>",
  "rpc_url":     "https://api.devnet.solana.com"
}
```

**Response 200 — `SimulationResult`**

```json
{
  "success":        false,
  "error":          "{\"InstructionError\":[0,{\"Custom\":6000}]}",
  "logs":           [
    "Program TokenkegQ... invoke [1]",
    "Program log: Error: insufficient funds",
    "Program TokenkegQ... failed: custom program error: 0x1770"
  ],
  "units_consumed": 3200,
  "balance_changes": []
}
```

---

## `DecodedAction` Union Type

Every decoded instruction has a `type` discriminant:

| `type` | Description | Key fields |
|---|---|---|
| `system_transfer` | SOL transfer | `from`, `to`, `lamports`, `sol` |
| `system_create_account` | Create + fund account | `funder`, `new_account`, `lamports`, `space`, `owner` |
| `system_assign` | Change account owner | `account`, `owner` |
| `token_transfer` | SPL transfer (unchecked) | `source`, `destination`, `authority`, `amount` |
| `token_transfer_checked` | SPL transfer with mint check | + `mint`, `decimals` |
| `token_mint_to` | Mint new tokens | `mint`, `destination`, `authority`, `amount` |
| `token_burn` | Burn tokens | `account`, `mint`, `authority`, `amount` |
| `token_approve` | Delegate approval | `source`, `delegate`, `owner`, `amount` |
| `token_revoke_approval` | Revoke delegation | `source`, `owner` |
| `token_close_account` | Close token account | `account`, `destination`, `authority` |
| `token_set_authority` | Change token/mint authority | `account`, `authority_type`, `new_authority` |
| `token_initialize_account` | Init token account | `account`, `mint`, `owner` |
| `token_initialize_mint` | Create new mint | `mint`, `decimals`, `mint_authority`, `freeze_authority` |
| `create_associated_token_account` | Create ATA | `payer`, `wallet`, `mint`, `idempotent` |
| `set_compute_unit_limit` | Set CU budget | `units` |
| `set_compute_unit_price` | Set priority fee | `micro_lamports` |
| `unknown` | Unrecognised program/instruction | `discriminant_hex` |

---

## Warning Codes

| Code | Trigger | Score |
|---|---|---|
| `UNKNOWN_PROGRAM` | Program not in known-good list | +25 each |
| `LARGE_SOL_TRANSFER` | Transfer ≥ 10 SOL | +20 |
| `LARGE_TOKEN_TRANSFER` | Raw token amount ≥ 1e12 units | +15 |
| `NEW_TOKEN_ACCOUNT` | ATA or token account created | +5 each |
| `AUTHORITY_CHANGE` | `SetAuthority` instruction | +30 |
| `UNLIMITED_TOKEN_APPROVAL` | Approval amount ≥ u64::MAX/2 | +40 |
| `TOKEN_APPROVAL` | Any token approval | +10 |
| `MINT_TOKENS` | `MintTo` instruction | +15 |
| `NEW_MINT` | `InitializeMint` instruction | +5 |
| `SIMULATION_FAILED` | Simulation returned an error | +35 |
| `WRITABLE_SYSTEM_PROGRAM` | System program marked writable | +40 |
| `MANY_INSTRUCTIONS` | More than 10 instructions | +5 |
