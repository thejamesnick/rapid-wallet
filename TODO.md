# TODO — Rapid Wallet

---

## Phase 1: Core Crate Setup

- [x] Cargo.toml with all dependencies
- [x] lib.rs — module structure, public API exports
- [ ] `cargo build` passes (timed out — Solana 600+ deps)

## Phase 2: Create

- [x] `create_random_mnemonic()` — BIP-39 mnemonic (12/24 words) -> seed -> keypair
- [x] `create_from_private_key()` — raw private key bytes -> keypair
- [ ] Unit tests pass

## Phase 3: Import

- [x] `import_from_mnemonic()` — restore from BIP-39 words
- [x] `import_from_seed()` — restore from raw seed bytes (what Google gives us)
- [x] `import_from_private_key()` — restore from base58 private key
- [ ] Unit tests pass

## Phase 4: Encryption

- [x] `encrypt_keypair()` — AES-256-GCM encrypt
- [x] `decrypt_keypair()` — AES-256-GCM decrypt
- [x] Argon2id key derivation (64MB, 3 iterations)
- [x] Zeroize after use
- [ ] Unit tests pass

## Phase 5: Unlock & Lock

- [x] `unlock(password)` — decrypt -> session
- [x] `lock()` — zeroize
- [x] `is_unlocked()`
- [x] Auto-zeroize on Drop
- [ ] Multiple unlock methods (PIN, biometric)

## Phase 6: Signing

- [x] `sign_transaction()`
- [x] `sign_message()`
- [x] `sign_and_send()`
- [x] `simulate_transaction()`
- [ ] Unit tests pass

## Phase 7: Export

- [x] `export_mnemonic()`
- [x] `export_private_key()`
- [x] `export_encrypted_backup()`

## Phase 8: Security

- [x] Spending limits struct (stub)
- [x] Program allowlist (stub)
- [x] Rate limiter struct (stub)
- [ ] Real enforcement

## Phase 9: Bindings

- [ ] Godot GDExtension
- [ ] Web WASM
- [ ] Demos

## Phase 10: Ship

- [ ] README quickstart
- [ ] API docs
- [ ] crates.io
- [ ] npm publish
- [ ] Grant application

## Phase 11: Advanced

- [ ] Secure Enclave (iOS)
- [ ] TEE (Android)
- [ ] Unity, React Native bindings
- [ ] Biometric + PIN unlock

---

**7 of 11 phases coded. Needs cargo build to verify.**
