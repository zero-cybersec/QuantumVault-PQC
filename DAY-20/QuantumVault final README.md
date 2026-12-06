# QuantumVault (`qv`)

A command-line secrets vault prototype: vault initialization, identities, keys, secrets, signatures, file encryption and encrypted filesystem mounts, all driven from one CLI.

---

## Contents

1. [Features](#features)
2. [Architecture](#architecture)
3. [Installation](#installation)
4. [Quick start](#quick-start)
5. [Command reference](#command-reference)
6. [Exit codes and error output](#exit-codes-and-error-output)
7. [Project demonstration](#project-demonstration)
8. [Testing](#testing)
9. [Final verification results](#final-verification-results)
10. [Security status and limitations](#security-status-and-limitations)
11. [Project structure](#project-structure)

---

## Features

| Area | What works | Crypto behind it |
|---|---|---|
| **Vault lifecycle** | `init` (Shamir shares/threshold settings), `status`, `seal`, `unseal`, `--force` re-init | 32-byte random master key, dirs 0700, files 0600 |
| **Identities** | create, list, get, update, revoke, delete; users, services, roles, metadata, TTLs | n/a (persisted JSON) |
| **Key management** | `key generate/list/rotate/export-public/export-private`; per-mount KEKs; KEK rotation re-wraps file keys | Signing/KEM keys: simulated. Mount KEKs: real HKDF-SHA256 |
| **Signatures** | `sign` / `verify`, detached `.sig` auto-discovery, public-key files, contexts, stdin pipelines, `--raw` | **Simulated** ML-DSA / Falcon / SPHINCS+ |
| **Secrets** | `secret put/get/list/delete`, stored encrypted per path | **Simulated** ML-KEM envelope |
| **File encryption** | `encrypt` / `decrypt` any file or stdin/stdout, tamper and wrong-vault detection | **Real** AES-256-GCM, random per-file key and nonce |
| **Encrypted filesystem** | `mount enable --type fuse-vfs`, `fs write/read/ls/stat/rm/verify`, quotas, unmount/remount, `--purge` crypto-shred | **Real** AES-256-GCM per-write DEKs, encrypted index |
| **FUSE adapter** | fusepy-style operations + `fs serve` / `fs backend` host checks | Same backend as above |
| **Output** | `-f text|json|yaml` on every command, structured JSON/YAML errors | n/a |
| **Input validation** | path traversal, shell metacharacters, weak algorithms, bad TTLs/IDs rejected before execution | n/a |
| **Static/demo commands** | `policy`, `audit`, `auth` return representative sample output and do not read vault state yet | n/a |

---

## Architecture

```text
                          ┌──────────────────────────────────────────┐
   user / scripts  ──────▶│  qv  (quantumvault/cli.py, Click)        │
                          │  global flags: -f/--format, -d/--vault-dir│
                          │  structured errors + exit codes (output.py)│
                          └───────────────┬──────────────────────────┘
                                          │ validation.py (ParamTypes)
        ┌──────────────┬──────────────────┼───────────────────┬──────────────────┐
        ▼              ▼                  ▼                   ▼                  ▼
  init/status/    identity_cmd       key_cmd / sign /     secret_cmd      encrypt / decrypt
  seal/unseal     mount_cmd          verify               (envelopes)     fs_cmd (fuse-vfs)
        │              │                  │                   │                  │
        ▼              ▼                  ▼                   ▼                  ▼
  ┌────────────────────────────┐  ┌────────────────┐  ┌──────────────┐  ┌───────────────────────┐
  │ vault_store.py             │  │ crypto_sign.py │  │ crypto_api.py│  │ keymgmt.py            │
  │ vault.json, identities,    │  │ (SIMULATED     │  │ (SIMULATED   │  │ master.key → HKDF →   │
  │ mounts, keyring, secrets   │  │  ML-DSA etc.)  │  │  ML-KEM)     │  │ KEKs → AES-GCM wrap   │
  │ atomic writes, 0700/0600   │  └────────────────┘  └──────────────┘  └──────────┬────────────┘
  └────────────────────────────┘                                                   │
                                                                     ┌─────────────┴───────────┐
                                                                     ▼                         ▼
                                                           fusefs.py (EncryptedFS)   file_crypt_cmd.py
                                                           objects/*.qvf, index,     QVENC1 container
                                                           quotas, locking           (.qve files)
                                                                     │
                                                                     ▼
                                                           fuse_adapter.py ── fusepy ── kernel FUSE
                                                           (optional; needs libfuse + privileges)
```

### Key hierarchy (real crypto path)

```text
keys/master.key  (32 random bytes, 0600)
  ├─ HKDF-SHA256(salt=vault_id, info="qv-fs-kek:<kek_id>:v<n>")  → per-mount KEK
  │     └─ AES-256-GCM wraps each file's random DEK and the encrypted file index
  └─ HKDF-SHA256(salt=vault_id, info="qv-fs-kek:qv-file-kek:v1") → file-encryption KEK
        └─ AES-256-GCM wraps the random DEK stored in each .qve header
```

### On-disk vault layout (`--vault-dir`, default `~/.quantumvault`, or `$QV_VAULT_DIR`)

```text
vault/
├── vault.json            # vault id, algorithm, shares/threshold, sealed flag
├── identities.json, mounts.json
├── keys/master.key       # 32-byte master key (0600)
├── keys/root.secret      # root secret for the simulated KEM/signature layer (0600)
├── keys/<hash>.json      # keyring records (signing/KEM keys, mount KEKs)
├── data/<hash>.json      # encrypted secret records (one per secret path)
└── data/fs/<fs_id>/      # encrypted fuse-vfs backing store (objects/*.qvf + encrypted index)
```

### `.qve` file format (`qv encrypt`)

```text
"QVENC1\n" + <header JSON line> + "\n" + nonce(12) ‖ AES-256-GCM(DEK, plaintext, AAD = header line)
header: format, alg, vault_id, kek_version, wrapped_dek (base64), size, created_at
```
The header is authenticated, so editing it or the ciphertext fails decryption with exit 6. A `.qve` file only decrypts with the vault that created it.

---

## Installation

### Requirements

| Dependency | Version | Required? | Purpose |
|---|---|---|---|
| Python | 3.9+ (tested on 3.13) | yes | runtime |
| `click` | ≥ 8.0 | yes | CLI framework |
| `cryptography` | ≥ 41.0 | yes | AES-256-GCM, HKDF-SHA256 |
| `pytest` | ≥ 7.0 | for tests | test runner (`[test]` extra) |
| `fusepy` + libfuse2 | ≥ 3.0.1 | optional | real kernel mounts (`[fuse]` extra) |
| Linux/macOS shell, `cmp`, `stat`, `xxd` | any | for scripts | demo and E2E scripts |

### Install

```bash
git clone <your-repo-url> quantumvault && cd quantumvault
python -m venv .venv && source .venv/bin/activate      # Windows: .venv\Scripts\activate
pip install -e ".[test]"                                # CLI + test tools
# optional, for real kernel FUSE mounts on Linux:
#   sudo apt-get install libfuse2 fuse   &&   pip install -e ".[fuse]"
qv --version
```

### Run without installing

```bash
pip install click cryptography pytest
export PYTHONPATH="$PWD"
python -m quantumvault.cli --help
```

### Choosing where the vault lives

```bash
qv --vault-dir ./myvault status          # per command (-d is the short form)
export QV_VAULT_DIR=./myvault            # for the whole shell session
```
Global options (`-f/--format`, `-d/--vault-dir`) must come **before** the subcommand: `qv -f json sign …`. After `sign`/`verify`, `-f` means `--file`.

---

## Quick start

```bash
export QV_VAULT_DIR=/tmp/qv-demo

qv init --shares 5 --threshold 3 --algorithm ml-kem-768
qv status

qv identity create alice-dev --type user --role developer
qv key generate app-signer -a ml-dsa-65

# signatures (simulated ML-DSA)
echo "release v1" > release.txt
qv sign -k app-signer -f release.txt -o release.txt.sig
qv verify -k app-signer -f release.txt                 # finds release.txt.sig automatically

# file encryption (real AES-256-GCM)
qv encrypt release.txt                                 # → release.txt.qve (0600)
qv decrypt release.txt.qve -o release.copy.txt

# encrypted filesystem
qv mount enable fs/secure/ --type fuse-vfs --quota 10M
qv fs write fs/secure/ docs/plan.txt -i release.txt
qv fs ls fs/secure/
qv fs read fs/secure/ docs/plan.txt
qv unmount fs/secure/                                  # data kept; add --purge to crypto-shred

qv seal && qv unseal
```

---

## Command reference

Run `qv <command> --help` for every option.

| Command | Purpose | Example |
|---|---|---|
| `init` | Create a vault | `qv init -n 5 -m 3 -a ml-kem-768` |
| `status` | Health, seal state, crypto config | `qv -f json status` |
| `seal` / `unseal` | Lock / unlock the vault | `qv seal` |
| `identity create/list/get/update/revoke/delete` | Manage identities | `qv identity create ci-runner --type service --role deployer` |
| `key generate/list` | Create and list keys | `qv key generate app-kem -a ml-kem-768` |
| `key export-public/export-private` | Export PEM keys (private files written 0600) | `qv key export-public app-signer -a ml-dsa-65 -o pub.pem` |
| `key rotate` | Rotate a key or mount KEK | `qv key rotate --key-id <kek_id>` |
| `sign` | Sign data, a file or stdin | `qv sign -k app-signer -f file -o file.sig` · `qv sign -K priv.pem -d text --raw` |
| `verify` | Verify a signature | `qv verify -p pub.pem -f file --signature-file file.sig` |
| `secret put/get/list/delete` | Store secrets | `qv secret put app/db/password --value …` |
| `encrypt` / `decrypt` | Encrypt files with a vault key | `qv encrypt a.pdf` · `qv decrypt a.pdf.qve -o a.pdf` · `cat x \| qv encrypt - -o -` |
| `mount enable/list/tune` | Mount engines and `fuse-vfs` volumes | `qv mount enable fs/secure/ --type fuse-vfs --quota 10M` |
| `unmount` | Detach (keep data) or `--purge` | `qv unmount fs/secure/ --purge` |
| `fs write/read/ls/stat/rm/verify` | Encrypted file I/O on a mount | `qv fs verify fs/secure/` |
| `fs backend` / `fs serve` | Check host FUSE support / mount via kernel | `qv fs serve fs/secure/ ./mnt` |
| `policy`, `audit`, `auth` | Sample output only (not wired to vault state) | `qv policy list` |
| `version` / `--version` | Build info | `qv -f json --version` |

---

## Exit codes and error output

| Code | Name | Typical cause |
|---|---|---|
| 0 | `QV_EXIT_SUCCESS` | OK |
| 1 | `QV_EXIT_GENERAL_ERROR` | quota exceeded, host cannot mount FUSE |
| 2 | `QV_EXIT_INVALID_ARGS` | unknown command, missing/invalid argument, path traversal, duplicate, output exists |
| 3 | `QV_EXIT_VAULT_LOCKED` | vault sealed or not initialized |
| 4 | `QV_EXIT_SECRET_NOT_FOUND` | unknown identity, key, secret, file or mount |
| 5 | `QV_EXIT_ACCESS_DENIED` | policy denial |
| 6 | `QV_EXIT_INTEGRITY_FAIL` | bad signature, tampered ciphertext, wrong vault, wrong key |
| 7 | `QV_EXIT_PQC_ALGO_ERROR` | unsupported or mismatched algorithm |

With `-f json` or `-f yaml`, errors (including Click parse errors) are structured:

```json
{"error": {"code": "QV_EXIT_INTEGRITY_FAIL", "exit_code": 6,
           "message": "File was encrypted by a different vault.",
           "resolution": "Decrypt with the vault that produced it (--vault-dir)."}}
```

CLI output never prints the master key, mount KEKs, file DEKs or private key material; private keys only leave the vault via `key export-private -o FILE` (0600).

---

## Project demonstration

`scripts/final_demo.sh` is a narrated, self-checking walkthrough of the whole product in a throwaway vault. It runs 54 checks across nine sections:

0. Build info · 1. Vault initialization · 2. Identities and keys · 3. Signing and verification (incl. tampered file) · 4. Secrets · 5. File encryption · 6. Encrypted filesystem mount and I/O · 7. Seal, KEK rotation, tamper detection · 8. Error handling · 9. Unmount, remount, purge

```bash
bash scripts/final_demo.sh            # straight through, ends with "DEMO RESULT: 54 passed, 0 failed"
PAUSE=1 bash scripts/final_demo.sh    # pauses between sections for a live presentation
```
A recorded run is in `FINAL_DEMO_OUTPUT.txt`.

---

## Testing

```bash
bash scripts/run_final_tests.sh       # every layer below + summary
```

| Layer | Command | Checks |
|---|---|---|
| Unit + integration | `python -m pytest -q` | 399 tests, 70 subtests |
| Full CLI ↔ key mgmt ↔ encrypted FS workflow | `bash scripts/run_full_e2e.sh` | 57 |
| Vault persistence workflow | `bash scripts/run_vault_e2e.sh` | 49 |
| POSIX signature matrix | `python run_posix_signature_scenarios.py` | 78 |
| CLI functionality audit | `python run_cli_e2e_verification.py` (writes `cli_e2e_results.json`) | 101 |
| Demo | `bash scripts/final_demo.sh` | 54 |

Single suites: `python -m pytest tests/test_file_encryption.py -v`, `python -m pytest tests/test_fs_integration.py -v`, etc.

---

## Final verification results

Run on 2026-12-06, Python 3.13, Linux sandbox; full log in `FINAL_TEST_OUTPUT.txt`.

| Area | Result |
|---|---|
| pytest | **399 passed**, 70 subtests passed |
| Full E2E workflow | **57 / 57** |
| Vault E2E workflow | **49 / 49** |
| POSIX signature matrix | **78 / 78** |
| CLI functionality audit | **98 pass, 3 fail, 0 not integrated** (of 101) |
| Final demo | **54 / 54** |
| Clean install (`pip install ".[test]"` into a fresh venv) | `qv` entry point works, encrypt/decrypt round-trip OK |

The three audit failures are known design limits of the **simulated** crypto layer, not CLI bugs:

| ID | Finding |
|---|---|
| ENC-10 | `CryptoAPI.encrypt_secret` reuses the same IV/capsule (deterministic simulation) |
| ENC-11 | `CryptoAPI.decrypt_secret` works from the key ID alone |
| SEC-10 | A signature can be forged from the key ID embedded in a public key |

They go away when the simulation is replaced by a real PQC library. One early audit run in this session showed a fourth, transient failure that did not reproduce in any of the 10+ later runs.

---

## Security status and limitations

**Real (classical) crypto:** AES-256-GCM and HKDF-SHA256 via `cryptography`, random 256-bit DEKs and 96-bit nonces from `os.urandom`, for `qv encrypt/decrypt` and `fuse-vfs` mounts.

**Simulated:** `crypto_api.py` and `crypto_sign.py` produce deterministic HMAC-based keys, capsules and signatures sized like ML-KEM / ML-DSA / Falcon / SPHINCS+. They exist to exercise CLI flows, formats and exit codes. They provide no security. The `--version` engine string and commit hash are static metadata.

**Other limits:**
- Master key stored unwrapped; seal/unseal is a CLI flag, recovery shards are labels and `unseal` does not check them.
- Kernel FUSE mount not verified (needs libfuse2, `fusepy` and `CAP_SYS_ADMIN`/fuse group). The FUSE adapter buffers whole files in memory.
- KEK rotation is not crash-atomic.
- `policy`, `audit`, `auth` are not connected to vault state.
- No secret version history.

**Before any real use:** bind `crypto_api` to an audited FIPS 203/204 library (e.g. liboqs), wrap the master key with a passphrase/HSM and real Shamir shares, add crash-safe rotation, wire policy/audit/auth to the store, and get an external review.

---

## Project structure

```text
quantumvault/
├── pyproject.toml / setup.py           # packaging; deps: click, cryptography; extras: [test], [fuse]
├── README.md
├── quantumvault/
│   ├── cli.py                          # root Click group, global flags, structured errors
│   ├── constants.py                    # exit codes, defaults
│   ├── exceptions.py                   # domain errors → exit codes
│   ├── output.py                       # text / JSON / YAML rendering
│   ├── validation.py                   # input validation ParamTypes
│   ├── vault_store.py                  # persistent vault state (atomic, 0700/0600)
│   ├── keymgmt.py                      # master key, HKDF KEKs, AES-GCM wrapping   [real crypto]
│   ├── fusefs.py                       # encrypted filesystem backend               [real crypto]
│   ├── fuse_adapter.py                 # fusepy operations + host checks
│   ├── crypto_api.py                   # KEM/envelope/sign façade                   [SIMULATED]
│   ├── crypto_sign.py                  # signature engine                           [SIMULATED]
│   ├── version.py
│   └── commands/
│       ├── init_cmd.py  status_cmd.py  identity_cmd.py  key_cmd.py  mount_cmd.py
│       ├── secret_cmd.py  sign_cmd.py  verify_cmd.py  fs_cmd.py  file_crypt_cmd.py
│       └── policy_cmd.py  audit_cmd.py  auth_cmd.py  version_cmd.py
├── scripts/
│   ├── final_demo.sh                   # narrated 54-check product demo
│   ├── run_final_tests.sh              # runs every test layer
│   ├── run_full_e2e.sh                 # 57-check CLI/FS/key-mgmt workflow
│   └── run_vault_e2e.sh                # 49-check vault persistence workflow
├── run_cli_e2e_verification.py         # 101-check CLI audit → cli_e2e_results.json
├── run_posix_signature_scenarios.py    # 78-scenario signature matrix
└── tests/                              # 15 pytest modules, 399 tests
    ├── test_file_encryption.py (17)  test_fs_integration.py (48)  test_e2e_vault_integration.py (6)
    ├── test_e2e_signing_workflow.py (7)  test_signature_commands.py (49)  test_signature_scenarios.py (44)
    ├── test_crypto_api.py (19)  test_error_handling.py (13)  test_argument_parsing.py (48)
    ├── test_identity_create.py (35)  test_identity_commands.py (20)  test_mount_commands.py (17)
    └── test_validation.py (61)  test_vault_commands.py (9)  test_cli_basic.py (6)
```

Earlier reports (`WEEK2_INTEGRATION_REPORT.md`, `CLI_FUSE_KEYMGMT_E2E_REPORT.md`, `E2E_TEST_CASES.md`, etc.) remain in the repo root as history.

License: Apache-2.0.
