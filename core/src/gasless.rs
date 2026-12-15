//! Gasless co-signing. User signs a transaction where someone else pays the fee.
//!
//! The wallet's only job: co-sign the transaction.
//! The gasless service is a separate SaaS — dev integrates it into their backend.
//!
//! Flow:
//!   1. Dev's backend builds tx with fee_payer = gasless program
//!   2. Dev sends tx to user's wallet for co-signing
//!   3. User's wallet signs (this module)
//!   4. Dev's backend sends partially-signed tx to gasless service
//!   5. Gasless service adds its signature, covers fee, submits

use crate::error::WalletError;
use crate::unlock::WalletSession;
use solana_sdk::transaction::Transaction;

/// Co-sign a transaction where someone else (gasless program) pays the fee.
/// User authorizes the transaction. Gas is covered by the fee_payer.
///
/// Returns the partially-signed transaction bytes (base64).
/// The dev sends these to the gasless service to complete.
pub fn co_sign(
    session: &WalletSession,
    transaction: &mut Transaction,
) -> Result<String, WalletError> {
    let keypair = session.keypair.as_ref().ok_or(WalletError::Locked)?;
    let bh = transaction.message.recent_blockhash;

    transaction
        .try_sign(&[keypair], bh)
        .map_err(|e| WalletError::Signing(e.to_string()))?;

    let tx_bytes =
        bincode::serialize(transaction).map_err(|e| WalletError::Signing(e.to_string()))?;

    use base64::Engine;
    Ok(base64::engine::general_purpose::STANDARD.encode(&tx_bytes))
}
