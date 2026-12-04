# QuantumVault CLI: Vault End-to-End Integration Report

 **Scope:** vault init, identity/key commands, mount/unmount, invalid input, CLI ↔ filesystem ↔ crypto integration

> ⚠️ The crypto backend (`crypto_api.py`, `crypto_sign.py`) is still a **deterministic HMAC simulation**, not real ML-KEM / ML-DSA / AES-GCM. Don't use this vault for real data.

## 1. Results

| Suite | Command | Result |
|---|---|---|
| Unit + integration (pytest) | `PYTHONPATH=. python -m pytest tests -q` | **334 passed, 70 subtests passed** (was 328) |
| New subprocess E2E tests | `pytest tests/test_e2e_vault_integration.py -v` | **6/6 passed** |
| Vault E2E terminal transcript | `bash scripts/run_vault_e2e.sh` | **49 passed, 0 failed** |
| POSIX signature matrix | `python run_posix_signature_scenarios.py` | **78/78 passed** |
| Earlier CLI verification runner | `python run_cli_e2e_verification.py` | **95 pass / 3 fail / 3 not integrated** (was 82 / 15 / 4) |

## 2. Integration failures found and fixed

| # | Failure (before) | Fix |
|---|---|---|
| 1 | `qv init` wrote nothing; vault ID, shards and fingerprint were hardcoded | `init` now creates `--vault-dir` (0700) with `vault.json`, `identities.json`, `mounts.json`, `keys/`, `data/`, a random root key reference (`keys/root.secret`, 0600) and a `root-kek-01` key. Re-init is refused unless `--force` is passed |
| 2 | `qv status` always said HEALTHY, even with no vault | Reads the real vault. Returns exit 3 when no vault exists; shows seal state and identity/mount/key counts |
| 3 | Identity create/update/delete/revoke changed nothing; IDs used Python's per-process `hash()` | Changes now persist across processes. IDs are stable (SHA-256), and each identity is bound to a generated ML-DSA-65 (simulated) signing key and fingerprint |
| 4 | No key-generation command | Added `qv key generate` and `qv key list`. `key status` and `key rotate` read the keyring; `rotate --re-encrypt-all` really re-encrypts every stored secret |
| 5 | `mount enable` / `unmount` printed success but changed nothing | The mount table persists. Duplicate mount → 2, missing mount → 4, `sys/` without `--force` → 2. `fuse-vfs` mounts record whether a kernel FUSE backend is available |
| 6 | `secret put/get` were mocks (`get` always returned a hardcoded value) | Wired to `CryptoAPI.encrypt_secret` / `decrypt_secret_verified`. Envelopes are stored in `data/`, bound to path+version, with a random nonce per secret so identical values give different ciphertext. Tampering → exit 6 |
| 7 | `secret put` with no input silently stored `default-mock-payload`; `--file` stored a placeholder string | Exactly one of `--value`, `--file` or `--stdin` is required. Files are read as real bytes, and binary data round-trips |
| 8 | `export-private -a ml-kem-768` silently exported an ML-DSA-65 key | Now an error (exit 7) |
| 9 | Private key files were written 0644; anyone could export any key ID | Files are written 0600 and JSON output omits the key when `-o` is used. The key must exist in the keyring, the algorithm must match, and the vault must be unsealed |
| 10 | No seal/lock state | Added `qv seal` / `qv unseal`. A sealed vault blocks secret and key access (exit 3) |
| 11 | KEM `export-public` returned a hardcoded, truncated PEM | Uses `crypto_api.export_kem_public_key` |

## 3. Still open (not fixed in this round)

- **Simulated crypto (ENC-10, ENC-11, SEC-10):** at the library level, IVs and capsules are deterministic per key ID, and anyone who knows a key ID can derive the secret. The vault works around this by using a random 192-bit root reference plus a per-secret nonce, but real ML-KEM/ML-DSA (e.g. liboqs) is still needed.
- **No kernel FUSE mount:** `/dev/fuse` and `fusermount3` exist in this sandbox, but there is no `CAP_SYS_ADMIN` (`mount` returned "permission denied") and there is no FUSE daemon implementation. Mount/unmount covers the vault's mount table, not a mounted filesystem.
- **No `qv encrypt` / `qv decrypt` file commands** (ENC-12/13). Encryption runs through `qv secret put/get`.
- **Placeholders:** recovery shards are labels only (no Shamir splitting), `unseal` doesn't verify shards, and secret version history isn't kept.
- **UX:** `qv verify -s <file>` treats the value as a signature string. Use `--signature-file`.
- The C API, Rust FFI and FUSE components weren't in the accessible files, so they weren't tested.

