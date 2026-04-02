/// Core domain types for the Wallet Transaction Guard analysis engine.
///
/// These types form the contract between parser, decoder, analyzer, and the API layer.
/// All types implement `Serialize`/`Deserialize` so they can be returned as JSON from the API.
use serde::{Deserialize, Serialize};

// ─── Transaction Representation ───────────────────────────────────────────────

/// Top-level parsed transaction — the output of the parser stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTransaction {
    /// Format version: "legacy" or "v0"
    pub version: TransactionVersion,
    /// Ed25519 signatures (base58-encoded)
    pub signatures: Vec<String>,
    /// Flat account list (static keys only; ALT-loaded keys noted separately)
    pub accounts: Vec<AccountMeta>,
    /// Decoded instructions in execution order
    pub instructions: Vec<ParsedInstruction>,
    /// Recent blockhash (base58)
    pub recent_blockhash: String,
    /// Address lookup table references (v0 only)
    pub address_table_lookups: Vec<AddressTableLookup>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TransactionVersion {
    Legacy,
    V0,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountMeta {
    pub pubkey: String,
    pub is_signer: bool,
    pub is_writable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressTableLookup {
    pub account_key: String,
    pub writable_indexes: Vec<u8>,
    pub readonly_indexes: Vec<u8>,
}

// ─── Instruction Types ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedInstruction {
    /// Base58 program ID
    pub program_id: String,
    /// Human-readable program name (e.g. "System Program")
    pub program_name: String,
    /// Account pubkeys referenced by this instruction
    pub accounts: Vec<String>,
    /// Raw instruction data (base64)
    pub data_base64: String,
    /// Decoded semantic action (None if program is unknown)
    pub decoded: Option<DecodedAction>,
}

/// A human-readable semantic action extracted from an instruction.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DecodedAction {
    // ── System Program ──────────────────────────────────────────────────────
    SystemTransfer {
        from: String,
        to: String,
        lamports: u64,
        /// Human-readable amount
        sol: f64,
    },
    SystemCreateAccount {
        funder: String,
        new_account: String,
        lamports: u64,
        space: u64,
        owner: String,
    },
    SystemAssign {
        account: String,
        owner: String,
    },

    // ── SPL Token Program ────────────────────────────────────────────────────
    TokenTransfer {
        source: String,
        destination: String,
        authority: String,
        amount: u64,
    },
    TokenTransferChecked {
        source: String,
        destination: String,
        mint: String,
        authority: String,
        amount: u64,
        decimals: u8,
    },
    TokenMintTo {
        mint: String,
        destination: String,
        authority: String,
        amount: u64,
    },
    TokenBurn {
        account: String,
        mint: String,
        authority: String,
        amount: u64,
    },
    TokenApprove {
        source: String,
        delegate: String,
        owner: String,
        amount: u64,
    },
    TokenRevokeApproval {
        source: String,
        owner: String,
    },
    TokenCloseAccount {
        account: String,
        destination: String,
        authority: String,
    },
    TokenSetAuthority {
        account: String,
        new_authority: Option<String>,
        authority_type: String,
    },
    TokenInitializeAccount {
        account: String,
        mint: String,
        owner: String,
    },
    TokenInitializeMint {
        mint: String,
        decimals: u8,
        mint_authority: String,
        freeze_authority: Option<String>,
    },

    // ── Associated Token Account Program ────────────────────────────────────
    CreateAssociatedTokenAccount {
        payer: String,
        associated_token_account: String,
        wallet: String,
        mint: String,
        idempotent: bool,
    },

    // ── Compute Budget ───────────────────────────────────────────────────────
    SetComputeUnitLimit { units: u32 },
    SetComputeUnitPrice { micro_lamports: u64 },

    // ── Fallback ─────────────────────────────────────────────────────────────
    Unknown {
        /// First 8 bytes hex-encoded — useful for identifying Anchor discriminants
        discriminant_hex: String,
    },
}

