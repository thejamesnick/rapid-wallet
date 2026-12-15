// Rapid Wallet — Tiny embeddable non-custodial Solana wallet
//
// Two ways to create:
//   1. create_random_mnemonic()  — fresh BIP-39 mnemonic -> seed -> keypair
//   2. create_from_private_key() — direct from raw private key bytes
//
// Three ways to import:
//   1. import_from_mnemonic()    — restore from BIP-39 words
//   2. import_from_seed()        — restore from raw seed bytes (what Google gives us)
//   3. import_from_private_key() — restore from base58 private key
//
// Google OAuth -> deterministic seed -> import_from_seed() -> Rapid Wallet encrypts it.
// Mnemonic is a human-readable encoding of a seed. Seed is raw bytes.
// Rapid Wallet stores the seed (encrypted). Not the mnemonic.
//
// Secure:
//   Password/PIN/biometric -> AES-256-GCM + Argon2id
//
// Unlock:
//   unlock(password) -> decrypt seed -> derive keypair -> session
//
// Sign, export, done.

pub mod advanced;
pub mod creation;
pub mod encryption;
pub mod error;
pub mod export;
pub mod gasless;
pub mod import;
pub mod multi_wallet;
pub mod network;
pub mod rpc;
pub mod security;
pub mod signing;
pub mod transactions;
pub mod unlock;

use crate::error::WalletError;
use crate::unlock::WalletSession;
use solana_sdk::signature::Keypair;

// ---- Creation ----

pub fn create_random_mnemonic(word_count: u8) -> Result<(Keypair, String), WalletError> {
    creation::create_random_mnemonic(word_count)
}

pub fn create_from_private_key(private_key_bytes: &[u8]) -> Result<Keypair, WalletError> {
    creation::create_from_private_key(private_key_bytes)
}

// ---- Import ----

/// Restore from BIP-39 mnemonic phrase (12 or 24 words).
pub fn import_from_mnemonic(phrase: &str) -> Result<Keypair, WalletError> {
    import::import_from_mnemonic(phrase)
}

/// Restore from raw seed bytes. This is what Google OAuth gives us.
/// seed -> keypair.
pub fn import_from_seed(seed: &[u8]) -> Result<Keypair, WalletError> {
    import::import_from_seed(seed)
}

/// Restore from base58-encoded private key.
pub fn import_from_private_key(base58_key: &str) -> Result<Keypair, WalletError> {
    import::import_from_private_key(base58_key)
}

// ---- Encryption ----

pub fn encrypt_keypair(keypair: &Keypair, password: &str) -> Result<Vec<u8>, WalletError> {
    encryption::encrypt_keypair(keypair, password)
}

pub fn decrypt_keypair(encrypted_blob: &[u8], password: &str) -> Result<Keypair, WalletError> {
    encryption::decrypt_keypair(encrypted_blob, password)
}

// ---- Unlock / Lock ----

pub fn unlock(encrypted_blob: &[u8], password: &str) -> Result<WalletSession, WalletError> {
    unlock::unlock(encrypted_blob, password)
}

pub fn lock(session: &mut WalletSession) {
    unlock::lock(session);
}

pub fn is_unlocked(session: &WalletSession) -> bool {
    unlock::is_unlocked(session)
}

// ---- Signing ----

pub fn sign_transaction(
    session: &WalletSession,
    transaction: &mut solana_sdk::transaction::Transaction,
) -> Result<(), WalletError> {
    signing::sign_transaction(session, transaction)
}

pub fn sign_message(
    session: &WalletSession,
    message: &[u8],
) -> Result<solana_sdk::signature::Signature, WalletError> {
    signing::sign_message(session, message)
}

pub async fn sign_and_send(
    session: &WalletSession,
    transaction: &mut solana_sdk::transaction::Transaction,
    rpc_url: &str,
) -> Result<solana_sdk::signature::Signature, WalletError> {
    signing::sign_and_send(session, transaction, rpc_url).await
}

pub async fn simulate_transaction(
    transaction: &solana_sdk::transaction::Transaction,
    rpc_url: &str,
) -> Result<bool, WalletError> {
    signing::simulate_transaction(transaction, rpc_url).await
}

// ---- Export ----

pub fn export_mnemonic(mnemonic_phrase: &str) -> String {
    export::export_mnemonic(mnemonic_phrase)
}

pub fn export_private_key(session: &WalletSession) -> Result<Vec<u8>, WalletError> {
    export::export_private_key(session)
}

pub fn export_encrypted_backup(encrypted_blob: &[u8]) -> Vec<u8> {
    export::export_encrypted_backup(encrypted_blob)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::signer::Signer;

    #[test]
    fn test_create_random_mnemonic_12_words() {
        let (keypair, mnemonic) = create_random_mnemonic(12).unwrap();
        assert_eq!(mnemonic.split_whitespace().count(), 12);
        assert!(!keypair.pubkey().to_string().is_empty());
    }

    #[test]
    fn test_mnemonic_roundtrip() {
        let (kp1, mnemonic) = create_random_mnemonic(12).unwrap();
        let kp2 = import_from_mnemonic(&mnemonic).unwrap();
        assert_eq!(kp1.pubkey(), kp2.pubkey());
    }

    #[test]
    fn test_seed_roundtrip() {
        // seed -> keypair -> same keypair from same seed
        let seed = [1u8; 64]; // BIP-39 seeds are 64 bytes
        let kp1 = import_from_seed(&seed).unwrap();
        let kp2 = import_from_seed(&seed).unwrap();
        assert_eq!(kp1.pubkey(), kp2.pubkey());
    }

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let (keypair, _mnemonic) = create_random_mnemonic(12).unwrap();
        let password = "test_password_123";
        let original_pubkey = keypair.pubkey();

        let encrypted = encrypt_keypair(&keypair, password).unwrap();
        let decrypted = decrypt_keypair(&encrypted, password).unwrap();

        assert_eq!(original_pubkey, decrypted.pubkey());
    }

    #[test]
    fn test_wrong_password_fails() {
        let (keypair, _mnemonic) = create_random_mnemonic(12).unwrap();
        let encrypted = encrypt_keypair(&keypair, "correct_password").unwrap();
        let result = decrypt_keypair(&encrypted, "wrong_password");
        assert!(result.is_err());
    }
}
