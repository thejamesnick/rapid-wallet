# Rapid Wallet — Developer Guide

> Everything you need to embed Rapid Wallet in your app. Godot, Unity, React, Swift, whatever.

---

## 1. Install

### Rust (CLI / Backend)
```toml
[dependencies]
rapid-wallet-core = "0.1"
```

### Godot
Copy `addons/rapid-wallet/` into your project. GDScript bindings auto-expose all functions.

### Web / React
```bash
npm install @rappid-studio/wallet-web
```

### iOS (Swift)
Swift Package Manager: `https://github.com/Rappid-Studio/rapid-wallet`

### Android (Kotlin)
```gradle
implementation 'gg.rappid:wallet:0.1'
```

---

## 2. Create a Wallet

```rust
use rapid_wallet_core::*;

// Random mnemonic (fresh wallet)
let (keypair, phrase) = create_random_mnemonic(12)?;
println!("Save these words: {}", phrase); // show once

// From a private key (user already has one)
let keypair = create_from_private_key(&private_key_bytes)?;
```

---

## 3. Import a Wallet

```rust
// From mnemonic (user has 12/24 words)
let keypair = import_from_mnemonic("witch collapse practice feed shame...")?;

// From seed bytes (Google OAuth gives you this)
let keypair = import_from_seed(&seed_bytes)?;

// From base58 private key (Phantom export)
let keypair = import_from_private_key("5KQwrPbwdL6PhX...")?;
```

---

## 4. Encrypt & Store

```rust
// Encrypt with a password
let encrypted_blob = encrypt_keypair(&keypair, "user_password_123")?;

// Save to disk, IndexedDB, Keychain, wherever
std::fs::write("wallet.enc", &encrypted_blob)?;

// The keypair is now safe. Drop it from memory.
drop(keypair);
```

---

## 5. Unlock & Sign

```rust
// Read the encrypted blob
let blob = std::fs::read("wallet.enc")?;

// Unlock with password
let mut session = unlock(&blob, "user_password_123")?;

// Sign a transaction
let mut tx = build_my_transaction();
sign_transaction(&session, &mut tx)?;

// Or sign + send in one call
let sig = sign_and_send(&session, &mut tx, "https://api.mainnet-beta.solana.com").await?;

// Lock when done (zeroizes key from memory)
lock(&mut session);
```

---

## 6. Send SOL / Tokens (One-Liners)

```rust
// Send SOL
let sig = send_sol(&session, rpc, &to_address, 0.5, None).await?;

// Send USDC (6 decimals)
let sig = send_token(&session, rpc, &USDC_MINT, &to, 50.0, 6, None).await?;

// Send any SPL token
let sig = send_token(&session, rpc, &my_token_mint, &to, 1000.0, 9, None).await?;

// Gasless: user co-signs, your program covers fee
let sig = send_sol(&session, rpc, &to, 0.5, Some(&gasless_program_id)).await?;
```

---

## 7. Swap, Stake, Mint

```rust
// Swap SOL for USDC (0.5% slippage)
let sig = swap(&session, rpc, &SOL_MINT, &USDC_MINT, 0.5, 9, 50, None).await?;

// Buy token with SOL
let sig = buy_with_sol(&session, rpc, &BONK_MINT, 0.1, 100, None).await?;

// Sell token for SOL
let sig = sell_for_sol(&session, rpc, &BONK_MINT, 1000000.0, 5, 50, None).await?;

// Stake SOL with a validator
let sig = stake_sol(&session, rpc, &validator_vote_account, 10.0, None).await?;

// Mint SPL tokens (you're the mint authority)
let sig = mint_spl_tokens(&session, rpc, &mint, &to, 1000.0, 6, None).await?;
```

---

## 8. Check Balances

```rust
// SOL balance
let sol = get_sol_balance(rpc, &address).await?;
// → 2.5 SOL

// Full portfolio: SOL + all tokens with USD values
let (sol_bal, sol_usd, tokens) = get_all_balances(rpc, &address).await?;
for t in &tokens {
    println!("{}: {} (${:.2})", t.mint, t.amount, t.value_usd);
}
// → SOL: 2.5 ($45.00)
// → USDC: 150.0 ($150.00)
// → BONK: 1000000 ($12.34)

// Total wallet value
let total = get_portfolio_value(rpc, &address).await?;
// → $207.34

// Live token price
let price = get_token_price_usd(&BONK_MINT).await?;
// → $0.00001234

// Transaction history
let sigs = get_transaction_history(rpc, &address, 20).await?;
```

---

## 9. Call Any Program

```rust
// Your game's program, a DEX, any Solana program
let ix = Instruction {
    program_id: rogue_lads_program_id,
    accounts: vec![
        AccountMeta::new(payer, true),
        AccountMeta::new(mint, false),
    ],
    data: vec![1, 0, 0, 0], // instruction discriminator
};

let sig = call_program(&session, rpc, &[ix], None).await?;
```

