use crate::error::WalletError;
use crate::unlock::WalletSession;

/// Export the BIP-39 mnemonic phrase.
/// Only works for wallets that have a mnemonic (not direct private key imports).
pub fn export_mnemonic(mnemonic_phrase: &str) -> String {
    mnemonic_phrase.to_string()
}

/// Export the raw private key bytes (32-byte secret key).
/// Requires an unlocked session.
pub fn export_private_key(session: &WalletSession) -> Result<Vec<u8>, WalletError> {
    let keypair = session.keypair.as_ref().ok_or(WalletError::Locked)?;
    Ok(keypair.to_bytes().to_vec())
}

/// Export the encrypted wallet blob for backup.
/// Can be imported on another device with the same password.
pub fn export_encrypted_backup(encrypted_blob: &[u8]) -> Vec<u8> {
    encrypted_blob.to_vec()
}
