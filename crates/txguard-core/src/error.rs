use thiserror::Error;

#[derive(Debug, Error)]
pub enum TxGuardError {
    #[error("Base64 decode failed: {0}")]
    Base64Decode(#[from] base64::DecodeError),

    #[error("Transaction deserialization failed: {0}")]
    Deserialize(String),

    #[error("Instruction decode error in program {program}: {reason}")]
    InstructionDecode { program: String, reason: String },

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("HTTP request error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, TxGuardError>;
