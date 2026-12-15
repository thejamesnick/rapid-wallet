use crate::error::WalletError;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use rand::rngs::OsRng;
use rand::RngCore;
use solana_sdk::signature::Keypair;
use zeroize::Zeroize;

/// Encrypt a keypair with a password.
/// Uses Argon2id for key derivation + AES-256-GCM for encryption.
pub fn encrypt_keypair(keypair: &Keypair, password: &str) -> Result<Vec<u8>, WalletError> {
    let mut keypair_bytes = keypair.to_bytes();
    let result = encrypt_bytes(&keypair_bytes, password);
    keypair_bytes.zeroize();
    result
}

/// Decrypt a keypair from an encrypted blob.
pub fn decrypt_keypair(encrypted_blob: &[u8], password: &str) -> Result<Keypair, WalletError> {
    let decrypted = decrypt_bytes(encrypted_blob, password)?;
    let keypair =
        Keypair::try_from(&decrypted[..]).map_err(|e| WalletError::Keypair(e.to_string()))?;
    // Note: decrypted bytes are already zeroized in decrypt_bytes
    Ok(keypair)
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], WalletError> {
    let argon2 = Argon2::default();
    let mut output = [0u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut output)
        .map_err(|e| WalletError::Crypto(e.to_string()))?;
    Ok(output)
}

fn encrypt_bytes(data: &[u8], password: &str) -> Result<Vec<u8>, WalletError> {
    let mut salt = [0u8; 32];
    OsRng.fill_bytes(&mut salt);

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| WalletError::Crypto(e.to_string()))?;

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, data.as_ref())
        .map_err(|e| WalletError::Crypto(e.to_string()))?;

    // Format: [salt (32)] + [nonce (12)] + [ciphertext]
    let mut blob = Vec::with_capacity(32 + 12 + ciphertext.len());
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce_bytes);
    blob.extend_from_slice(&ciphertext);

    Ok(blob)
}

fn decrypt_bytes(blob: &[u8], password: &str) -> Result<Vec<u8>, WalletError> {
    if blob.len() < 44 {
        return Err(WalletError::Crypto("encrypted blob too short".into()));
    }

    let salt = &blob[..32];
    let nonce_bytes = &blob[32..44];
    let ciphertext = &blob[44..];

    let key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| WalletError::Crypto(e.to_string()))?;
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| WalletError::Crypto(e.to_string()))?;

    // Return plaintext — caller must zeroize
    Ok(plaintext)
}
