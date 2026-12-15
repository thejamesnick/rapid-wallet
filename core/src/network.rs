//! Network configuration. Reads from .env — no hardcoded keys anywhere.

use std::env;

static ENV_LOADED: std::sync::Once = std::sync::Once::new();

fn load_env() {
    ENV_LOADED.call_once(|| {
        let _ = dotenvy::dotenv(); // silent if no .env
    });
}

#[derive(Debug, Clone, PartialEq)]
pub enum Network {
    Mainnet,
    Devnet,
    Testnet,
    Custom(String),
}

impl Network {
    pub fn rpc_url(&self) -> String {
        load_env();

        // 1. Explicit SOLANA_RPC_URL in .env
        if let Ok(url) = env::var("SOLANA_RPC_URL") {
            return url;
        }

        // 2. Helius API key in .env
        if let Ok(key) = env::var("HELIUS_API_KEY") {
            let host = match self {
                Network::Mainnet => "mainnet",
                Network::Devnet => "devnet",
                Network::Testnet => "testnet",
                Network::Custom(_) => "mainnet",
            };
            return format!("https://{}.helius-rpc.com/?api-key={}", host, key);
        }

        // 3. Public fallback (rate limited)
        match self {
            Network::Mainnet => "https://api.mainnet-beta.solana.com".to_string(),
            Network::Devnet => "https://api.devnet.solana.com".to_string(),
            Network::Testnet => "https://api.testnet.solana.com".to_string(),
            Network::Custom(url) => url.clone(),
        }
    }

    pub fn mainnet() -> Self {
        Network::Mainnet
    }
    pub fn devnet() -> Self {
        Network::Devnet
    }
    pub fn testnet() -> Self {
        Network::Testnet
    }
    pub fn custom(url: &str) -> Self {
        Network::Custom(url.to_string())
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "mainnet" | "main" => Network::Mainnet,
            "devnet" | "dev" => Network::Devnet,
            "testnet" | "test" => Network::Testnet,
            other => Network::Custom(other.to_string()),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Network::Mainnet => "mainnet",
            Network::Devnet => "devnet",
            Network::Testnet => "testnet",
            Network::Custom(_) => "custom",
        }
    }
}

impl Default for Network {
    fn default() -> Self {
        Network::Devnet
    }
}

#[derive(Debug, Clone)]
pub struct WalletConfig {
    pub network: Network,
}

impl WalletConfig {
    pub fn new(network: Network) -> Self {
        Self { network }
    }
    pub fn rpc_url(&self) -> String {
        self.network.rpc_url()
    }
}

impl Default for WalletConfig {
    fn default() -> Self {
        Self::new(Network::default())
    }
}
