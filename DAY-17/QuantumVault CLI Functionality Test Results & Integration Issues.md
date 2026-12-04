# QuantumVault CLI Functionality Test Results & Integration Issue Report

**Scope:** `qv` CLI in `quantumvault/` (Python/Click), tested as real subprocesses
**Harness:** `run_cli_e2e_verification.py` (raw results: `cli_e2e_results.json`)

## 1. Summary

| Result | Count |
|---|---:|
| PASS | 82 |
| FAIL | 15 |
| NOT INTEGRATED | 4 |
| **Total checks** | **101** |

Regression suites run in the same session: **328/328 unit tests passed** (70 subtests) and the POSIX signature matrix passed **78/78**.

**Bottom line**
- ML-DSA-65 sign/verify through the CLI works end to end, and error handling for missing/invalid input is solid (20/20).
- ML-KEM-768 key generation is **not integrated**: there is no keygen command, and `key export-public` prints a hardcoded, truncated placeholder.
- Encryption/decryption is **not integrated** into the CLI: `secret put/get/list` are mocks that never call `CryptoAPI`, and there is no `encrypt`/`decrypt` command.
- Sensitive-output checks found three real exposure problems (SEC-08, SEC-09, SEC-10), on top of the known fact that all crypto is a deterministic HMAC simulation.

> **Security status:** every algorithm label (ML-KEM-768, ML-DSA-65, etc.) is backed by a deterministic HMAC simulation, not FIPS 203/204 code. No `liboqs` binding is installed (`import oqs` fails). A PASS here proves CLI wiring and error handling only.

## 2. Command inventory (task 1-2)

| Command | Subcommands / key arguments | Backed by |
|---|---|---|
| `qv sign` | `-k/--key-id`, `-K/--key-file`, `--private-key`, `-d`, `-f`, `PAYLOAD_PATH`/`-`, `-a`, `-H`, `-c`, `-e`, `-o`, `--raw` | `crypto_sign` simulation |
| `qv verify` | `-s` (`@file` or `-`), `--signature-file`, `-k`, `-p`, `-K`, `--key`, `-d`, `-f`, `-a`, `-H`, `-c`, `-e`; auto-detects `<file>.sig` | `crypto_sign` simulation |
| `qv key` | `status`, `rotate`, `export-public`, `export-private`, `sign`, `verify` (aliases) | status/rotate hardcoded; KEM export hardcoded; DSA export simulated |
| `qv secret` | `put`, `get`, `list`, `delete` | hardcoded mock output |
| `qv init` | `-n`, `-m`, `-a`, `--storage-backend`, `--non-interactive` | mock |
| `qv status`, `version`, `audit`, `auth`, `identity`, `mount`/`unmount`, `policy` | as per `--help` | mock / metadata |
| Global | `-f/--format text|json|yaml` (must come **before** the subcommand), `-v`, `-q`, `--no-color`, `-d/--vault-dir`, `-c/--config` | |

Not present: any key-generation command, `qv encrypt`, `qv decrypt`.

## 3. Successful tests (82)

