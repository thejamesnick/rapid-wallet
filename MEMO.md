# MEMO — Rapid Wallet

## What We're Building

A tiny embeddable non-custodial Solana wallet SDK. Rust core. Bindings everywhere.

## Why

No production-grade Solana wallet exists for Godot. No wallet exists that you can just drop into any game engine or app. Build once, MIT. Everyone uses it.

## How It Works

### Create (2 ways)
- **Random mnemonic** — fresh BIP-39 12/24 words -> seed -> keypair
- **Direct private key** — from raw key bytes, no seed

### Import (3 ways)
- **Import mnemonic** — restore from BIP-39 words
- **Import seed** — restore from raw seed bytes (this is what Google gives us)
- **Import private key** — restore from base58 key

Google OAuth -> deterministic seed -> `import_from_seed(seed)` -> Rapid Wallet encrypts it.

A **seed** is raw bytes. A **mnemonic** is a human-readable encoding that produces a seed. Google gives a seed. Rapid Wallet stores the seed (encrypted).

### Secure
Password/PIN/biometric encrypts the seed locally (AES-256-GCM + Argon2id). No server.

### Unlock
Password -> decrypt seed -> derive keypair -> sign -> zeroize.

### Export
Mnemonic (if created from one), private key bytes, or encrypted backup blob.

## The Pitch

"Create a wallet from a mnemonic, a seed, or a private key. Secure it with a password. Embed it anywhere."

## Tech

- Rust core (`rapid-wallet-core`)
- Bindings: Godot, Unity, Web, iOS, Android
- MIT license

## Reference

- Full spec: `docs/sdk-spec.md`
- Repo: `github.com/Rappid-Studio/rapid-wallet`
