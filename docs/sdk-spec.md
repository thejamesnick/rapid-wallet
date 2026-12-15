# Rapid Wallet — Full SDK Specification

> **Version:** 1.0 | **Status:** Planning | **License:** MIT
> **Last Updated:** August 2026

---

## 1. What This Is

Rapid Wallet is a **standalone embedded wallet SDK.** It is not a Godot plugin. It is not tied to any specific game. It is a portable, embeddable, non-custodial Solana wallet that any developer can drop into any application — game engine, web app, mobile app, CLI tool, whatever.

> **The pitch:**
> Three ways to create a wallet. One way to secure it. Embed anywhere.
>
> **Create:** Sign in with Google → deterministic seed (same Google = same wallet, always). OR generate fresh 12/24 words. OR import a private key.
>
> **Secure:** Set a password, PIN, or biometric. That encrypts the seed locally. That's what unlocks the wallet for signing.
>
> **Use:** `wallet.unlock(password)` → `wallet.sign_and_send(tx)` → done.

**What already works:**
- Social login (Google, Apple, email) → generate BIP-39 seed phrase → derive Solana keypair ✅ (Rapid Studio's existing package)

**What Rapid Wallet adds:**
- How that seed phrase is **encrypted and stored locally** (AES-256-GCM, protected by password/PIN/biometric)
- How the wallet is **unlocked** (password, PIN, or biometric — NOT Google)
- How transactions are **built, signed, and sent** (entirely on-device)
- How the wallet is **created** (Google deterministic, random seed, import PK), **imported, exported**
- How developers **embed** it via platform bindings
- How it's **portable** across Godot, Unity, Web, iOS, Android, React Native, CLI

---

## 2. Product Philosophy

### 2.1 A Wallet Does Two Things

| # | Thing | Description |
|---|---|---|
| 1 | **Keep a seed phrase safe** | Generate BIP-39 seed. Encrypt it. Store it. Recover it. Never expose it. Never lose it. |
| 2 | **Sign and send stuff** | Derive keypair from seed. Sign transactions. Send to network. Wipe from memory. |

That's it. Everything else — UI, asset display, swap interfaces, NFT galleries — that's what developers build on top. Rapid Wallet is the secure core. Not the UI.

### 2.2 Design Principles

| Principle | Meaning |
|---|---|
| **Secure first** | If the key isn't safe, nothing else matters. Security is the product. |
| **Invisible** | User signs in with Google → wallet exists. They set a password to secure it. Never type 12 words unless exporting. Same Google = same wallet, every time, any device. |
| **Portable** | Works in Godot, Unity, React, Swift, Kotlin, CLI. One core, many surfaces. |
| **Minimal API surface** | `create_wallet()`, `unlock()`, `sign_transaction()`, `sign_message()`, `export_seed()`. That's the core. |
| **No UI opinions** | We provide the signing. You provide the UI. |
| **No custody lock-in** | Export your BIP-39 seed anytime. Import into Phantom, Solflare, any wallet. It's yours. |
| **No server** | All crypto happens on-device. No MPC. No backend. No dependency on Rapid Studio infrastructure. |

---

## 3. Architecture

### 3.1 The Layers

```
                    DEVELOPER UI
  (Built by whoever embeds Rapid Wallet)
  Balance displays, transaction confirmations,
  send/receive flows, NFT galleries, settings...

                         |
                         v

                 RAPID WALLET SDK

  +--------------+  +--------------+  +---------------+
  |   Creation   |  |   Unlock     |  |   Signing     |
  |   Module     |  |   Module     |  |   Module      |
  |              |  |              |  |               |
  | Google->Key  |  | Password     |  | Build tx      |
  | Random seed  |  | PIN          |  | Sign tx       |
  | Import PK    |  | Biometric    |  | Send tx       |
  +--------------+  +--------------+  +---------------+

  +--------------+  +--------------+
  |  Key Manager |  |   Export     |
  |              |  |              |
  | Encrypt seed |  | Seed phrase  |
  | Decrypt seed |  | Private key  |
  | Zeroize key  |  | Backup blob  |
  +--------------+  +--------------+

  +--------------------------------------------------+
  |              SECURITY LAYER                       |
  |  Spending limits . Program allowlist . Rate limit |
  |  Simulation . Auto-lock . Memory protection      |
  +--------------------------------------------------+

                         |
                         v

              PLATFORM BINDINGS

  Rust Core --> Godot (GDExtension)
            --> Unity (Native Plugin)
            --> Web (WASM + JS bindings)
            --> iOS (Swift FFI)
            --> Android (Kotlin/JNI)
            --> React Native (Native Module)
            --> CLI / Server (Rust binary)
```

### 3.2 Why Rust?

| Reason | Detail |
|---|---|
| **Memory safety** | No buffer overflows. No use-after-free. No null pointers. Critical when holding private keys in memory. |
| **Compiles everywhere** | One codebase → native (all OS), WASM (browsers), FFI (any language). Write crypto once. |
| **Solana native** | `solana-sdk` is Rust. Direct usage. No translation layers. No JS Solana lib wrapped in a game engine. |
| **`zeroize` crate** | Guaranteed memory wipe after signing. Key in RAM for milliseconds, then gone. GC languages can't guarantee this. |
| **C FFI** | Rust exposes C-compatible interface. Every language can call C. That's how bindings work. |
| **One auditable codebase** | Security auditors review the Rust core ONCE. Every binding gets the same audited crypto. |

---

## 4. Key Management — Locally Encrypted, No Server

### 4.1 How a Wallet is Born

Every Rapid Wallet is a **real BIP-39 wallet.** Standard. Exportable. Importable into Phantom, Solflare, or any Solana wallet. Nothing proprietary about the key material.

```
Step 1: Generate Seed
  BIP-39 Seed Phrase (12 or 24 words)
  "witch collapse practice feed shame open erupt cactus..."

Step 2: Derive Keypair
  BIP-44 derivation path: m/44'/501'/0'/0' -> Solana Keypair
  (32-byte secret + 32-byte public)

Step 3: Encrypt and Store
  wallet.enc (on disk)
  {
    seed_phrase: AES-256-GCM(plaintext=seed, key=encryption_key)
    unlocks: {
      "password": AES-256-GCM(data=encryption_key, key=password_derived)
      "pin":      AES-256-GCM(data=encryption_key, key=pin_derived)
    }
  }
```

### 4.2 Three Ways to Create a Wallet

**Path A: Google Sign-In (Deterministic)**

Same Google account = same seed = same wallet. Always. Any device.

```
Google OAuth -> derive seed deterministically from Google subject ID
-> BIP-39 seed phrase -> Solana keypair
-> prompt: "Set a password to secure your wallet"
-> encrypt seed with password (AES-256-GCM) -> store on disk
-> show seed phrase ONCE
```

Google is for CREATION and RECOVERY — not for daily unlock. Sign in with Google to create or recover the wallet. Use password/PIN/FaceID to unlock it day-to-day. Google is only needed again if the user wants to recreate the same wallet on a new device (sign in with Google → same seed regenerated → set password → wallet restored).

**Path B: Generate New Seed (Random)**

```
Generate random BIP-39 seed (12 or 24 words) -> Solana keypair
-> prompt: "Set a password" -> encrypt -> store -> show seed once
```

Fresh, random, nobody else has this.

**Path C: Import Private Key**

```
Paste base58 private key -> derive public key
-> prompt: "Set a password" -> encrypt -> store
```

No seed phrase (raw key import). Can export the private key later.

### 4.3 Unlock Is Always Local

Google is NOT used to unlock. After creation, the wallet is locked and protected by whatever the user chose: password, PIN, or biometric.

```
To UNLOCK and SIGN:
  1. User enters password / provides FaceID / enters PIN
  2. Derive encryption key from that credential (Argon2id)
  3. Decrypt seed (or private key) from disk (AES-256-GCM)
  4. Derive keypair from seed (BIP-44) — or use imported key directly
  5. Sign the transaction
  6. Zeroize seed + keypair from memory immediately
  7. Auto-lock after N minutes of inactivity
```

**Multiple unlock methods on the same wallet:**
- User creates wallet with password.
- Later adds a PIN: "Also unlock with 6-digit PIN."
- Later enables FaceID: "Also unlock with FaceID."
- All three decrypt the same encrypted seed.
- Remove one? Others still work.
- Google is not among them. Google creates. Password/PIN/biometric unlocks.

### 4.4 Crypto Choices

| Component | Algorithm | Why |
|---|---|---|
| Seed phrase | BIP-39 (12 or 24 words) | Industry standard. Any wallet can import. |
| Key derivation (seed→keypair) | BIP-44: `m/44'/501'/0'/0'` | Standard Solana derivation path. |
| Key derivation (password→enc key) | Argon2id (64MB, 3 iterations) | Memory-hard, ASIC-resistant, modern. |
| Encryption at rest | AES-256-GCM | Authenticated encryption. Confidentiality + integrity. |
| Memory wipe | `zeroize` crate | Prevent seed lingering in RAM after signing. |

### 4.5 Why This Matters

| Property | What It Means |
|---|---|
| **Standard** | The seed phrase IS the wallet. Import into Phantom — same wallet, same address, same assets. |
| **Non-custodial** | Rapid Studio never sees the seed. Generated on-device, encrypted on-device, signed on-device. |
| **Portable** | User can leave Rapid Wallet anytime. Export seed → import into any wallet. No lock-in. |
| **Recoverable** | Lose device? Import seed phrase on new device → full wallet restored. Or sign in with Google → same seed regenerated. |
| **Convenient** | Unlock with FaceID. Or PIN. Or password. Google is for creating/recovering, not daily unlock. |
| **Battle-tested** | This is how every self-custody mobile wallet works. Standard patterns, standard crypto. |

---

## 5. Wallet Lifecycle — Create, Secure, Unlock, Sign

### 5.1 Lifecycle Diagram

```
                    NO WALLET
                         |
          +--------------+--------------+
          |              |              |
          v              v              v
    CREATE GOOGLE   CREATE RANDOM   IMPORT PK
    (deterministic) (12/24 seed)   (base58 bytes)
          |              |              |
          +--------------+--------------+
                         |
                    SET UNLOCK  <-- password, PIN, or biometric
                         |
                         v
                  WALLET EXISTS
                 (encrypted on disk)
                         |
                         v
                     LOCKED
                  (key encrypted)
                         |
          +--------------+--------------+
          |              |              |
          v              v              v
    UNLOCK PASSWORD  UNLOCK PIN   UNLOCK BIOMETRIC
         |              |              |
         +--------------+--------------+
                         |
                         v
                     UNLOCKED
                    (can sign)
                         |
          +--------------+--------------+
          |              |              |
          v              v              v
       SIGN TX       SIGN MSG       EXPORT KEY
```

### 5.2 Multiple Unlock Methods

A single wallet can have multiple unlock methods. All decrypt the same encrypted seed.

**When wallet is CREATED or IMPORTED:**
1. Wallet is created (Google deterministic, random seed, or imported PK)
2. User sets a password, PIN, or biometric — this is the UNLOCK method
3. Encryption key is derived from the unlock credential (Argon2id)
4. Seed is encrypted with that key (AES-256-GCM)
5. Encrypted blob stored on disk
6. User can add more unlock methods later (add PIN to existing password wallet, enable FaceID, etc.)

**When wallet is UNLOCKED:**
1. User provides password, PIN, or biometric
2. Encryption key is derived from that credential
3. Seed is decrypted from disk
4. Keypair is derived from seed
5. Wallet is unlocked. Can sign.
6. Auto-lock after inactivity.

**The encrypted blob on disk:**
```
wallet.enc {
    seed_phrase: AES-256-GCM(key=encryption_key),
    unlocks: {
        "password": AES-256-GCM(data=encryption_key, key=password_derived),
        "pin":      AES-256-GCM(data=encryption_key, key=pin_derived),
        "faceid":   AES-256-GCM(data=encryption_key, key=enclave_held_key),
    }
}
```

### 5.3 Core API (Rust)

```rust
pub trait RapidWallet {
    // ── LIFECYCLE ──────────────────────────

    /// Create wallet from Google sign-in (deterministic).
    /// Same Google account always produces the same wallet.
    async fn create_from_google(
        google_token: &str,
        unlock_method: UnlockMethod,  // Password, Pin, or Biometric
        opts: CreateOptions,
    ) -> Result<(WalletSession, SeedPhrase), WalletError>;

    /// Create wallet with a fresh random seed phrase.
    async fn create_random(
        word_count: SeedLength,  // 12 or 24
        unlock_method: UnlockMethod,
        opts: CreateOptions,
    ) -> Result<(WalletSession, SeedPhrase), WalletError>;

    /// Import from a 12 or 24-word seed phrase.
    async fn import_from_seed(
        seed_phrase: &str,
        unlock_method: UnlockMethod,
        opts: ImportOptions,
    ) -> Result<WalletSession, WalletError>;

    /// Import from a raw private key (base58 or bytes).
    async fn import_from_private_key(
        private_key: &[u8],
        unlock_method: UnlockMethod,
        opts: ImportOptions,
    ) -> Result<WalletSession, WalletError>;

    // ── UNLOCK / LOCK ──────────────────────

    /// Unlock using password, PIN, or biometric.
    /// Google is NOT accepted here — Google creates, password unlocks.
    async fn unlock(
        method: UnlockMethod,
        credential: UnlockCredential,
    ) -> Result<WalletSession, WalletError>;

    /// Lock the wallet. Wipes decrypted key from memory.
    fn lock(&self);

    /// Add another unlock method to an existing wallet.
    async fn add_unlock_method(
        &self, method: UnlockMethod, credential: UnlockCredential,
    ) -> Result<(), WalletError>;

    /// Remove an unlock method.
    async fn remove_unlock_method(
        &self, method: UnlockMethodType,
    ) -> Result<(), WalletError>;

    /// List registered unlock methods (type only, no credentials).
    fn list_unlock_methods(&self) -> Vec<UnlockMethodType>;

    // ── WALLET INFO ───────────────────────

    /// Get the wallet's Solana address.
    fn address(&self) -> Pubkey;

    /// Check if wallet is currently unlocked.
    fn is_unlocked(&self) -> bool;

    // ── SIGNING ───────────────────────────

    /// Sign a Solana transaction.
    async fn sign_transaction(
        &self, transaction: UnsignedTransaction, opts: SignOptions,
    ) -> Result<SignedTransaction, WalletError>;

    /// Sign an arbitrary message (for auth challenges).
    async fn sign_message(
        &self, message: &[u8],
    ) -> Result<Signature, WalletError>;

    /// Sign and send in one call.
    async fn sign_and_send_transaction(
        &self, transaction: UnsignedTransaction, opts: SignOptions,
    ) -> Result<TransactionResult, WalletError>;

    /// Simulate a transaction before signing (pre-flight check).
    async fn simulate_transaction(
        &self, transaction: UnsignedTransaction,
    ) -> Result<SimulationResult, WalletError>;

    // ── EXPORT ────────────────────────────

    /// Export the seed phrase. Requires re-authentication.
    async fn export_seed_phrase(
        &self, auth: ElevatedAuth,
    ) -> Result<SeedPhrase, WalletError>;

    /// Export the raw private key bytes. Requires re-authentication.
    async fn export_private_key(
        &self, auth: ElevatedAuth,
    ) -> Result<Vec<u8>, WalletError>;

    /// Export the encrypted wallet blob (for backup).
    async fn export_encrypted_backup(&self) -> Result<Vec<u8>, WalletError>;
}
```

### 5.4 Usage Per Platform

**Godot (GDScript):**
```gdscript
var wallet = RapidWallet.new()

# Create with Google + password unlock
var (session, seed) = await wallet.create_from_google(
    google_token, RapidWallet.UNLOCK_PASSWORD, "my_password"
)
print("Save this seed: ", seed)

# Later: unlock with password
await wallet.unlock(RapidWallet.UNLOCK_PASSWORD, "my_password")

# Add FaceID for quick unlock
await wallet.add_unlock_method(RapidWallet.UNLOCK_BIOMETRIC, null)

# Sign
var result = await wallet.sign_and_send(tx)
print(result.signature)
wallet.lock()
```

**React / Web:**
```typescript
import { RapidWallet } from '@rappid-studio/wallet-web';

const wallet = new RapidWallet({ rpcUrl: '...' });

const { session, seedPhrase } = await wallet.createRandom({
    wordCount: 12,
    unlockMethod: 'password',
    credential: 'my_password'
});

await wallet.unlock({ method: 'password', credential: 'my_password' });
const sig = await wallet.signAndSendTransaction(tx);
```

**Unity (C#):**
```csharp
var wallet = new RapidWallet();
await wallet.ImportFromSeed(
    "witch collapse practice feed shame open erupt cactus...",
    UnlockMethod.Password, "mypassword"
);
await wallet.Unlock(UnlockMethod.Password, "mypassword");
var result = await wallet.SignAndSendTransaction(tx);
```

**Swift (iOS):**
```swift
let wallet = RapidWallet()
try await wallet.unlock(method: .biometric, credential: nil)
let result = try await wallet.signAndSend(transaction: tx)
```

### 5.5 What the SDK Does NOT Include

| NOT Included | Why |
|---|---|
| **UI components** | Developers build their own UI. We provide signing, not design. |
| **Balance fetching** | Developer calls RPC. Convenience method optional, not core. |
| **NFT display** | Metadata parsing is developer's responsibility. |
| **Swap interface** | Not a wallet concern. Integrate Jupiter/Orca separately. |
| **On-ramp** | Integrate Stripe/MoonPay/Transak separately. Not wallet core. |

The wallet is the **secure signing core.** Keeping the surface area small keeps it auditable and secure.

---

## 6. Transaction Flow

### 6.1 The Full Path

```
1. APP builds transaction
   Developer constructs Solana transaction:
   instructions + accounts + recent blockhash + fee payer

2. APP calls wallet.sign_and_send(tx)

3. WALLET validates
   - Is this program in the allowlist?
   - Would this exceed spending limits?
   - Does the tx look suspicious?

4. WALLET simulates (optional, recommended)
   - Dry-run against RPC
   - Shows what this will do and cost

5. WALLET signs locally
   - Derives encryption key from unlock credential
   - Decrypts keypair in memory
   - Signs transaction
   - Wipes key from memory immediately (zeroize)
   - May require PIN/biometric for amounts above threshold

6. WALLET returns signed transaction

7. WALLET (or APP) sends to RPC
   Submit to Solana network

8. WALLET returns confirmation
   - Status polling or WebSocket subscription
   - Returns: tx_signature, slot, confirmation_status
```

### 6.2 Where Signing Happens

| Platform | Where Key Lives | Where Signing Happens |
|---|---|---|
| **All platforms** | Encrypted on disk (AES-256-GCM). Encryption key from password/PIN/biometric. | Entirely on-device. Decrypt → sign → zeroize. No server. |
| **iOS (opt. upgrade)** | Key encrypted on disk. Encryption key in Secure Enclave. | On-device. Enclave holds decryption key. |
| **Android (opt. upgrade)** | Key encrypted on disk. Encryption key in TEE/StrongBox. | On-device. TEE holds decryption key. |
| **Web (WASM)** | Key encrypted in IndexedDB. Encryption key from password/WebAuthn PRF. | Entirely in-browser. No server. |

---

## 7. Security Model

### 7.1 Threat Model

| Attacker | What They Want | Defense |
|---|---|---|
| **App developer** (embedding wallet) | Steal user keys | Keys never exposed to app. SDK is black box. App gets signatures, never keys. |
| **Device thief** | Access wallet on stolen device | Encrypted blob useless without unlock. Biometric/PIN required. Auto-lock. |
| **Malware on device** | Read key from memory | Key in memory for milliseconds. Zeroized immediately. Argon2id memory-hard derivation. |
| **Network attacker** | Intercept signing | All signing is local. No signing requests leave the device. RPC is TLS 1.3. |
| **Malicious dApp / game** | Trick user into signing bad tx | Simulation before signing. Program allowlist. Amount warnings. |
| **Supply chain** | Compromise SDK distribution | Signed releases. Reproducible builds. Audited core. Open source. |
| **Physical device + coercion** | Force unlock and sign | Spending limits. Duress PIN option. Timelock for large transactions. |
| **User forgets unlock** | Lose access | Multiple unlock methods. Seed phrase at creation. Encrypted backup. |

### 7.2 Defense in Depth

```
Layer 1:  Auth                    Password / PIN / biometric
Layer 2:  Key derivation          Argon2id (memory-hard, 64MB, 3 iterations)
Layer 3:  Encryption at rest      AES-256-GCM on disk
Layer 4:  Memory protection       Key decrypted only for signing, zeroized immediately
Layer 5:  Auto-lock               Wallet locks after N minutes of inactivity
Layer 6:  Transaction gating      Biometric or PIN for amounts above threshold
Layer 7:  Spending limits         Configurable daily/weekly caps
Layer 8:  Program allowlist       Only known programs can be called
Layer 9:  Simulation              Dry-run every tx before signing
Layer 10: Rate limiting           Max N signatures per minute
```

### 7.3 Auditing

- Core wallet Rust code: third-party security audit before mainnet.
- Cryptographic review of key derivation + encryption scheme.
- Penetration testing: annual + before major releases.
- Bug bounty: public program on Immunefi.
- **Everything is open source.** No server infra to hide. Security through transparency.

---

## 8. Backup & Recovery

### 8.1 The Golden Rule

**You are responsible for your key. Rapid Studio cannot recover it. Back it up.**

This is non-custodial. No server. No "forgot password" reset. No admin key. The user holds the seed. If they lose it, it's gone.

### 8.2 Three Recovery Paths

| Path | How | When |
|---|---|---|
| **Seed Phrase** | Import 12/24 words on new device. | Always available. Shown once at creation. |
| **Google Sign-In** | Sign in with same Google account. Same deterministic seed regenerated. | Only if wallet was created via Google. |
| **Encrypted Backup** | Import `wallet.enc` file + unlock with password/PIN/biometric. | If user exported backup. |

### 8.3 Recovery Flow

```
User gets new device / reinstalls app
  → Opens Rapid Wallet
  → "Create New" or "Import Existing"
  → Choose:
      [A] Sign in with Google → same wallet restored → set unlock → done
      [B] Import Seed Phrase → enter 12/24 words → set unlock → done
      [C] Import Encrypted Backup → select wallet.enc → unlock → done
      [D] Import Private Key → paste key → set unlock → done
  → Wallet restored.
```

### 8.4 At Creation, the SDK Should

1. Show the seed phrase. Require confirmation ("Enter word 4, 8, 12").
2. Strongly suggest adding a second unlock method (e.g., add PIN to password wallet).
3. Offer encrypted backup export.

### 8.5 What Rapid Studio Cannot Do

- Cannot recover your wallet if you lose all unlock methods AND your seed phrase.
- Cannot freeze or seize your assets.
- Cannot sign transactions on your behalf.
- Cannot reset your password.

This is the tradeoff of non-custodial. Your keys, your responsibility, your freedom.

---

## 9. Platform Bindings

Rust core compiles to native, WASM, and FFI. Each platform gets a thin binding:

| Platform | Install | Binding Type |
|---|---|---|
| **Godot** | Copy `addons/rapid-wallet/` into project | GDExtension (Rust → GDScript) |
| **Unity** | `.unitypackage` or UPM git URL | Native plugin (Rust → C#) |
| **Web / React** | `npm install @rappid-studio/wallet-web` | WASM + TypeScript |
| **iOS** | Swift Package Manager | Swift FFI |
| **Android** | Gradle: `implementation 'gg.rappid:wallet:1.0'` | Kotlin JNI |
| **React Native** | `npm install @rappid-studio/wallet-rn` | Native module |
| **CLI / Backend** | `cargo install rapid-wallet` | Rust binary |

Each binding is ~100–400 lines of glue code. The heavy lifting is in the Rust core.

---

## 10. Repository Structure

```
rapid-wallet/                          # GitHub: Rappid-Studio/rapid-wallet
├── core/                              # Rust crate: rapid-wallet-core
│   ├── src/
│   │   ├── lib.rs                     # Public API
│   │   ├── creation/                  # Wallet creation paths
│   │   │   ├── google_deterministic.rs
│   │   │   ├── random_seed.rs
│   │   │   └── import.rs
│   │   ├── unlock/                    # Unlock methods
│   │   │   ├── password.rs
│   │   │   ├── pin.rs
│   │   │   └── biometric.rs
│   │   ├── signing/                   # Transaction building + signing
│   │   ├── key_manager/               # Encrypt, decrypt, zeroize
│   │   ├── security/                  # Limits, allowlist, rate limiting
│   │   ├── rpc/                       # Solana RPC client
│   │   └── export/                    # Seed, private key, backup
│   ├── Cargo.toml
│   └── tests/
├── bindings/                          # Per-platform thin wrappers
│   ├── godot/
│   ├── unity/
│   ├── web/
│   ├── ios/
│   ├── android/
│   └── react-native/
├── examples/                          # Minimal integration demos
├── docs/
│   └── sdk-spec.md                    # This file
├── .gitignore
├── LICENSE                            # MIT
└── README.md
```

---

## 11. Relationship to Rapid Studio Ecosystem

Rapid Wallet is a standalone product. It is used by:

```
RAPID WALLET (standalone, MIT)
         |
         +---> Rogue Lads (player identity + signing)
         |
         +---> Future Rapid Studio games
         |
         +---> Third-party apps (Godot games, Unity games,
               web apps, mobile apps...)
```

---

## 12. Monetization

The core SDK is **free and MIT-licensed.** Potential revenue:

| Model | Detail |
|---|---|
| **Core SDK** | Free. MIT. Forever. |
| **Enterprise** | White-label, custom backends, SLAs, compliance support. |
| **White-label** | "Your brand's wallet, powered by Rapid Wallet." |
| **Ecosystem** | Every app that embeds Rapid Wallet grows the Rapid Studio ecosystem. |

---

## 13. Development Roadmap

### Immediate (Next 2 Weeks)
- [ ] Scaffold `rapid-wallet-core` Rust crate
- [ ] Implement encrypted storage (AES-256-GCM + Argon2id)
- [ ] Wire up existing Google → keypair package
- [ ] Implement `create_from_google`, `create_random`, `import_from_seed`, `import_from_private_key`
- [ ] Implement `unlock(password)` + `lock()`
- [ ] End-to-end: unlock → sign → send → confirm on devnet

### Short-Term (Month 1–2)
- [ ] Multiple unlock methods (add/remove password, PIN, biometric)
- [ ] Export (seed phrase, private key, encrypted backup)
- [ ] Godot binding (GDExtension)
- [ ] Web binding (WASM)
- [ ] Security review of key management + encryption

### Medium-Term (Month 3–6)
- [ ] Unity, iOS, Android bindings
- [ ] Spending limits, program allowlist, rate limiting
- [ ] Secure enclave upgrade for iOS/Android
- [ ] External security audit
- [ ] v1.0 release (MIT license)
- [ ] Integrate with Rogue Lads

---

## 14. The One-Sentence Pitch

**"Create a wallet with Google, a seed phrase, or a private key. Secure it with a password. Embed it anywhere."**