## 4. Files changed

- **New:** `quantumvault/vault_store.py`, `tests/conftest.py` (each test gets a fresh vault), `tests/test_e2e_vault_integration.py`, `scripts/run_vault_e2e.sh`, `VAULT_E2E_TERMINAL_OUTPUT.txt`
- **Rewired:** `commands/init_cmd.py`, `status_cmd.py` (+ seal/unseal), `identity_cmd.py`, `mount_cmd.py`, `key_cmd.py`, `secret_cmd.py`, `cli.py`
- **Tests updated for real persistence:** `test_argument_parsing.py`, `test_vault_commands.py`, `test_e2e_signing_workflow.py`, `test_signature_commands.py`, `run_posix_signature_scenarios.py`, `run_cli_e2e_verification.py`

Suggested commit: `feat(cli): persist vault state and wire CLI to filesystem and crypto API; add vault E2E tests`

## 5. Terminal output: `scripts/run_vault_e2e.sh`

```text
=== 1. Vault initialization ===
$ qv status
Error [QV_EXIT_VAULT_LOCKED]: No vault found at '$VAULT'.
Hint: Run 'qv init' (or pass --vault-dir / set QV_VAULT_DIR to an initialized vault).
[PASS] rc=3  status before init reports missing vault

$ qv init --shares 5 --threshold 3 --algorithm ml-kem-768
Vault initialized successfully.
Vault ID: qv-vault-d5d21669b8
Vault Directory: $VAULT
PQC Suite: ml-kem-768
Storage Backend: local-encrypted
Root Fingerprint: SHA256:2c4e6735e84076acd379b2198d8e0d3f40c57a70908f4cd9725a1ed355582422
Threshold: 3 of 5 shards required for recovery.
Generated 5 recovery shard labels (placeholder; Shamir sharing not implemented).
[PASS] rc=0  init creates vault

[PASS] vault dir is 0700

[PASS] root.secret is 0600 and never printed

$ qv init
Error [QV_EXIT_INVALID_ARGS]: A vault is already initialized at '$VAULT'.
Hint: Use a different --vault-dir, or pass --force to re-initialize (destroys existing data).
[PASS] rc=2  re-init without --force is refused

$ qv init --shares 2 --threshold 3 --force
Error [QV_EXIT_INVALID_ARGS]: Threshold (3) cannot exceed total shares (2).
Hint: Adjust --threshold to be less than or equal to --shares.
[PASS] rc=2  threshold > shares rejected

$ qv status
QuantumVault Status: HEALTHY
Sealed: False (Unlocked)
Vault ID: qv-vault-d5d21669b8
Vault Directory: $VAULT
Version: 0.1.0-alpha
PQC Suite: ml-kem-768
Identities: 0  Mounts: 2  Keys: 1
Crypto Backend: simulation (NOT production cryptography)
[PASS] rc=0  status after init

=== 2. Identity & key commands ===
$ qv identity create alice-dev --type user --role developer
Identity 'alice-dev' created successfully with ID 'id-use-9577' (Type: user, Auth: ml-dsa-65).
============================================================
  Identity ID:     id-use-9577
  Name:            alice-dev
  Type:            user
  Status:          ACTIVE
  Auth Method:     ml-dsa-65
  PQC Fingerprint: SHA256:b0bad44c2f81109b76c0d2682817cb4d
  Assigned Roles:  developer
  Created At:      2026-12-04T19:26:14Z
  Metadata:
    - provisioned_by: qv-cli
[PASS] rc=0  create identity (binds ML-DSA-65 signing key)

$ qv identity create alice-dev --type user
Usage: qv identity create [OPTIONS] NAME
Try 'qv identity create -h' for help.

Error: Invalid value: Vault identity 'alice-dev' already exists with ID 'id-use-9577'. Use --force to overwrite.
[PASS] rc=2  duplicate identity refused

$ qv identity list
ID           NAME       TYPE  STATUS  AUTH METHOD  POLICIES/ROLES
-----------------------------------------------------------------
id-use-9577  alice-dev  user  active  ml-dsa-65    developer
-----------------------------------------------------------------
Showing 1 of 1 identities (offset 0, limit 20)
[PASS] rc=0  identity persists across processes

$ qv identity get ghost-user
Error [QV_EXIT_SECRET_NOT_FOUND]: Vault identity 'ghost-user' was not found.
Hint: Run 'qv identity list' to see all registered identities.
[PASS] rc=4  unknown identity -> not found

$ qv key generate app-kem -a ml-kem-768
Generated ML-KEM-768 kem key 'app-kem'.
  Fingerprint: SHA256:552f180f6cd9d918d78082a29e36d95dee290c2ca0db90ab9c5868e0858f2ee1
  Export public key with: qv key export-public app-kem
[PASS] rc=0  generate KEM key

$ qv key generate app-signer -a ml-dsa-65
Generated ML-DSA-65 signature key 'app-signer'.
  Fingerprint: SHA256:45eee38c85a7df95295ce9802d728a4d
  Export public key with: qv key export-public app-signer
[PASS] rc=0  generate signature key

$ qv key generate app-kem -a ml-kem-768
Error [QV_EXIT_INVALID_ARGS]: Key 'app-kem' already exists in this vault.
Hint: Choose another key ID or pass --force to replace it.
[PASS] rc=2  duplicate key refused

$ qv key generate bad-key -a rsa-2048
Error [QV_EXIT_PQC_ALGO_ERROR]: Algorithm 'rsa-2048' cannot be used for key generation.
Hint: Use one of: hybrid-kyber768-x25519, ml-kem-1024, ml-kem-768, falcon-1024, falcon-512, hybrid-mldsa65-ed25519, ml-dsa-65, ml-dsa-87, sphincs+-sha2-128s, sphincs+-shake-256s.
[PASS] rc=7  unsupported algorithm rejected

$ qv key list
app-kem                              ml-kem-768             kem        v1  active
app-signer                           ml-dsa-65              signature  v1  active
identity.id-use-9577                 ml-dsa-65              signature  v1  active
root-kek-01                          ml-kem-768             kem        v1  active
[PASS] rc=0  list keys

$ qv key export-private app-kem -a ml-kem-768
Error [QV_EXIT_PQC_ALGO_ERROR]: Private key export is only supported for signature algorithms; got 'ml-kem-768'.
Hint: Use one of: falcon-1024, falcon-512, hybrid-mldsa65-ed25519, ml-dsa-65, ml-dsa-87, sphincs+-sha2-128s, sphincs+-shake-256s.
[PASS] rc=7  export-private refuses KEM algorithm (no silent substitution)

$ qv --format json key export-private app-signer -a ml-dsa-65 -o $WORK/app-signer.pem
{
  "key_id": "app-signer",
  "algorithm": "ML-DSA-65",
  "format": "PEM",
  "output": "$WORK/app-signer.pem",
  "file_mode": "0600"
}
[PASS] rc=0  export-private to file

[PASS] private key file is 0600

$ qv sign -a ml-dsa-65 -K $WORK/app-signer.pem -f $WORK/release.txt -o $WORK/release.txt.sig
QuantumVault Post-Quantum Signature Generated
============================================================
  Key ID:          app-signer
  Algorithm:       ML-DSA-65
  Encoding:        base64
  Context:         (none)
  Signature Size:  3309 bytes
  Output File:     $WORK/release.txt.sig
============================================================
[PASS] rc=0  sign with exported key file

$ qv verify -a ml-dsa-65 -k app-signer -f $WORK/release.txt --signature-file $WORK/release.txt.sig
Signature Verification Result
============================================================
  Status:          VERIFIED (Valid Cryptographic Signature)
  Key Identifier:  app-signer
  Algorithm:       ML-DSA-65
  Context:         (none)
  Verification At: 2026-12-04T19:26:18Z
============================================================
[PASS] rc=0  verify signature

$ qv verify -a ml-dsa-65 -k app-signer -f $WORK/release.txt --signature-file $WORK/release.txt.sig
Error [QV_EXIT_INTEGRITY_FAIL]: Signature verification FAILED.
Details: Cryptographic integrity failure: signature does not match payload, key, or algorithm.
Key: app-signer, Algorithm: ML-DSA-65
[PASS] rc=6  verify fails on modified file

=== 3. Mount / unmount ===
$ qv mount enable team/kv/ --type kv-v2
Successfully mounted 'kv-v2' engine at 'team/kv/'
  PQC Algorithm:      ml-kem-768
  Mode:               read-write
  Default Lease TTL:  1h
  Max Lease TTL:      24h
  Description:        User-defined secret engine mount
[PASS] rc=0  mount kv engine

$ qv mount enable fs/secure/ --type fuse-vfs
Successfully mounted 'fuse-vfs' engine at 'fs/secure/'
  PQC Algorithm:      ml-kem-768
  Mode:               read-write
  Default Lease TTL:  1h
  Max Lease TTL:      24h
  Description:        User-defined secret engine mount
[PASS] rc=0  mount fuse-vfs

$ qv mount enable team/kv/
Error [QV_EXIT_INVALID_ARGS]: Mount point 'team/kv/' is already mounted by 'kv-v2'.
Hint: Choose a unique mount path or unmount the existing engine first.
[PASS] rc=2  duplicate mount refused

$ qv mount list
MOUNT PATH  ENGINE TYPE  PQC CIPHER   STATUS   MODE  DESCRIPTION
----------------------------------------------------------------
secret/kv/  kv-v2        ml-kem-768   mounted  rw    Post-quantum encrypted key-value secrets engine
sys/        system       ml-kem-1024  mounted  ro    QuantumVault internal system and cryptographic core
team/kv/    kv-v2        ml-kem-768   mounted  rw    User-defined secret engine mount
fs/secure/  fuse-vfs     ml-kem-768   mounted  rw    User-defined secret engine mount
----------------------------------------------------------------
Showing 4 of 4 mounts (offset 0, limit 20)
[PASS] rc=0  mount list shows persisted mounts

$ qv unmount team/kv/
Successfully unmounted engine 'kv-v2' at path 'team/kv/'.
[PASS] rc=0  unmount team/kv/

[PASS] unmount persisted

$ qv unmount team/kv/
Error [QV_EXIT_SECRET_NOT_FOUND]: Mount point 'team/kv/' does not exist.
Hint: Run 'qv mount list' to view active mounts.
[PASS] rc=4  unmount missing mount

$ qv unmount sys/
Error [QV_EXIT_INVALID_ARGS]: Cannot unmount protected system mount point 'sys/' without --force flag.
Hint: Use --force only for emergency vault maintenance.
[PASS] rc=2  protected sys/ refuses unmount without --force

=== 4. Secrets: CLI -> CryptoAPI -> filesystem ===
$ qv secret put app/db/password --value S3cr3t-P@ss
Secret stored successfully at 'app/db/password' (version 1, 11 bytes, cipher: ML-KEM-768+AES-256-GCM).
[PASS] rc=0  put secret

[PASS] plaintext not on disk

$ qv secret get app/db/password
S3cr3t-P@ss
[PASS] rc=0  get secret decrypts

$ qv secret put app/blob --file $WORK/blob.bin
Secret stored successfully at 'app/blob' (version 1, 4096 bytes, cipher: ML-KEM-768+AES-256-GCM).
[PASS] rc=0  put binary file

$ qv secret put app/empty --value 
Secret stored successfully at 'app/empty' (version 1, 0 bytes, cipher: ML-KEM-768+AES-256-GCM).
[PASS] rc=0  put empty value

$ qv secret put app/none
Error [QV_EXIT_INVALID_ARGS]: Provide exactly one of --value, --file, or --stdin.
Hint: Example: qv secret put api/token --stdin < token.txt
[PASS] rc=2  put with no source rejected

$ qv secret put app/x --value a --stdin
Error [QV_EXIT_INVALID_ARGS]: Provide exactly one of --value, --file, or --stdin.
Hint: Example: qv secret put api/token --stdin < token.txt
[PASS] rc=2  put with two sources rejected

$ qv key rotate --re-encrypt-all
Key rotated to version 2 for 'root-kek-01' using ml-kem-768. Re-encrypted: 3 items.
[PASS] rc=0  rotate root KEK and re-encrypt

$ qv secret get app/db/password
S3cr3t-P@ss
[PASS] rc=0  secret still decrypts after rotation

$ qv secret get app/db/password
Error [QV_EXIT_INTEGRITY_FAIL]: Cryptographic integrity failure: authentication tag mismatch or payload corrupted.
[PASS] rc=6  tampered ciphertext detected

$ qv secret get app/nope
Error [QV_EXIT_SECRET_NOT_FOUND]: Secret 'app/nope' does not exist.
Hint: List available secrets with 'qv secret list' or keys with 'qv key status'.
[PASS] rc=4  missing secret

$ qv seal
Vault qv-vault-d5d21669b8 sealed.
[PASS] rc=0  seal vault

$ qv secret get app/empty
Error [QV_EXIT_VAULT_LOCKED]: Vault at '$VAULT' is sealed.
Hint: Run 'qv unseal' before accessing secrets.
[PASS] rc=3  sealed vault blocks secret access

$ qv unseal
Vault qv-vault-d5d21669b8 unsealed.
[PASS] rc=0  unseal vault

=== 5. Invalid commands & inputs ===
$ qv frobnicate
Usage: qv [OPTIONS] COMMAND [ARGS]...
Try 'qv -h' for help.

Error: No such command 'frobnicate'.
[PASS] rc=2  unknown command

$ qv status --bogus
Usage: qv status [OPTIONS]
Try 'qv status -h' for help.

Error: No such option: --bogus
[PASS] rc=2  unknown option

$ qv secret get app/../etc/passwd
Usage: qv secret get [OPTIONS] PATH
Try 'qv secret get -h' for help.

Error: Invalid value for 'PATH': Secret path cannot contain directory traversal '..': 'app/../etc/passwd'.
[PASS] rc=2  path traversal rejected

$ qv key generate bad;id
Usage: qv key generate [OPTIONS] KEY_ID
Try 'qv key generate -h' for help.

Error: Invalid value for 'KEY_ID': Invalid Key ID 'bad;id'. Must be 2-64 alphanumeric characters, '.', '_', or '-'.
[PASS] rc=2  invalid key id

$ qv --format json mount enable bad path
{
  "error": {
    "code": "QV_EXIT_INVALID_ARGS",
    "exit_code": 2,
    "message": "Invalid value for 'PATH': Mount path 'bad path' contains forbidden characters (' '). Only alphanumeric characters, '.', '_', '-', and '/' are permitted."
  }
}
[PASS] rc=2  structured JSON error

==============================
RESULT: 49 passed, 0 failed
```

## 6. Terminal output: earlier verification runner (failures only)

```text
  [NOT_INTEGRATED] INV-16 Encrypt/decrypt commands exist -- no 'qv encrypt'/'qv decrypt'; CryptoAPI.encrypt_secret is library-only
  [FAIL          ] ENC-10 [library] fresh IV/capsule per encryption (no nonce reuse) -- identical IV and KEM capsule every call -> keystream reuse
  [FAIL          ] ENC-11 [library] decryption requires private material, not just the key ID -- decrypt_secret succeeds from the key ID string alone
  [NOT_INTEGRATED] ENC-12 'qv encrypt' CLI workflow -- command does not exist
  [NOT_INTEGRATED] ENC-13 'qv decrypt' CLI workflow -- command does not exist
  [FAIL          ] SEC-10 public key does not reveal what is needed to forge signatures -- forged signature verified against victim.pub.pem: public key parses to key ID 'victim', and signing secret is derived from the key ID alone
SUMMARY: {'PASS': 95, 'FAIL': 3, 'NOT_INTEGRATED': 3, 'TOTAL': 101}
```
