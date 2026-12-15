use crate::error::WalletError;
use bip39::Mnemonic;
use ed25519_dalek::SigningKey;
use solana_sdk::signature::Keypair;

fn seed_to_keypair(seed: &[u8; 64]) -> Result<Keypair, WalletError> {
    let signing = SigningKey::from_bytes(&seed[..32].try_into().unwrap());
    let verifying = signing.verifying_key();
    let mut kp = [0u8; 64];
    kp[..32].copy_from_slice(&signing.to_bytes());
    kp[32..].copy_from_slice(&verifying.to_bytes());
    Keypair::try_from(&kp[..]).map_err(|e| WalletError::Keypair(e.to_string()))
}

pub fn create_random_mnemonic(word_count: u8) -> Result<(Keypair, String), WalletError> {
    let mnemonic = match word_count {
        12 => Mnemonic::generate(12).map_err(|e| WalletError::Bip39(e.to_string()))?,
        24 => Mnemonic::generate(24).map_err(|e| WalletError::Bip39(e.to_string()))?,
        _ => return Err(WalletError::InvalidWordCount(word_count)),
    };
    let seed: [u8; 64] = mnemonic.to_seed("");
    let keypair = seed_to_keypair(&seed)?;
    Ok((keypair, mnemonic.to_string()))
}

pub fn create_from_private_key(bytes: &[u8]) -> Result<Keypair, WalletError> {
    if bytes.len() == 64 {
        Keypair::try_from(bytes).map_err(|e| WalletError::Keypair(e.to_string()))
    } else if bytes.len() == 32 {
        let signing = SigningKey::from_bytes(bytes.try_into().unwrap());
        let verifying = signing.verifying_key();
        let mut kp = [0u8; 64];
        kp[..32].copy_from_slice(&signing.to_bytes());
        kp[32..].copy_from_slice(&verifying.to_bytes());
        Keypair::try_from(&kp[..]).map_err(|e| WalletError::Keypair(e.to_string()))
    } else {
        Err(WalletError::Keypair("Invalid key length".into()))
    }
}
