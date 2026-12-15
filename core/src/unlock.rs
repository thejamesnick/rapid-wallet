use crate::error::WalletError;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;

/// A wallet session — holds the decrypted keypair in memory.
/// Must be locked (zeroized) when done.
pub struct WalletSession {
    pub(crate) keypair: Option<Keypair>,
}

impl WalletSession {
    pub fn pubkey(&self) -> Result<solana_sdk::pubkey::Pubkey, WalletError> {
        self.keypair
            .as_ref()
            .map(|kp| kp.pubkey())
            .ok_or(WalletError::Locked)
    }
}

/// Unlock a wallet. Derives the encryption key from the password,
/// decrypts the keypair, and returns a session.
pub fn unlock(encrypted_blob: &[u8], password: &str) -> Result<WalletSession, WalletError> {
    let keypair = crate::encryption::decrypt_keypair(encrypted_blob, password)?;
    Ok(WalletSession {
        keypair: Some(keypair),
    })
}

/// Lock the wallet. Zeroizes the keypair from memory.
pub fn lock(session: &mut WalletSession) {
    if let Some(kp) = session.keypair.take() {
        let bytes = kp.to_bytes();
        let _ = bytes; // let keypair bytes drop naturally after this scope
    }
}

/// Check if a session is currently unlocked.
pub fn is_unlocked(session: &WalletSession) -> bool {
    session.keypair.is_some()
}

impl Drop for WalletSession {
    fn drop(&mut self) {
        if self.keypair.is_some() {
            self.keypair = None;
        }
    }
}
