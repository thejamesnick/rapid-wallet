//! Multi-wallet support. One user can have many wallets.
//! Just like a standard wallet app — switch between wallets, label them, import/export.

use crate::error::WalletError;
use solana_sdk::pubkey::Pubkey;
use std::collections::HashMap;

/// Manages multiple wallets for a single user.
pub struct WalletVault {
    wallets: HashMap<String, WalletEntry>, // id -> entry
    active_id: Option<String>,
}

struct WalletEntry {
    #[allow(dead_code)]
    id: String,
    label: String,
    address: Pubkey,
    encrypted_blob: Vec<u8>,
    #[allow(dead_code)]
    created_at: u64,
}

impl WalletVault {
    pub fn new() -> Self {
        Self {
            wallets: HashMap::new(),
            active_id: None,
        }
    }

    /// Add a wallet to the vault.
    pub fn add_wallet(&mut self, id: &str, label: &str, address: &Pubkey, encrypted_blob: &[u8]) {
        self.wallets.insert(
            id.to_string(),
            WalletEntry {
                id: id.to_string(),
                label: label.to_string(),
                address: *address,
                encrypted_blob: encrypted_blob.to_vec(),
                created_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            },
        );
    }

    /// Remove a wallet from the vault.
    pub fn remove_wallet(&mut self, id: &str) -> Result<(), WalletError> {
        if self.active_id.as_deref() == Some(id) {
            self.active_id = None;
        }
        self.wallets
            .remove(id)
            .map(|_| ())
            .ok_or(WalletError::Import("Wallet not found".into()))
    }

    /// Switch the active wallet.
    pub fn set_active(&mut self, id: &str) -> Result<(), WalletError> {
        if self.wallets.contains_key(id) {
            self.active_id = Some(id.to_string());
            Ok(())
        } else {
            Err(WalletError::Import("Wallet not found".into()))
        }
    }

    /// Get the active wallet's encrypted blob for unlocking.
    pub fn active_blob(&self) -> Result<&[u8], WalletError> {
        let id = self.active_id.as_ref().ok_or(WalletError::Locked)?;
        self.wallets
            .get(id)
            .map(|w| w.encrypted_blob.as_slice())
            .ok_or(WalletError::Locked)
    }

    /// Get the active wallet's address.
    pub fn active_address(&self) -> Result<Pubkey, WalletError> {
        let id = self.active_id.as_ref().ok_or(WalletError::Locked)?;
        self.wallets
            .get(id)
            .map(|w| w.address)
            .ok_or(WalletError::Locked)
    }

    /// List all wallets (id, label, address).
    pub fn list_wallets(&self) -> Vec<WalletInfo> {
        self.wallets
            .iter()
            .map(|(id, w)| WalletInfo {
                id: id.clone(),
                label: w.label.clone(),
                address: w.address,
                is_active: self.active_id.as_deref() == Some(id),
            })
            .collect()
    }

    /// How many wallets in the vault.
    pub fn count(&self) -> usize {
        self.wallets.len()
    }

    /// Rename a wallet.
    pub fn rename(&mut self, id: &str, new_label: &str) -> Result<(), WalletError> {
        self.wallets
            .get_mut(id)
            .map(|w| w.label = new_label.to_string())
            .ok_or(WalletError::Import("Wallet not found".into()))
    }
}

impl Default for WalletVault {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct WalletInfo {
    pub id: String,
    pub label: String,
    pub address: Pubkey,
    pub is_active: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_switch_wallet() {
        let mut vault = WalletVault::new();
        let addr1 = Pubkey::new_unique();
        let addr2 = Pubkey::new_unique();

        vault.add_wallet("wallet-1", "Gaming", &addr1, &[1, 2, 3]);
        vault.add_wallet("wallet-2", "Savings", &addr2, &[4, 5, 6]);

        assert_eq!(vault.count(), 2);

        vault.set_active("wallet-1").unwrap();
        assert_eq!(vault.active_address().unwrap(), addr1);

        vault.set_active("wallet-2").unwrap();
        assert_eq!(vault.active_address().unwrap(), addr2);
    }

    #[test]
    fn test_list_wallets() {
        let mut vault = WalletVault::new();
        vault.add_wallet("w1", "Main", &Pubkey::new_unique(), &[]);
        vault.set_active("w1").unwrap();

        let list = vault.list_wallets();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].label, "Main");
        assert!(list[0].is_active);
    }

    #[test]
    fn test_remove_and_rename() {
        let mut vault = WalletVault::new();
        vault.add_wallet("w1", "Old Name", &Pubkey::new_unique(), &[]);

        vault.rename("w1", "New Name").unwrap();
        assert_eq!(vault.list_wallets()[0].label, "New Name");

        vault.remove_wallet("w1").unwrap();
        assert_eq!(vault.count(), 0);
    }
}
