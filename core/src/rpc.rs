//! RPC convenience methods. Balance, token list, transaction history.

use crate::error::WalletError;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

lazy_static::lazy_static! {
    static ref SOL_MINT: Pubkey = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
    static ref USDC_MINT: Pubkey = Pubkey::from_str("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();
}

// ── Balances ─────────────────────────────────────────

pub async fn get_sol_balance(rpc_url: &str, address: &Pubkey) -> Result<f64, WalletError> {
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getBalance",
        "params": [address.to_string()]
    });

    let client = reqwest::Client::new();
    let resp: serde_json::Value = client
        .post(rpc_url)
        .json(&body)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let lamports = resp["result"]["value"].as_u64().unwrap_or(0);
    Ok(lamports as f64 / 1_000_000_000.0)
}

pub async fn get_all_balances(
    rpc_url: &str,
    address: &Pubkey,
) -> Result<(f64, f64, Vec<TokenBalance>), WalletError> {
    let sol_balance = get_sol_balance(rpc_url, address).await?;
    let sol_price = get_token_price_usd(&SOL_MINT).await.unwrap_or(0.0);
    let sol_usd = sol_balance * sol_price;

    // Get token accounts via JSON RPC
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getTokenAccountsByOwner",
        "params": [
            address.to_string(),
            { "programId": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA" },
            { "encoding": "jsonParsed" }
        ]
    });

    let client = reqwest::Client::new();
    let resp: serde_json::Value = client
        .post(rpc_url)
        .json(&body)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let mut tokens = Vec::new();
    if let Some(accounts) = resp["result"]["value"].as_array() {
        for acc in accounts {
            let info = &acc["account"]["data"]["parsed"]["info"];
            let mint = info["mint"].as_str().unwrap_or("");
            let amount_str = info["tokenAmount"]["amount"].as_str().unwrap_or("0");
            let decimals = info["tokenAmount"]["decimals"].as_u64().unwrap_or(0) as u8;
            let raw = amount_str.parse::<f64>().unwrap_or(0.0);
            let display = raw / 10f64.powi(decimals as i32);

            let mint_pk = Pubkey::from_str(mint).unwrap_or(Pubkey::new_unique());
            let price = get_token_price_usd(&mint_pk).await.unwrap_or(0.0);
            let value = display * price;

            tokens.push(TokenBalance {
                mint: mint.to_string(),
                amount: display,
                decimals,
                price_usd: price,
                value_usd: value,
            });
        }
    }

    tokens.sort_by(|a, b| {
        b.is_stablecoin().cmp(&a.is_stablecoin()).then_with(|| {
            b.value_usd
                .partial_cmp(&a.value_usd)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    Ok((sol_balance, sol_usd, tokens))
}

pub async fn get_portfolio_value(rpc_url: &str, address: &Pubkey) -> Result<f64, WalletError> {
    let (_, sol_usd, tokens) = get_all_balances(rpc_url, address).await?;
    let tokens_usd: f64 = tokens.iter().map(|t| t.value_usd).sum();
    Ok(sol_usd + tokens_usd)
}

// ── Token Price ──────────────────────────────────────

pub async fn get_token_price_usd(mint: &Pubkey) -> Result<f64, WalletError> {
    let url = format!("https://price.jup.ag/v6/price?ids={}", mint);
    let resp: serde_json::Value = reqwest::get(&url)
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;
    Ok(resp["data"][mint.to_string()]["price"]
        .as_f64()
        .unwrap_or(0.0))
}

// ── Transaction History ──────────────────────────────

pub async fn get_transaction_history(
    rpc_url: &str,
    address: &Pubkey,
    limit: usize,
) -> Result<Vec<String>, WalletError> {
    let body = serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "getSignaturesForAddress",
        "params": [address.to_string(), { "limit": limit }]
    });
    let client = reqwest::Client::new();
    let resp: serde_json::Value = client
        .post(rpc_url)
        .json(&body)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let sigs: Vec<String> = resp["result"]
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|s| s["signature"].as_str().map(|s| s.to_string()))
        .collect();
    Ok(sigs)
}

// ── Types ────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct TokenBalance {
    pub mint: String,
    pub amount: f64,
    pub decimals: u8,
    pub price_usd: f64,
    pub value_usd: f64,
}

impl TokenBalance {
    pub fn is_stablecoin(&self) -> bool {
        self.mint == USDC_MINT.to_string()
    }
    pub fn value_display(&self) -> String {
        let mut s = String::from("$");
        s.push_str(&format!("{:.2}", self.value_usd));
        s
    }
}