| ID | Area | Test | Notes |
|---|---|---|---|
| INV-01 | Inventory | Top-level help lists all 13 commands |  |
| INV-02 | Inventory | 'qv key --help' exits 0 |  |
| INV-03 | Inventory | 'qv secret --help' exits 0 |  |
| INV-04 | Inventory | 'qv sign --help' exits 0 |  |
| INV-05 | Inventory | 'qv verify --help' exits 0 |  |
| INV-06 | Inventory | 'qv init --help' exits 0 |  |
| INV-07 | Inventory | 'qv status --help' exits 0 |  |
| INV-08 | Inventory | 'qv audit --help' exits 0 |  |
| INV-09 | Inventory | 'qv auth --help' exits 0 |  |
| INV-10 | Inventory | 'qv identity --help' exits 0 |  |
| INV-11 | Inventory | 'qv mount --help' exits 0 |  |
| INV-12 | Inventory | 'qv policy --help' exits 0 |  |
| INV-13 | Inventory | 'qv version --help' exits 0 |  |
| INV-14 | Inventory | 'qv unmount --help' exits 0 |  |
| INV-17 | Inventory | 'qv --version' exits 0 |  |
| KEM-01 | ML-KEM-768 | 'qv key export-public' (default KEM) exits 0 |  |
| KEM-05 | ML-KEM-768 | JSON export reports algorithm ML-KEM-768 |  |
| KEM-06 | ML-KEM-768 | KEM public key can be written to a file |  |
| KEM-07 | ML-KEM-768 | 'qv key rotate -a ml-kem-768' exits 0 |  |
| KEM-08 | ML-KEM-768 | 'qv key rotate' rejects non-PQC algorithm (exit 2) |  |
| KEM-10 | ML-KEM-768 | 'qv init -a ml-kem-768 --non-interactive' exits 0 |  |
| DSA-01 | ML-DSA-65 sign | Sign inline payload (JSON) exits 0 |  |
| DSA-02 | ML-DSA-65 sign | Signature is 3309 bytes (FIPS 204 ML-DSA-65 size) |  |
| DSA-03 | ML-DSA-65 sign | JSON reports algorithm ml-dsa-65 |  |
| DSA-04 | ML-DSA-65 sign | --raw emits only the signature |  |
| DSA-05 | ML-DSA-65 sign | Signing is deterministic (same key+msg -> same sig) |  |
| DSA-06 | ML-DSA-65 sign | Sign binary file to detached .sig |  |
| DSA-07 | ML-DSA-65 sign | Sign payload from stdin |  |
| DSA-08 | ML-DSA-65 sign | Sign with exported private key file (-K) |  |
| DSA-09 | ML-DSA-65 sign | Sign empty file |  |
| DSA-10 | ML-DSA-65 sign | Sign with FIPS 204 context string |  |
| VER-01 | ML-DSA-65 verify | Valid signature verifies (exit 0) |  |
| VER-02 | ML-DSA-65 verify | Tampered message rejected (exit 6) |  |
| VER-03 | ML-DSA-65 verify | Bit-flipped signature rejected (exit 6) |  |
| VER-04 | ML-DSA-65 verify | Wrong key rejected (exit 6) |  |
| VER-05 | ML-DSA-65 verify | Context mismatch rejected (exit 6) |  |
| VER-06 | ML-DSA-65 verify | Algorithm mismatch rejected (exit 6) |  |
| VER-07 | ML-DSA-65 verify | Detached .sig auto-detected for file payload |  |
| VER-08 | ML-DSA-65 verify | Key-file sign -> public-key-file verify round trip |  |
| VER-09 | ML-DSA-65 verify | JSON verify output has verified=true |  |
| VER-10 | ML-DSA-65 verify | Truncated signature rejected (non-zero exit) |  |
| ERR-01 | Error handling | sign with no payload -> exit 2 |  |
| ERR-02 | Error handling | sign with no key -> exit 2 |  |
| ERR-03 | Error handling | verify with no signature -> exit 2 |  |
| ERR-04 | Error handling | verify with no payload -> exit 2 |  |
| ERR-05 | Error handling | verify with no key -> exit 2 |  |
| ERR-06 | Error handling | unknown command -> exit 2 |  |
| ERR-07 | Error handling | unknown option -> exit 2 |  |
| ERR-08 | Error handling | unsupported algorithm rsa-2048 -> exit 2 |  |
| ERR-09 | Error handling | key ID with shell metacharacters -> exit 2 |  |
| ERR-10 | Error handling | path traversal in --file -> exit 2 |  |
| ERR-11 | Error handling | nonexistent payload file -> exit 2 |  |
| ERR-12 | Error handling | malformed base64 signature -> exit 2 |  |
| ERR-13 | Error handling | context > 255 bytes -> exit 2 |  |
| ERR-14 | Error handling | secret put invalid path -> exit 2 |  |
| ERR-15 | Error handling | secret put invalid TTL -> exit 2 |  |
| ERR-16 | Error handling | init threshold > shares -> exit 2 |  |
| ERR-17 | Error handling | secret get missing path -> exit 2 |  |
| ERR-18 | Error handling | JSON mode returns structured error envelope |  |
| ERR-19 | Error handling | YAML mode returns structured parse error |  |
| ERR-20 | Error handling | Signature and payload both on stdin rejected |  |
| ENC-01 | Encryption | 'qv secret put' exits 0 |  |
| ENC-08 | Encryption | [library] CryptoAPI envelope round trip |  |
| ENC-09 | Encryption | [library] tampered ciphertext rejected |  |
| SEC-01 | Exposure | sign -K output (text) does not echo private key |  |
| SEC-02 | Exposure | sign -K output (json) does not echo private key |  |
| SEC-03 | Exposure | sign -K output (yaml) does not echo private key |  |
| SEC-04 | Exposure | verbose sign does not echo private key |  |
| SEC-05 | Exposure | error for corrupted private key file does not echo its contents |  |
| SEC-06 | Exposure | inline PEM passed to -K is not echoed back |  |
| SEC-07 | Exposure | 'key status' prints metadata only |  |
| SEC-11 | Exposure | 'secret put' output does not echo the secret value |  |
| SEC-12 | Exposure | 'secret get --metadata-only' omits the value |  |
| SEC-13 | Exposure | 'audit tail' contains no private-key blocks |  |
| CMD-01 | Smoke | 'qv status' exits 0 |  |
| CMD-02 | Smoke | 'qv version' exits 0 |  |
| CMD-03 | Smoke | 'qv audit verify' exits 0 |  |
| CMD-04 | Smoke | 'qv policy list' exits 0 |  |
| CMD-05 | Smoke | 'qv identity list' exits 0 |  |
| CMD-06 | Smoke | 'qv mount list' exits 0 |  |
| CMD-07 | Smoke | 'qv auth status' exits 0 |  |
| CMD-08 | Smoke | 'qv -f json status' exits 0 |  |

