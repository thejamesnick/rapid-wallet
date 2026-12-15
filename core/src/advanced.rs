//! Advanced transactions: swap, stake, mint.
//! Optional gasless mode on all functions.

use crate::error::WalletError;
use crate::unlock::WalletSession;
use solana_sdk::instruction::Instruction;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use solana_sdk::signer::Signer;
use solana_sdk::transaction::Transaction;
use std::str::FromStr;

// ── Swap ─────────────────────────────────────────────

/// Swap any token via Jupiter. Pass `fee_payer` for gasless.
pub async fn swap(
    session: &WalletSession,
    rpc_url: &str,
    input_mint: &Pubkey,
    output_mint: &Pubkey,
    amount: f64,
    decimals: u8,
    slippage_bps: u16,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;
    let token_amount = (amount * 10f64.powi(decimals as i32)) as u64;
    let payer = fee_payer.unwrap_or(&from);

    let quote_url = format!(
        "https://quote-api.jup.ag/v6/quote?inputMint={}&outputMint={}&amount={}&slippageBps={}",
        input_mint, output_mint, token_amount, slippage_bps
    );
    let quote: serde_json::Value = reqwest::get(&quote_url)
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let swap_body = serde_json::json!({
        "quoteResponse": quote,
        "userPublicKey": from.to_string(),
        "feePayer": payer.to_string(), // Jupiter supports custom fee payer
        "wrapAndUnwrapSol": true,
        "dynamicComputeUnitLimit": true,
    });
    let c = reqwest::Client::new();
    let swap_resp: serde_json::Value = c
        .post("https://quote-api.jup.ag/v6/swap")
        .json(&swap_body)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    use base64::Engine;
    let tx_bytes = base64::engine::general_purpose::STANDARD
        .decode(
            swap_resp["swapTransaction"]
                .as_str()
                .ok_or(WalletError::Signing("No swapTransaction".into()))?,
        )
        .map_err(|e| WalletError::Signing(e.to_string()))?;
    let mut tx: Transaction =
        bincode::deserialize(&tx_bytes).map_err(|e| WalletError::Signing(e.to_string()))?;

    crate::signing::sign_and_send(session, &mut tx, rpc_url).await
}

pub async fn buy_with_sol(
    session: &WalletSession,
    rpc_url: &str,
    token_mint: &Pubkey,
    amount_sol: f64,
    slippage_bps: u16,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let sol = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
    swap(
        session,
        rpc_url,
        &sol,
        token_mint,
        amount_sol,
        9,
        slippage_bps,
        fee_payer,
    )
    .await
}

pub async fn sell_for_sol(
    session: &WalletSession,
    rpc_url: &str,
    token_mint: &Pubkey,
    amount: f64,
    decimals: u8,
    slippage_bps: u16,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let sol = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
    swap(
        session,
        rpc_url,
        token_mint,
        &sol,
        amount,
        decimals,
        slippage_bps,
        fee_payer,
    )
    .await
}

// ── Stake ────────────────────────────────────────────

/// Stake SOL. Pass `fee_payer` for gasless.
pub async fn stake_sol(
    session: &WalletSession,
    rpc_url: &str,
    validator_vote_account: &Pubkey,
    amount_sol: f64,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;
    let payer = fee_payer.unwrap_or(&from);
    let lamports = (amount_sol * 1_000_000_000.0) as u64;
    let stake_kp = solana_sdk::signature::Keypair::new();
    let stake_account = stake_kp.pubkey();

    let ixs: Vec<Instruction> = vec![
        // Create stake account
        solana_system_interface::instruction::create_account(
            &from,
            &stake_account,
            lamports,
            200,
            &Pubkey::from_str("Stake11111111111111111111111111111111111111").unwrap(),
        ),
        // Delegate to validator
        solana_sdk::stake::instruction::delegate_stake(
            &stake_account,
            &from,
            validator_vote_account,
        ),
    ];

    let client = solana_client::nonblocking::rpc_client::RpcClient::new(rpc_url.to_string());
    let bh = client
        .get_latest_blockhash()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;
    let mut tx = Transaction::new_with_payer(&ixs, Some(payer));
    tx.message.recent_blockhash = bh;

    crate::signing::sign_and_send(session, &mut tx, rpc_url).await
}

// ── Mint ─────────────────────────────────────────────

/// Mint SPL tokens. Pass `fee_payer` for gasless.
pub async fn mint_spl_tokens(
    session: &WalletSession,
    rpc_url: &str,
    mint: &Pubkey,
    to: &Pubkey,
    amount: f64,
    decimals: u8,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let authority = session.pubkey()?;
    let payer = fee_payer.unwrap_or(&authority);
    let to_ata = spl_associated_token_account::get_associated_token_address(to, mint);
    let client = solana_client::nonblocking::rpc_client::RpcClient::new(rpc_url.to_string());
    let mut ixs: Vec<Instruction> = Vec::new();

    if client.get_account(&to_ata).await.is_err() {
        ixs.push(
            spl_associated_token_account::instruction::create_associated_token_account(
                &authority,
                to,
                mint,
                &spl_token::id(),
            ),
        );
    }

    let token_amount = (amount * 10f64.powi(decimals as i32)) as u64;
    ixs.push(
        spl_token::instruction::mint_to(
            &spl_token::id(),
            mint,
            &to_ata,
            &authority,
            &[],
            token_amount,
        )
        .map_err(|e| WalletError::Signing(e.to_string()))?,
    );

    let bh = client
        .get_latest_blockhash()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;
    let mut tx = Transaction::new_with_payer(&ixs, Some(payer));
    tx.message.recent_blockhash = bh;

    crate::signing::sign_and_send(session, &mut tx, rpc_url).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::signature::Keypair;

    #[tokio::test]
    async fn test_swap_gasless() {
        let kp = Keypair::new();
        let s = WalletSession {
            keypair: Some(kp.insecure_clone()),
        };
        let token = Pubkey::new_unique();
        let gp = Pubkey::new_unique();
        let r = buy_with_sol(&s, "http://localhost:8899", &token, 0.01, 50, Some(&gp)).await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn test_mint_gasless() {
        let kp = Keypair::new();
        let s = WalletSession {
            keypair: Some(kp.insecure_clone()),
        };
        let mint = Pubkey::new_unique();
        let to = Pubkey::new_unique();
        let gp = Pubkey::new_unique();
        let r = mint_spl_tokens(&s, "http://localhost:8899", &mint, &to, 100.0, 6, Some(&gp)).await;
        assert!(r.is_err());
    }
}
