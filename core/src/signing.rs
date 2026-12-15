use crate::error::WalletError;
use crate::unlock::WalletSession;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::signer::Signer;

/// Sign a Solana transaction with the wallet's keypair.
pub fn sign_transaction(
    session: &WalletSession,
    transaction: &mut solana_sdk::transaction::Transaction,
) -> Result<(), WalletError> {
    let keypair = session.keypair.as_ref().ok_or(WalletError::Locked)?;
    let recent_blockhash = transaction.message.recent_blockhash;
    transaction
        .try_sign(&[keypair], recent_blockhash)
        .map_err(|e| WalletError::Signing(e.to_string()))?;
    Ok(())
}

/// Sign an arbitrary message. Used for auth challenges.
pub fn sign_message(
    session: &WalletSession,
    message: &[u8],
) -> Result<solana_sdk::signature::Signature, WalletError> {
    let keypair = session.keypair.as_ref().ok_or(WalletError::Locked)?;
    Ok(keypair.sign_message(message))
}

/// Sign and send a transaction in one call.
pub async fn sign_and_send(
    session: &WalletSession,
    transaction: &mut solana_sdk::transaction::Transaction,
    rpc_url: &str,
) -> Result<solana_sdk::signature::Signature, WalletError> {
    let keypair = session.keypair.as_ref().ok_or(WalletError::Locked)?;
    let client = RpcClient::new(rpc_url.to_string());

    let recent_blockhash = client
        .get_latest_blockhash()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    transaction.message.recent_blockhash = recent_blockhash;
    transaction
        .try_sign(&[keypair], recent_blockhash)
        .map_err(|e| WalletError::Signing(e.to_string()))?;

    let signature = client
        .send_and_confirm_transaction(transaction)
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    Ok(signature)
}

/// Simulate a transaction (dry-run) before sending.
pub async fn simulate_transaction(
    transaction: &solana_sdk::transaction::Transaction,
    rpc_url: &str,
) -> Result<bool, WalletError> {
    let client = RpcClient::new(rpc_url.to_string());
    let result = client
        .simulate_transaction(transaction)
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    Ok(result.value.err.is_none())
}