## 4. Failed tests (15)

| ID | Area | Test | Notes |
|---|---|---|---|
| KEM-02 | ML-KEM-768 | Exported ML-KEM-768 public key has a PEM END marker | output is a hardcoded truncated placeholder: -----BEGIN ML-KEM-768 PUBLIC KEY----- / MIIBCgKCAQEAz874... |
| KEM-03 | ML-KEM-768 | Exported ML-KEM-768 public key is 1184 bytes (FIPS 203 size) | decoded 12 bytes |
| KEM-04 | ML-KEM-768 | Different key IDs export different KEM public keys | identical output for kem-alice and kem-bob |
| KEM-09 | ML-KEM-768 | 'export-private -a ml-kem-768' exports a KEM key or errors (no silent substitution) | silently fell back to ML-DSA-65 private key |
| ENC-02 | Encryption | 'qv secret get' returns the value that was stored | returned hardcoded 'sk_live_quantum_secure_key_99812' (no persistence / no CryptoAPI call) |
| ENC-03 | Encryption | 'qv secret get' on unknown path fails (exit 4) | got exit 0, value 'sk_live_quantum_secure_key_99812' |
| ENC-04 | Encryption | 'secret put -F' reads the real file | payload_bytes=56 (file never opened) |
| ENC-05 | Encryption | 'secret put -F' with missing file fails | accepted nonexistent file |
| ENC-06 | Encryption | 'secret put' with no value source fails | stored 'default-mock-payload' |
| ENC-07 | Encryption | 'secret list' reflects stored secrets | returns fixed sample list |
| ENC-10 | Encryption | [library] fresh IV/capsule per encryption (no nonce reuse) | identical IV and KEM capsule every call -> keystream reuse |
| ENC-11 | Encryption | [library] decryption requires private material, not just the key ID | decrypt_secret succeeds from the key ID string alone |
| SEC-08 | Exposure | export-private requires authentication / unlocked vault | any caller can print any key's private key to stdout, no auth or confirmation |
| SEC-09 | Exposure | private key file written with 0600 permissions | file mode 0o644 |
| SEC-10 | Exposure | public key does not reveal what is needed to forge signatures | forged signature verified against victim.pub.pem: public key parses to key ID 'victim', and signing secret is derived from the key ID alone |

