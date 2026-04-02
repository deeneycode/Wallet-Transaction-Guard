// lib/types.ts
// These types mirror the Rust structs in txguard-core/src/types.rs exactly.
// Keep them in sync if you change the Rust side.

export type TransactionVersion = "legacy" | "v0";

export interface AccountMeta {
  pubkey: string;
  is_signer: boolean;
  is_writable: boolean;
}

export interface AddressTableLookup {
  account_key: string;
  writable_indexes: number[];
  readonly_indexes: number[];
}

// ─── Decoded instruction actions ─────────────────────────────────────────────

export type DecodedAction =
  | { type: "system_transfer";     from: string; to: string; lamports: number; sol: number }
  | { type: "system_create_account"; funder: string; new_account: string; lamports: number; space: number; owner: string }
  | { type: "system_assign";       account: string; owner: string }
  | { type: "token_transfer";      source: string; destination: string; authority: string; amount: number }
  | { type: "token_transfer_checked"; source: string; destination: string; mint: string; authority: string; amount: number; decimals: number }
  | { type: "token_mint_to";       mint: string; destination: string; authority: string; amount: number }
  | { type: "token_burn";          account: string; mint: string; authority: string; amount: number }
  | { type: "token_approve";       source: string; delegate: string; owner: string; amount: number }
  | { type: "token_revoke_approval"; source: string; owner: string }
  | { type: "token_close_account"; account: string; destination: string; authority: string }
  | { type: "token_set_authority"; account: string; new_authority: string | null; authority_type: string }
  | { type: "token_initialize_account"; account: string; mint: string; owner: string }
  | { type: "token_initialize_mint"; mint: string; decimals: number; mint_authority: string; freeze_authority: string | null }
  | { type: "create_associated_token_account"; payer: string; associated_token_account: string; wallet: string; mint: string; idempotent: boolean }
  | { type: "set_compute_unit_limit"; units: number }
  | { type: "set_compute_unit_price"; micro_lamports: number }
  | { type: "unknown"; discriminant_hex: string };

export interface ParsedInstruction {
  program_id: string;
  program_name: string;
  accounts: string[];
  data_base64: string;
  decoded: DecodedAction | null;
}

export interface ParsedTransaction {
  version: TransactionVersion;
  signatures: string[];
  accounts: AccountMeta[];
  instructions: ParsedInstruction[];
  recent_blockhash: string;
  address_table_lookups: AddressTableLookup[];
}

// ─── Simulation ───────────────────────────────────────────────────────────────

export interface BalanceChange {
  account: string;
  before: number;
  after: number;
  delta: number;
}

export interface SimulationResult {
  success: boolean;
  error: string | null;
  logs: string[];
  units_consumed: number | null;
  balance_changes: BalanceChange[];
}

// ─── Risk ─────────────────────────────────────────────────────────────────────

export type RiskSeverity = "low" | "medium" | "high" | "critical";

export interface RiskWarning {
  code: string;
  message: string;
  severity: RiskSeverity;
  score_contribution: number;
}

export interface RiskReport {
  risk_score: number;
  severity: RiskSeverity;
  warnings: RiskWarning[];
  summary: string;
}

// ─── Top-level ────────────────────────────────────────────────────────────────

export interface AnalysisResult {
  transaction: ParsedTransaction;
  simulation: SimulationResult | null;
  risk_report: RiskReport;
}

// ─── API request/error ────────────────────────────────────────────────────────

export interface AnalyzeRequest {
  transaction: string;
  rpc_url?: string;
  simulate?: boolean;
}

export interface ApiError {
  error: {
    code: string;
    message: string;
  };
}

// ─── UI helpers ───────────────────────────────────────────────────────────────

/** Returns a human-readable one-liner for a decoded action. */
export function actionSummary(action: DecodedAction): string {
  const short = (s: string, n = 8) => s.slice(0, n) + "…";

  switch (action.type) {
    case "system_transfer":
      return `Transfer ${action.sol.toFixed(4)} SOL → ${short(action.to)}`;
    case "system_create_account":
      return `Create account ${short(action.new_account)}`;
    case "system_assign":
      return `Assign ${short(action.account)} → ${short(action.owner)}`;
    case "token_transfer":
      return `Token transfer ${action.amount} units → ${short(action.destination)}`;
    case "token_transfer_checked": {
      const human = action.amount / Math.pow(10, action.decimals);
      return `Token transfer ${human.toFixed(4)} → ${short(action.destination)}`;
    }
    case "token_mint_to":
      return `Mint ${action.amount} tokens of ${short(action.mint)}`;
    case "token_burn":
      return `Burn ${action.amount} tokens`;
    case "token_approve":
      return `Approve ${action.amount} tokens → delegate ${short(action.delegate)}`;
    case "token_revoke_approval":
      return `Revoke approval on ${short(action.source)}`;
    case "token_close_account":
      return `Close token account ${short(action.account)}`;
    case "token_set_authority":
      return `Set ${action.authority_type} authority → ${action.new_authority ? short(action.new_authority) : "None"}`;
    case "token_initialize_account":
      return `Init token account for mint ${short(action.mint)}`;
    case "token_initialize_mint":
      return `Init mint ${short(action.mint)} (${action.decimals} decimals)`;
    case "create_associated_token_account":
      return `Create ATA for ${short(action.wallet)} / ${short(action.mint)}`;
    case "set_compute_unit_limit":
      return `Set CU limit: ${action.units.toLocaleString()}`;
    case "set_compute_unit_price":
      return `Priority fee: ${action.micro_lamports} µ◎`;
    case "unknown":
      return `Unknown (disc: 0x${action.discriminant_hex})`;
  }
}