impl DecodedAction {
    /// Short one-line summary suitable for UI display.
    pub fn summary(&self) -> String {
        match self {
            Self::SystemTransfer { from, to, sol, .. } => {
                format!("Transfer {:.4} SOL from {} to {}", sol, &from[..8], &to[..8])
            }
            Self::SystemCreateAccount { new_account, .. } => {
                format!("Create account {}", &new_account[..8])
            }
            Self::SystemAssign { account, owner } => {
                format!("Assign {} to {}", &account[..8], &owner[..8])
            }
            Self::TokenTransfer { source, destination, amount, .. } => {
                format!("Token transfer {} units from {}…→{}…", amount, &source[..8], &destination[..8])
            }
            Self::TokenTransferChecked { amount, decimals, source, destination, .. } => {
                let human = *amount as f64 / 10f64.powi(*decimals as i32);
                format!("Token transfer {:.4} from {}…→{}…", human, &source[..8], &destination[..8])
            }
            Self::TokenMintTo { amount, mint, .. } => {
                format!("Mint {} tokens of {}", amount, &mint[..8])
            }
            Self::TokenBurn { amount, .. } => format!("Burn {} tokens", amount),
            Self::TokenApprove { delegate, amount, .. } => {
                format!("Approve {} tokens to delegate {}", amount, &delegate[..8])
            }
            Self::TokenRevokeApproval { .. } => "Revoke token approval".to_string(),
            Self::TokenCloseAccount { account, .. } => {
                format!("Close token account {}", &account[..8])
            }
            Self::TokenSetAuthority { authority_type, new_authority, .. } => {
                let target = new_authority.as_deref().map(|k| &k[..8]).unwrap_or("None");
                format!("Set {} authority → {}", authority_type, target)
            }
            Self::TokenInitializeAccount { mint, .. } => {
                format!("Initialize token account for mint {}", &mint[..8])
            }
            Self::TokenInitializeMint { mint, decimals, .. } => {
                format!("Initialize mint {} with {} decimals", &mint[..8], decimals)
            }
            Self::CreateAssociatedTokenAccount { wallet, mint, .. } => {
                format!("Create ATA for {} / mint {}", &wallet[..8], &mint[..8])
            }
            Self::SetComputeUnitLimit { units } => format!("Set CU limit: {}", units),
            Self::SetComputeUnitPrice { micro_lamports } => {
                format!("Set priority fee: {} µ◎", micro_lamports)
            }
            Self::Unknown { discriminant_hex } => {
                format!("Unknown instruction (disc: 0x{})", discriminant_hex)
            }
        }
    }
}

// ─── Simulation Types ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub success: bool,
    pub error: Option<String>,
    pub logs: Vec<String>,
    pub units_consumed: Option<u64>,
    pub balance_changes: Vec<BalanceChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceChange {
    pub account: String,
    /// Pre-simulation balance (lamports)
    pub before: u64,
    /// Post-simulation balance (lamports)
    pub after: u64,
    /// Signed delta (can be negative)
    pub delta: i64,
}

// ─── Risk Types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskReport {
    /// 0–100; higher is riskier
    pub risk_score: u8,
    pub severity: RiskSeverity,
    pub warnings: Vec<RiskWarning>,
    /// Short prose summary suitable for a UI tooltip
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum RiskSeverity {
    Low,
    Medium,
    High,
    Critical,
}

impl RiskSeverity {
    pub fn from_score(score: u8) -> Self {
        match score {
            0..=30 => Self::Low,
            31..=59 => Self::Medium,
            60..=84 => Self::High,
            _ => Self::Critical,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskWarning {
    /// Machine-readable code, e.g. "UNKNOWN_PROGRAM"
    pub code: String,
    /// Human-readable explanation
    pub message: String,
    pub severity: RiskSeverity,
    /// Score contribution for this specific warning
    pub score_contribution: u8,
}

// ─── Top-level Analysis Result ────────────────────────────────────────────────

/// Complete analysis result returned from `POST /analyze`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub transaction: ParsedTransaction,
    pub simulation: Option<SimulationResult>,
    pub risk_report: RiskReport,
}

// ─── API Request/Response Types ───────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    /// Base64-encoded serialized transaction (wire format)
    pub transaction: String,
    /// Optional: devnet / testnet / mainnet-beta (defaults to mainnet-beta)
    pub rpc_url: Option<String>,
    /// Whether to run simulation (adds latency; defaults true)
    pub simulate: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateRequest {
    pub transaction: String,
    pub rpc_url: Option<String>,
}