## 5. Not integrated (4)

| ID | Area | Test | Notes |
|---|---|---|---|
| INV-15 | Inventory | A key-generation subcommand exists under 'qv key' | qv key only offers status/rotate/export-public/export-private/sign/verify |
| INV-16 | Inventory | Encrypt/decrypt commands exist | no 'qv encrypt'/'qv decrypt'; CryptoAPI.encrypt_secret is library-only |
| ENC-12 | Encryption | 'qv encrypt' CLI workflow | command does not exist |
| ENC-13 | Encryption | 'qv decrypt' CLI workflow | command does not exist |

## 6. Integration issues

| # | Severity | Issue | Evidence | Suggested fix |
|---|---|---|---|---|
| I-1 | Critical | Signing secret is derived from the key ID alone, and a public key parses back to its key ID. Anyone holding a public key can forge valid signatures. | SEC-10: signature made with `-k victim` verifies against `victim.pub.pem` | Replace simulation with real ML-DSA-65 (liboqs / pqcrypto) and store private keys in the vault, never derive them from IDs |
| I-2 | Critical | Envelope decryption needs only the key ID string; no private material. | ENC-11 | Real ML-KEM-768 decapsulation with a stored secret key |
| I-3 | Critical | Envelope encryption reuses the same IV, KEM capsule and keystream for every message under a key (two-time pad). | ENC-10 | Random 96-bit nonce per message, fresh encapsulation per message, use real AES-256-GCM (`cryptography` 50.0.2 is already installed) |
| I-4 | High | `qv key export-private` prints any key's private key to stdout with no authentication, unlocked-vault check or confirmation. | SEC-08 | Require unlocked vault + explicit `--yes`/`--i-understand`, refuse to print to a TTY without `-o` |
| I-5 | High | Private key files are written world-readable (0644). | SEC-09 | Create with `os.open(..., 0o600)` |
| I-6 | High | ML-KEM-768 key generation is not exposed in the CLI; `export-public` returns a hardcoded 12-byte truncated placeholder, identical for every key ID, even though `crypto_api.export_kem_public_key` exists. | INV-15, KEM-02..04 | Add `qv key generate -a ml-kem-768`, wire `export-public` to `crypto_api.export_kem_public_key` |
| I-7 | Medium | `export-private -a ml-kem-768` silently substitutes an ML-DSA-65 key. | KEM-09 | Reject unsupported algorithms with exit 7, or export the KEM secret key |
| I-8 | High | `qv secret put/get/list` never call `CryptoAPI`: `get` always returns `sk_live_quantum_secure_key_99812` (even for unknown paths, exit 0), `put -F` never opens the file (and accepts missing files), `put` with no value stores `default-mock-payload`, `list` is a fixed sample. | ENC-02..07 | Persist envelopes under `--vault-dir`, call `CryptoAPI.encrypt_secret/decrypt_secret_verified`, return exit 4 on unknown path |
| I-9 | High | No `encrypt`/`decrypt` CLI workflow; envelope encryption is library-only. | INV-16, ENC-12/13 | Add `qv encrypt`/`qv decrypt` (file/stdin in, envelope JSON out) once I-2/I-3 are fixed |
| I-10 | Medium | C API, Rust FFI and FUSE integration claimed in earlier reports have no sources in the repository; nothing to test. | file inventory | Add those components or remove the claims from WEEK2 report |
| I-11 | Low | Global `-f` (format) collides with `-f` (payload file) inside `sign`/`verify`; `qv sign -f json` reads a file named `json`. | manual probe | Document clearly or rename the global short flag |
| I-12 | Low | No Git repository reachable from the sandbox mount (`fatal: failed to stat ...`), so no commit could be made or verified. | git status | Commit from a normal checkout |

## 7. Commands used

```bash
export PYTHONPATH=/path/to/quantumvault
pytest -q tests/                              # 328 passed, 70 subtests
python3 run_posix_signature_scenarios.py      # 78/78
python3 run_cli_e2e_verification.py           # 82 pass / 15 fail / 4 not integrated
```