---

## 10. Gasless Transactions

```rust
// Dev builds tx with gasless fee payer
let mut tx = Transaction::new_with_payer(&ixs, Some(&GASLESS_PROGRAM_ID));
tx.message.recent_blockhash = blockhash;

// User co-signs (authorizes, doesn't pay gas)
let signed_tx_base64 = co_sign(&session, &mut tx)?;

// Dev sends to gasless service → service covers fee → submits to Solana
```

---

## 11. Multi-Wallet

```rust
let mut vault = WalletVault::new();

// Add wallets
vault.add_wallet("main", "Gaming", &addr1, &encrypted_blob1);
vault.add_wallet("savings", "Savings", &addr2, &encrypted_blob2);

// Switch active
vault.set_active("main")?;

// Get active wallet's blob for unlocking
let blob = vault.active_blob()?;
let session = unlock(blob, "password")?;

// List all
for w in vault.list_wallets() {
    println!("{} {} {} active={}", w.id, w.label, w.address, w.is_active);
}

// Rename
vault.rename("main", "Rogue Lads Wallet")?;

// Remove
vault.remove_wallet("old-wallet")?;
```

---

## 12. Security

```rust
// Spending limits
let limits = SpendingLimits::default(); // 1 SOL/day, 5 SOL/week, 100 USDC/day
limits.check(&SOL_MINT, 0.5)?;   // ✅ allowed
limits.check(&SOL_MINT, 2.0)?;   // ❌ "Daily SOL limit exceeded"

// Record after successful tx
limits.record_spend(&SOL_MINT, 0.5);

// Program allowlist — block unknown programs
is_program_allowed(&unknown_program)?; // ❌ "Program not in allowlist"
allow_program(my_game_program_id);     // whitelist your program

// Rate limiter
let rl = RateLimiter::new(10);
rl.check()?; // ✅ 10 sigs/min max
```

---

## 13. Simulate Before Sending

```rust
// Dry-run — no fees, no state change
if simulate_transaction(&tx, rpc).await? {
    // ✅ Would succeed
    let sig = sign_and_send(&session, &mut tx, rpc).await?;
} else {
    // ❌ Would fail — fix the tx first
}
```

---

## 14. Export

```rust
// Mnemonic phrase
let words = export_mnemonic(&phrase);
// → "witch collapse practice feed shame open erupt cactus..."

// Private key (requires unlocked session)
let pk_bytes = export_private_key(&session)?;

// Encrypted backup (for moving to another device)
let backup = export_encrypted_backup(&encrypted_blob);
std::fs::write("wallet-backup.enc", &backup)?;
```

---

## 15. Quick Reference

| I want to... | Call this |
|---|---|
| Create fresh wallet | `create_random_mnemonic(12)` |
| Create from private key | `create_from_private_key(&bytes)` |
| Restore from words | `import_from_mnemonic("witch collapse...")` |
| Restore from Google seed | `import_from_seed(&seed)` |
| Restore from Phantom key | `import_from_private_key("5KQwr...")` |
| Encrypt wallet | `encrypt_keypair(&kp, "password")` |
| Unlock wallet | `unlock(&blob, "password")` |
| Lock wallet | `lock(&mut session)` |
| Sign transaction | `sign_transaction(&s, &mut tx)` |
| Sign + send | `sign_and_send(&s, &mut tx, rpc)` |
| Send SOL | `send_sol(&s, rpc, &to, 0.5, None)` |
| Send USDC | `send_token(&s, rpc, &USDC, &to, 50.0, 6, None)` |
| Swap tokens | `swap(&s, rpc, &SOL, &USDC, 0.5, 9, 50, None)` |
| Stake SOL | `stake_sol(&s, rpc, &validator, 10.0, None)` |
| Mint tokens | `mint_spl_tokens(&s, rpc, &mint, &to, 1000.0, 6, None)` |
| Call any program | `call_program(&s, rpc, &ixs, None)` |
| Get SOL balance | `get_sol_balance(rpc, &address)` |
| Get full portfolio | `get_all_balances(rpc, &address)` |
| Get total value | `get_portfolio_value(rpc, &address)` |
| Token price | `get_token_price_usd(&mint)` |
| Transaction history | `get_transaction_history(rpc, &addr, 20)` |
| Simulate tx | `simulate_transaction(&tx, rpc)` |
| Co-sign (gasless) | `co_sign(&s, &mut tx)` |
| Manage wallets | `WalletVault::add / set_active / list` |
| Export words | `export_mnemonic(&phrase)` |
| Export private key | `export_private_key(&s)` |
| Export backup | `export_encrypted_backup(&blob)` |
