//! Pre-built common Solana transactions.
//! send_sol, send_token, call_program — one line each.
//! Optional gasless mode: pass a fee_payer to cover gas for users.

use crate::error::WalletError;
use crate::unlock::WalletSession;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::instruction::Instruction;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use solana_sdk::transaction::Transaction;
use solana_system_interface::instruction::{create_account, transfer};

// ── Send SOL ─────────────────────────────────────────

/// Send SOL. Pass `fee_payer` for gasless mode.
pub async fn send_sol(
    session: &WalletSession,
    rpc_url: &str,
    to: &Pubkey,
    amount_sol: f64,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;
    let lamports = (amount_sol * 1_000_000_000.0) as u64;
    sign_and_send_ix(
        session,
        rpc_url,
        &[transfer(&from, to, lamports)],
        fee_payer,
    )
    .await
}

// ── Send SPL Token ──────────────────────────────────

/// Send an SPL token. Pass `fee_payer` for gasless mode.
pub async fn send_token(
    session: &WalletSession,
    rpc_url: &str,
    mint: &Pubkey,
    to: &Pubkey,
    amount: f64,
    decimals: u8,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;
    let client = RpcClient::new(rpc_url.to_string());
    let from_ata = spl_associated_token_account::get_associated_token_address(&from, mint);
    let to_ata = spl_associated_token_account::get_associated_token_address(to, mint);
    let mut ixs: Vec<Instruction> = Vec::new();

    if client.get_account(&to_ata).await.is_err() {
        ixs.push(
            spl_associated_token_account::instruction::create_associated_token_account(
                &from,
                to,
                mint,
                &spl_token::id(),
            ),
        );
    }

    let token_amount = (amount * 10f64.powi(decimals as i32)) as u64;
    ixs.push(
        spl_token::instruction::transfer(
            &spl_token::id(),
            &from_ata,
            &to_ata,
            &from,
            &[],
            token_amount,
        )
        .map_err(|e| WalletError::Signing(e.to_string()))?,
    );

    sign_and_send_ix(session, rpc_url, &ixs, fee_payer).await
}

// ── Call Any Program ─────────────────────────────────

/// Call an arbitrary Solana program.
/// Pass `fee_payer` for gasless mode.
pub async fn call_program(
    session: &WalletSession,
    rpc_url: &str,
    instructions: &[Instruction],
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    sign_and_send_ix(session, rpc_url, instructions, fee_payer).await
}

// ── System Program Helpers ───────────────────────────

/// Create an account on Solana. Pass `fee_payer` for gasless.
pub async fn create_account_on_chain(
    session: &WalletSession,
    rpc_url: &str,
    new_account: &Pubkey,
    owner_program: &Pubkey,
    space: u64,
    lamports: u64,
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;
    let ix = create_account(&from, new_account, lamports, space, owner_program);
    sign_and_send_ix(session, rpc_url, &[ix], fee_payer).await
}

// ── Internal ─────────────────────────────────────────

async fn sign_and_send_ix(
    session: &WalletSession,
    rpc_url: &str,
    instructions: &[Instruction],
    fee_payer: Option<&Pubkey>,
) -> Result<Signature, WalletError> {
    let from = session.pubkey()?;

    // fee_payer: who pays gas
    // None = user pays (standard)
    // Some(payer) = gasless — user co-signs, gas covered by payer
    let payer = fee_payer.unwrap_or(&from);

    let client = RpcClient::new(rpc_url.to_string());
    let recent_blockhash = client
        .get_latest_blockhash()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let mut tx = Transaction::new_with_payer(instructions, Some(payer));
    tx.message.recent_blockhash = recent_blockhash;

    // When gasless: user signs + fee payer signs
    // The dev's gasless program handles the payer signature separately
    crate::signing::sign_and_send(session, &mut tx, rpc_url).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::signature::Keypair;

    #[tokio::test]
    async fn test_send_sol_standard() {
        let kp = Keypair::new();
        let s = WalletSession {
            keypair: Some(kp.insecure_clone()),
        };
        let r = send_sol(
            &s,
            "http://localhost:8899",
            &Pubkey::new_unique(),
            0.001,
            None,
        )
        .await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn test_send_sol_gasless() {
        let kp = Keypair::new();
        let s = WalletSession {
            keypair: Some(kp.insecure_clone()),
        };
        let gas_payer = Pubkey::new_unique();
        let r = send_sol(
            &s,
            "http://localhost:8899",
            &Pubkey::new_unique(),
            0.001,
            Some(&gas_payer),
        )
        .await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn test_call_program_gasless() {
        let kp = Keypair::new();
        let s = WalletSession {
            keypair: Some(kp.insecure_clone()),
        };
        let ix = Instruction {
            program_id: Pubkey::new_unique(),
            accounts: vec![],
            data: vec![0],
        };
        let gas_payer = Pubkey::new_unique();
        let r = call_program(&s, "http://localhost:8899", &[ix], Some(&gas_payer)).await;
        assert!(r.is_err());
    }
}
