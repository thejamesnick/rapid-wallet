use thiserror::Error;

#[derive(Error, Debug)]
pub enum WalletError {
    #[error("BIP-39 error: {0}")]
    Bip39(String),

    #[error("Keypair error: {0}")]
    Keypair(String),

    #[error("Crypto error: {0}")]
    Crypto(String),

    #[error("Import error: {0}")]
    Import(String),

    #[error("Signing error: {0}")]
    Signing(String),

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Wallet is locked")]
    Locked,

    #[error("Invalid word count: {0}. Must be 12 or 24.")]
    InvalidWordCount(u8),

    #[error("Spending limit exceeded")]
    SpendingLimitExceeded,

    #[error("Program not in allowlist")]
    ProgramNotAllowed,

    #[error("Rate limit exceeded")]
    RateLimited,
}
