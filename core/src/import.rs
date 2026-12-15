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

pub fn import_from_mnemonic(phrase: &str) -> Result<Keypair, WalletError> {
    let mnemonic = Mnemonic::parse(phrase).map_err(|e| WalletError::Bip39(e.to_string()))?;
    let seed: [u8; 64] = mnemonic.to_seed("");
    seed_to_keypair(&seed)
}

pub fn import_from_seed(seed: &[u8]) -> Result<Keypair, WalletError> {
    if seed.len() == 64 {
        let arr: [u8; 64] = seed
            .try_into()
            .map_err(|_| WalletError::Keypair("seed must be 64 bytes".into()))?;
        seed_to_keypair(&arr)
    } else {
        Err(WalletError::Keypair("seed must be 64 bytes".into()))
    }
}

pub fn import_from_private_key(base58_key: &str) -> Result<Keypair, WalletError> {
    let bytes = bs58::decode(base58_key)
        .into_vec()
        .map_err(|e| WalletError::Import(e.to_string()))?;
    if bytes.len() == 64 {
        Keypair::try_from(&bytes[..]).map_err(|e| WalletError::Keypair(e.to_string()))
    } else if bytes.len() == 32 {
        let signing = SigningKey::from_bytes(&bytes.try_into().unwrap());
        let verifying = signing.verifying_key();
        let mut kp = [0u8; 64];
        kp[..32].copy_from_slice(&signing.to_bytes());
        kp[32..].copy_from_slice(&verifying.to_bytes());
        Keypair::try_from(&kp[..]).map_err(|e| WalletError::Keypair(e.to_string()))
    } else {
        Err(WalletError::Keypair("Invalid key length".into()))
    }
}
