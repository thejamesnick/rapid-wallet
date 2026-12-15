# Rapid Wallet — Platform Bindings

> The Rust core handles encryption. Bindings handle WHERE the encryption key lives and HOW the user unlocks it.

---

## The Pattern

Every platform does the same thing:

```
1. Generate random 32-byte encryption key
2. Encrypt the seed with it (AES-256-GCM) → store encrypted seed on disk
3. Store the encryption key in platform's secure storage
4. When unlocking: platform biometric/PIN → retrieve key → decrypt seed → sign
```

The core encryption (`encryption.rs`) never changes. Only where the key lives changes per platform.

---

## Binding: iOS (Swift)

**Secure storage:** iOS Keychain with biometric protection

```
SETUP:
  let key = random 32 bytes
  Keychain.save(key, protection: .biometric(.faceID, fallback: .devicePasscode))
  // Key is now in Secure Enclave. Only FaceID/TouchID or device PIN can retrieve it.

UNLOCK:
  Keychain.load(protection: .biometric)  → OS shows FaceID → user authenticates → key returned
  decrypt_seed(key) → derive keypair → sign

IOS FLOW:
  App: "Unlock wallet"
  iOS: [FaceID scan]
  User: looks at phone
  iOS: "Verified" → hands encryption key to app
  App: decrypts seed, signs tx, zeroizes
```

**What the binding provides:**
- `unlock_with_biometrics()` — triggers FaceID/TouchID, retrieves key, returns WalletSession
- `unlock_with_device_pin()` — fallback when biometrics unavailable (iPhone SE, older devices)
- Keychain-backed encryption key storage

---

## Binding: Android (Kotlin)

**Secure storage:** Android Keystore with biometric prompt

```
SETUP:
  val key = random 32 bytes
  Keystore.save(key, userAuthenticationRequired = true, timeout = 30 seconds)
  // Key is in TEE/StrongBox. Requires fingerprint/face/PIN to retrieve.

UNLOCK:
  BiometricPrompt.Builder(context)
    .setTitle("Unlock Wallet")
    .setNegativeButton("Use PIN")
    .build()
    .authenticate(cryptoObject)
  → OS shows fingerprint dialog → user authenticates → key retrieved

ANDROID FLOW:
  App: "Unlock wallet"
  Android: [Fingerprint icon]
  User: touches sensor
  Android: "Verified" → hands encryption key to app
  App: decrypts seed, signs tx, zeroizes
```

**What the binding provides:**
- `unlock_with_biometrics()` — triggers fingerprint/face, retrieves key, returns WalletSession
- `unlock_with_device_pin()` — fallback (pattern, PIN, or password)
- Keystore-backed encryption key storage

---

## Binding: Web (WASM + TypeScript)

**Secure storage:** No hardware secure enclave in browsers. Best available options:

```
OPTION A: Password/PIN (always works)
  User types password → Argon2id → derive key → decrypt seed
  Same as the core Rust password flow.

OPTION B: WebAuthn PRF (new, Chrome + Edge)
  Uses platform biometric (Windows Hello, macOS TouchID, Android fingerprint)
  Browser requests biometric → if valid, returns PRF output → use as encryption key
  Limited browser support. Good for progressive enhancement.

OPTION C: IndexedDB + password
  Store encrypted seed in IndexedDB. Unlock with password.
  Simplest. Works everywhere.
```

**What the binding provides:**
- `unlock_with_password(password)` — Argon2id → decrypt (works everywhere)
- `unlock_with_pin(pin)` — 6-digit, faster Argon2id params
- `unlock_with_webauthn()` — biometric via WebAuthn PRF (progressive enhancement)
- Encrypted seed stored in IndexedDB

---

## Binding: Godot (GDExtension + Platform Plugins)

**Godot doesn't have built-in biometric APIs.** The Godot binding delegates to platform-native code:

```
Godot (GDScript):
  wallet.unlock(UNLOCK_BIOMETRIC)
        │
        ▼
  GDExtension (Rust core)
        │ does NOT handle biometrics itself
        │ delegates to platform plugin
        ▼
  ┌──────────────┬──────────────┐
  │ iOS Plugin   │ Android Plugin│
  │ (Swift)      │ (Kotlin)      │
  │ Keychain     │ Keystore      │
  └──────────────┴──────────────┘
        │              │
        ▼              ▼
  Returns encryption key to Rust core → decrypt seed → sign
```

**What the binding provides:**
- `unlock(UNLOCK_PASSWORD, "mypassword")` — works everywhere, no platform code needed
- `unlock(UNLOCK_PIN, "123456")` — 6-digit, faster Argon2id
- `unlock(UNLOCK_BIOMETRIC)` — delegates to platform plugin (iOS Keychain / Android Keystore)
- `unlock(UNLOCK_DEVICE_PIN)` — fallback (device PIN, pattern, password)

---

## Binding: Unity (C#)

Same pattern as Godot. Unity doesn't have built-in biometric APIs.

```
C#:
  wallet.Unlock(UnlockMethod.Biometric);
        │
        ▼
  Native plugin (C bindings to iOS/Android)
        │
        ▼
  iOS Keychain / Android Keystore → key → decrypt
```

---

## Binding: CLI / Backend (Rust)

No biometrics. Password or PIN only. Servers don't have fingers.

```
CLI:
  rapid-wallet unlock --password "mypassword"
  rapid-wallet unlock --pin "123456"
  rapid-wallet unlock --key-file wallet.enc  (prompts for password)
```

---

## Binding: React Native

Wraps the native iOS/Android biometric APIs directly:

```typescript
import ReactNativeBiometrics from 'react-native-biometrics';

// Setup: store key in platform keychain
await RNBiometrics.createSignature({ promptMessage: 'Secure your wallet' });

// Unlock: biometric prompt + retrieve key
const { success } = await RNBiometrics.simplePrompt({ promptMessage: 'Unlock wallet' });
if (success) {
  const key = await getKeyFromKeychain();
  wallet.unlockWithKey(key);
}
```

---

## Summary: What Each Platform Supports

| Platform | Password | PIN | Biometric | Device PIN Fallback |
|---|---|---|---|---|
| **iOS** | ✅ | ✅ | ✅ FaceID/TouchID | ✅ |
| **Android** | ✅ | ✅ | ✅ Fingerprint/Face | ✅ |
| **Web** | ✅ | ✅ | ⚠️ WebAuthn PRF (limited) | ❌ |
| **Godot** | ✅ | ✅ | ✅ via platform plugin | ✅ |
| **Unity** | ✅ | ✅ | ✅ via platform plugin | ✅ |
| **CLI** | ✅ | ✅ | ❌ | ❌ |
| **React Native** | ✅ | ✅ | ✅ native APIs | ✅ |

---

## Implementation Order

1. **Password** — already done in Rust core. Works everywhere. Ship first.
2. **PIN** — same as password, shorter, faster Argon2id. Done in core.
3. **iOS biometric** — Swift binding + Keychain. ~100 lines.
4. **Android biometric** — Kotlin binding + Keystore. ~100 lines.
5. **Godot platform plugins** — wrap iOS + Android bindings for Godot.
6. **Web WebAuthn** — progressive enhancement, only where supported.
