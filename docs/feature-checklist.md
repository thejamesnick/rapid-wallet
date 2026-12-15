# Rapid Wallet — Feature Checklist

> What it does. What it doesn't. What the dev builds. What we still need.

---

## ✅ DONE (Rust Core)

### Wallet Lifecycle
- [x] Create from random mnemonic (12/24 words)
- [x] Create from private key bytes
- [x] Import from mnemonic phrase
- [x] Import from seed bytes (Google OAuth)
- [x] Import from base58 private key
- [x] Encrypt wallet (AES-256-GCM + Argon2id)
- [x] Decrypt wallet
- [x] Unlock with password
- [x] Lock + zeroize memory
- [x] Export mnemonic phrase
- [x] Export private key bytes
- [x] Export encrypted backup blob

### Signing
- [x] Sign transaction
- [x] Sign message (auth challenges)
- [x] Sign and send (one call)
- [x] Simulate transaction (dry-run)

### Transactions (Pre-built, One-Liners)
- [x] Send SOL
- [x] Send SPL token (USDC, USDT, any token)
- [x] Call any program (escape hatch for dApps)
- [x] Create on-chain account
- [x] Swap via Jupiter (best price across all DEXes)
- [x] Buy token with SOL
- [x] Sell token for SOL
- [x] Stake SOL (delegate to validator, earn yield)
- [x] Mint SPL tokens

### RPC Convenience
- [x] SOL balance (in SOL units)
- [x] All token balances with individual USD prices and values
- [x] Total portfolio value in USD
- [x] Live token price via Jupiter API
- [x] Transaction history (recent signatures)

### Multi-Wallet
- [x] Multiple wallets per user (WalletVault)
- [x] Switch active wallet
- [x] Label wallets ("Gaming", "Savings", "DeFi")
- [x] Add / remove / rename wallets
- [x] List all wallets with active indicator

### Security
- [x] Spending limits per token (daily/weekly, SOL + SPL)
- [x] Program allowlist (System, SPL Token, ATA + custom)
- [x] Rate limiter (max signatures per minute)

---

## ⬜ NOT YET

### Wallet Connect
- [ ] Wallet Connect v2 (NOT NEEDED NOW — embedded wallet, dev calls directly)

### Platform Bindings
- [ ] Godot GDExtension
- [ ] Web WASM
- [ ] iOS (Swift)
- [ ] Android (Kotlin)
- [ ] Unity
- [ ] React Native

### Advanced Security
- [ ] iOS Secure Enclave (hardware-backed encryption key)
- [ ] Android TEE/StrongBox
- [ ] Biometric unlock (FaceID, TouchID, fingerprint)
- [ ] PIN unlock (6-digit)

---

## 🎨 DEV BUILDS THIS (UI Layer)

| Feature | Why Not Core |
|---|---|
| QR code for receiving | 3 lines of JS. Encode address as QR. |
| Balance display UI | Fetch from RPC, format, show. UI concern. |
| Token list with icons | Fetch tokens, render list. UI concern. |
| Transaction history UI | Fetch signatures, format. UI concern. |
| Send form (enter address/amount) | UI. Calls `wallet.send_sol()`. |
| Swap UI (pick tokens, slippage) | UI. Calls `wallet.swap()`. |
| Staking UI (pick validator) | UI. Calls `wallet.stake_sol()`. |

---

## 📊 Progress

```
CORE WALLET:      ██████████████████ 100%  (lifecycle + crypto + transactions + security)
RPC CONVENIENCE:  ██████████████████ 100%  (balance, portfolio, prices, history)
MULTI-WALLET:     ██████████████████ 100%  (add, switch, rename, list)
WALLET CONNECT:   ░░ SKIPPED (embedded — dev calls directly, no dApp protocol needed)
PLATFORM BINDINGS:░░░░░░░░░░░░░░░░   0%  (Godot, Web, iOS, Android - not started)
BIOMETRICS:       ░░░░░░░░░░░░░░░░   0%  (FaceID, fingerprint, PIN - platform layer)
```
