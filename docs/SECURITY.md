# Security Model & Limitations

## What TxGuard Is

TxGuard is a **static analysis and simulation tool**. It reads a serialized
Solana transaction, decodes its instructions, and applies heuristic rules to
produce a risk score. It does **not**:

- Connect to your wallet
- Sign or submit transactions
- Store transaction data beyond the lifetime of the HTTP request
- Have access to your private keys at any point

---

## Threat Model

### Threats We Address

| Threat | Detection Method |
|---|---|
| Interaction with unknown/unaudited programs | `UNKNOWN_PROGRAM` rule (+25) |
| Large unexpected SOL drain | `LARGE_SOL_TRANSFER` rule (+20) |
| Unlimited token approval (drainer pattern) | `UNLIMITED_TOKEN_APPROVAL` rule (+40) |
| Token authority takeover | `AUTHORITY_CHANGE` rule (+30) |
| Transactions that will fail on-chain | `SIMULATION_FAILED` rule (+35) |
| Anomalous account permission flags | `WRITABLE_SYSTEM_PROGRAM` rule (+40) |
| Obfuscation via instruction flooding | `MANY_INSTRUCTIONS` rule (+5) |
| New token account creation | `NEW_TOKEN_ACCOUNT` rule (+5 each) |

### Threats We Do NOT Address

These are out of scope for the current version:

- **Re-entrancy / CPI risks** — TxGuard does not trace cross-program
  invocations that happen at runtime. A malicious program could call back
  into a legitimate program in unexpected ways. Only static instruction
  analysis is performed.

- **Flash loan / sandwich attacks** — MEV-related risks require mempool
  analysis, which is beyond the scope of a single-transaction scanner.

- **Token metadata spoofing** — TxGuard does not resolve mint addresses
  to token names/logos. A token with a convincing display name but a
  malicious contract will not be flagged unless it triggers another rule.

- **Phishing via legitimate programs** — If an attacker constructs a
  transaction that uses *only* known programs (e.g., a large SOL transfer
  to an attacker address via System Program), TxGuard will score it low
  if the amount is below the threshold. Users must still verify recipient
  addresses.

- **Signed vs unsigned transactions** — TxGuard accepts unsigned transactions
  (simulation calls use `sigVerify: false`). A transaction presented for
  analysis may differ from the one ultimately sent if the attacker swaps
  the payload after the user reviews it.

- **Versioned transaction ALT resolution** — For v0 transactions, accounts
  loaded from Address Lookup Tables are recorded as placeholder strings
  (`<alt_account_index_N>`) in the current implementation. The decoded
  instruction actions for those accounts will show the placeholder rather
  than the real pubkey. Full ALT resolution requires an additional RPC call
  per lookup table and is planned for a future version.

---

## Data Handling

- **No persistence**: Transaction data is processed in memory and never
  written to disk or a database.
- **No logging of transaction content**: The API logs request metadata
  (method, path, duration) via `tracing`, but never logs the transaction
  payload itself.
- **Frontend session storage**: The pending analysis request is stored in
  `sessionStorage` (not `localStorage`) to limit its lifetime to the
  browser tab. It is read once and can be cleared by the user at any time.
- **RPC privacy**: When simulation is enabled, the raw transaction is sent
  to the Solana RPC endpoint specified by the caller. For sensitive
  transactions, use a private RPC endpoint.

---

## Known Limitations

### Heuristic Scoring Is Not Exhaustive

The risk rules are heuristics. A score of 0 does **not** mean the
transaction is safe — it means no known patterns were detected. Always:

1. Verify the recipient addresses independently.
2. Confirm the amounts match what you expect.
3. Check that every program ID is one you recognize.

### Known-Program List Is Static

The list of "known" programs in `parser.rs::program_name()` is hardcoded
at compile time. New legitimate programs added after the last update will
appear as "Unknown Program" and trigger `UNKNOWN_PROGRAM` warnings. This
is intentional — unknown ≠ malicious, but it warrants attention.

### Simulation Is Non-Deterministic

Simulation reflects the current state of the chain at the moment the RPC
call is made. A transaction that passes simulation may fail on-chain
milliseconds later due to:

- Account state changes (e.g., insufficient balance after concurrent tx)
- Slot-boundary effects
- Program upgrades between simulation and submission

A failed simulation, however, is a reliable indicator of a transaction
that *will* fail if submitted now.

### No Multi-Transaction Context

TxGuard analyzes individual transactions in isolation. It cannot detect
patterns that span multiple transactions, such as:

- Incremental draining (many small transfers that together are large)
- Permission escalation over multiple steps
- Front-running setups

---

## Responsible Use

TxGuard is a developer and power-user tool. Do not use it as the sole
gate before signing high-value transactions. Combine it with:

- Direct inspection of program source code (if available on-chain)
- Independent simulation on a forked network
- Peer review for large or complex transactions

If you discover a false negative (a harmful transaction that TxGuard
scored as low risk), please open an issue with the transaction details
(redacted if necessary) so the rule set can be improved.

---

## Reporting Security Issues

Do not open public GitHub issues for security vulnerabilities. Contact
the maintainers privately via email first. We aim to respond within 72 hours.
