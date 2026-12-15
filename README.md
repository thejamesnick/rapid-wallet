# Rapid Wallet

Tiny embeddable non-custodial Solana wallet SDK. Rust core. Embed anywhere.

**Create:** Random BIP-39 mnemonic (12/24 words) or direct private key.

**Import:** Restore from mnemonic phrase (from Google, random, anywhere) or base58 private key.

**Secure:** Password, PIN, or biometric encrypts locally (AES-256-GCM + Argon2id). No server.

**Use:** `unlock(password)` → `sign_and_send(tx)` → done.

Google OAuth is external — Rapid Studio's package handles Google → mnemonic. Rapid Wallet just takes the mnemonic and secures it.

Rust core. MIT license. Bindings for Godot, Unity, Web, iOS, Android.

---

Full spec: [docs/sdk-spec.md](docs/sdk-spec.md)
Track progress: [TODO.md](TODO.md)
