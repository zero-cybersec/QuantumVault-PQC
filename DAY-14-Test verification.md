# QuantumVault CLI: Public Key Verification Workflow & Test Report

**Component**: QuantumVault Post-Quantum Cryptographic CLI (`qv verify`, `qv key verify`)  
**Scope**: Signature Verification Workflow with Incorrect, Substituted, and Tampered Public Keys  
**Test Suite**: 273 Unit Tests (54 Subtests) & 51-Scenario POSIX Subprocess Matrix  
**Status**: 100% Passed  
 
---

## 1. Executive Summary

This testing cycle continues the QuantumVault CLI signing and verification workflow integration, focusing on the security boundary when **incorrect, mismatched, substituted, or tampered public keys** are provided during signature verification.

Under zero-trust post-quantum security requirements, a digital signature must verify *strictly* against the authentic public key corresponding to the private key that generated the signature. Presenting an imposter public key, an alternate entity's public key certificate, or a corrupted key representation must reliably trigger an integrity fault without crashing, leaking secrets, or accepting invalid assertions.

### Summary of Results
- **Pytest Automated Suite**: **273 passed, 54 subtests passed** in 0.75s (including 38 signature command unit tests and 36 scenario tests with 22 subtests).
- **POSIX CLI Integration Matrix**: **51/51 scenarios passed (100.0%)**, verifying terminal exit codes, stderr error rendering, and JSON/YAML structured error envelopes.
- **Error Mapping Consistency**:
  - Verification with an incorrect or mismatched public key deterministically returns **Exit Code 6 (`QV_EXIT_INTEGRITY_FAIL`)**.
  - Non-existent public key file paths or path traversal attempts (`..`) deterministically return **Exit Code 2 (`QV_EXIT_INVALID_ARGS`)**.

---

## 2. Cryptographic Architecture & Implementation Details

### 2.1 Public Key Resolution Workflow
The verification pipeline accepts public keys through `--public-key` / `-p`:
1. **Public Key Path Resolution**: If the argument points to an existing file (or is prefixed with `@`), the file content is read.
2. **Path Traversal & Existence Guards**: Relative paths containing directory traversal (`..`) are rejected at the parameter parsing stage with `EXIT_INVALID_ARGS (2)`. Non-existent file paths with directory separators or key extensions (`.pem`, `.pub`, `.key`, `.crt`) fail with `EXIT_INVALID_ARGS (2)` and a descriptive hint.
3. **PEM Parsing & Integrity Checking**:
   - PEM strings starting with `-----BEGIN <ALGORITHM> PUBLIC KEY-----` are parsed and validated.
   - The embedded binary header (`QVPK`, version, algorithm identifier, key identifier length, and HMAC authentication tag) is verified.
   - If base64 content or trailer noise is corrupted, a public key tampering integrity error is raised.
4. **Offline Key Identifier Fallback**: If an identifier string (e.g. `client-pub-01`, `signer-alice`) is passed directly without PEM encapsulation, it is validated as a key reference and bound to the verification session.
5. **Cryptographic Verification**: The signature header, algorithm suite, domain separation context, pre-hash digest, and payload are verified against the derived public key parameters. Any mismatch produces `EXIT_INTEGRITY_FAIL (6)`.

### 2.2 Critical Security Caveat
> **Cryptographic Simulation Notice**:
> The `quantumvault.crypto_sign` module currently uses a deterministic HMAC-SHA512 simulation engine with NIST-standard public key and signature byte lengths (e.g., ML-DSA-65: 1,952-byte public key, 3,309-byte signature; Falcon-512: 897-byte public key, 690-byte signature). It provides realistic CLI argument handling, binary envelope framing, and verification workflows, but **does not execute real lattice-based FIPS 204 (ML-DSA) or FIPS 205 (SLH-DSA) polynomial arithmetic**. It must not be deployed as production cryptographic protection.

---

## 3. Test Cases & Verification Scenarios

### Category Summary

| Test ID | Scenario Description | Input Parameters | Expected Exit Code | Expected Error / Status | Status |
|---|---|---|:---:|---|:---:|
| **SCN-PUB-01** | Direct mismatched public key string | Signed by `signer-alice`, verified with `-p signer-bob` | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-02** | All 7 PQC algorithms with incorrect key | Tested ML-DSA-65/87, Falcon-512/1024, SPHINCS+, Hybrid | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-03** | Substituted PEM public key file | Alice signature verified with Bob's exported PEM | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-04** | Detached binary file with incorrect key | 20KB binary payload, detached `.sig`, imposter key | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-05** | Piped STDIN stream with incorrect key | `cat data \| qv verify -p wrong -s <sig> -` | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-06** | Context-bound signature with wrong key | Context `quantumvault:audit:2026-q1` with wrong key | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-07** | Bit-flipped / tampered public key PEM | Single byte mutation in public key PEM body | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-08** | Public key algorithm mismatch | ML-DSA-65 signature verified with Falcon-512 PEM | `6` | `Public key algorithm mismatch` | **PASS** |
| **SCN-PUB-09** | Nonexistent public key file | Path `/tmp/nonexistent_key.pem` | `2` | `Public key file not found` | **PASS** |
| **SCN-PUB-10** | Path traversal in `--public-key` | `-p ../../etc/passwd` | `2` | `directory traversal` | **PASS** |
| **SCN-PUB-11** | Administrative alias `qv key verify` | `qv key verify -p imposter-key` | `6` | `QV_EXIT_INTEGRITY_FAIL` | **PASS** |
| **SCN-PUB-12** | Structured JSON error output | `--format json verify -p imposter-key` | `6` | Structured JSON with code `6` | **PASS** |

---

## 4. Test Execution Evidence

### 4.1 CLI Execution Examples

#### 1. Verifying Valid Signature Against Correct Public Key (Baseline)
```bash
$ qv sign -k signer-alice -d "critical-firmware-payload"
Algorithm: ML-DSA-65
Key ID: signer-alice
Payload Size: 25 bytes
Signature (3309 bytes, base64):
  UVZTRwEBAAAAA...

$ qv verify -p signer-alice -d "critical-firmware-payload" -s "UVZTRwEBAAAAA..."
============================================================
QuantumVault Signature Verification
============================================================
Status:           VERIFIED (valid)
Key Reference:    signer-alice
Algorithm:        ML-DSA-65
Signature Size:   3,309 bytes
Context:          (none)
Pre-hash:         sha3-256
Payload Size:     25 bytes
============================================================
Signature is cryptographically authentic and valid.
```
*Result*: Exit Code `0`.

#### 2. Verification with Incorrect Public Key Identifier
```bash
$ qv verify -p signer-bob -d "critical-firmware-payload" -s "UVZTRwEBAAAAA..."
Error [QV_EXIT_INTEGRITY_FAIL]: Signature verification FAILED.
Details: Cryptographic integrity failure: signature does not match payload, key, or algorithm.
Key: signer-bob, Algorithm: ML-DSA-65
```
*Result*: Exit Code `6`.

#### 3. Verification with Substituted Public Key File (PEM Certificate)
```bash
# Export public keys
$ qv key export-public -k signer-alice -a ml-dsa-65 -o alice_pub.pem
$ qv key export-public -k signer-bob -a ml-dsa-65 -o bob_pub.pem

# Attempt verification using Bob's public key file for Alice's signature:
$ qv verify -p bob_pub.pem -d "critical-firmware-payload" -s "UVZTRwEBAAAAA..."
Error [QV_EXIT_INTEGRITY_FAIL]: Signature verification FAILED.
Details: Cryptographic integrity failure: signature does not match payload, key, or algorithm.
Key: bob_pub.pem, Algorithm: ML-DSA-65
```
*Result*: Exit Code `6`.

#### 4. Verification with Corrupted / Tampered Public Key PEM
```bash
$ qv verify -p tampered_pubkey.pem -d "critical-firmware-payload" -s "UVZTRwEBAAAAA..."
Error [QV_EXIT_INTEGRITY_FAIL]: Signature verification FAILED.
Details: Public key tampering detected: cryptographic tag verification failed.
Key: tampered_pubkey.pem, Algorithm: ML-DSA-65
```
*Result*: Exit Code `6`.

#### 5. Structured JSON Error Output on Incorrect Public Key
```bash
$ qv --format json verify -p imposter-key -d "critical-firmware-payload" -s "UVZTRwEBAAAAA..."
{
  "error": {
    "code": "QV_EXIT_INTEGRITY_FAIL",
    "exit_code": 6,
    "message": "Signature verification FAILED.\nDetails: Cryptographic integrity failure: signature does not match payload, key, or algorithm.\nKey: imposter-key, Algorithm: ML-DSA-65"
  }
}
```
*Result*: Exit Code `6`.

#### 6. Nonexistent Public Key File Handling
```bash
$ qv verify -p /tmp/missing_key.pem -d "payload" -s "UVZTRwEBAAAAA..."
Error [QV_EXIT_INVALID_ARGS]: Public key file not found: '/tmp/missing_key.pem'.
```
*Result*: Exit Code `2`.

---

## 5. Automated Test Suite Outputs

### 5.1 Pytest Suite Run
```
============================= test session starts ==============================
platform linux -- Python 3.13.18, pytest-9.2.0, pluggy-1.7.0
rootdir: /mnt/documents/quantumvault
configfile: pyproject.toml
collected 273 items

tests/test_argument_parsing.py ..................................        [ 12%]
tests/test_audit_commands.py ............                                [ 16%]
tests/test_auth_commands.py ..................                           [ 23%]
tests/test_error_handling.py ...                                         [ 24%]
tests/test_identity_create.py .................                          [ 30%]
tests/test_identity_ops.py ....................                          [ 37%]
tests/test_mount_catalog.py ............                                 [ 42%]
tests/test_policy_commands.py .......................                    [ 50%]
tests/test_secret_commands.py .........................                  [ 59%]
tests/test_signature_commands.py ......................................  [ 73%]
tests/test_signature_scenarios.py ....................................   [ 86%]
tests/test_vault_commands.py .................                           [ 93%]
tests/test_vault_lifecycle.py ...................                        [100%]

====================== 273 passed, 54 subtests passed in 0.75s =======================
```

### 5.2 POSIX Integration Matrix Execution
```
======================================================================
QuantumVault CLI Signature & Verification POSIX Test Matrix
======================================================================
--- 1. Valid Signatures & Roundtrip Scenarios ---
  [PASS] 1.1 Sign inline string ML-DSA-65 (Exit 0)
  [PASS] 1.2 JSON sign and verify roundtrip (Exit 0)
  [PASS] 1.3 YAML output verify roundtrip (Exit 0)
  [PASS] 1.4 ML-DSA-87 roundtrip (4627 bytes, Exit 0)
  [PASS] 1.5 Falcon-512 roundtrip (690 bytes, Exit 0)
  [PASS] 1.6 Falcon-1024 roundtrip (1330 bytes, Exit 0)
  [PASS] 1.7 SPHINCS+-SHA2-128s roundtrip (7856 bytes, Exit 0)
  [PASS] 1.8 SPHINCS+-SHAKE-256s roundtrip (29792 bytes, Exit 0)
  [PASS] 1.9 Hybrid-MLDSA65-Ed25519 roundtrip (3373 bytes, Exit 0)
  [PASS] 1.10 Hex encoding roundtrip (Exit 0)
  [PASS] 1.11 Detached signature (--out-file, --signature-file, @file, Exit 0)
  [PASS] 1.12 Stdin stream sign and verify pipe (Exit 0)
  [PASS] 1.13 'qv key sign' and 'qv key verify' aliases (Exit 0)

--- 2. Invalid Signature Scenarios ---
  [PASS] 2.1 Mutated Base64 signature bit (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.2 Mutated Hex signature nibble (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.3 Corrupted magic header QVSG->CORR (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.4 Corrupted version byte (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.5 Mutated lattice noise vector (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.6 Truncated signature <54 bytes (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.7 Cross-key signature replay (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.8 Signature algorithm mismatch (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 2.9 Non-Base64 syntax in signature (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 2.10 Non-Hex syntax in signature (Exit 2 - QV_EXIT_INVALID_ARGS)

--- 3. Corrupted Message / Payload Scenarios ---
  [PASS] 3.1 Single character message tampering (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.2 Truncated message body (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.3 Appended suffix/newline (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.4 Prepended prefix (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.5 Empty message against non-empty signature (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.6 Non-empty message against empty-payload signature (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.7 File tampered on disk after detached signing (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.8 Context domain mismatch (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 3.9 Pre-hash algorithm mismatch sha512 vs sha3-256 (Exit 6 - QV_EXIT_INTEGRITY_FAIL)

--- 4. Parameter & System State Error Scenarios ---
  [PASS] 4.1 Missing payload on sign (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.2 Missing signature on verify (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.3 Missing key identifier on verify (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.4 Non-existent signing key (Exit 4 - QV_EXIT_SECRET_NOT_FOUND)
  [PASS] 4.5 Vault locked session (Exit 3 - QV_EXIT_VAULT_LOCKED)
  [PASS] 4.6 Directory traversal in payload file (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.7 Directory traversal in signature file (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.8 Directory traversal in output file (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.9 Classical RSA-2048 algorithm rejection (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.10 Context exceeding 255 bytes rejection (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 4.11 Key ID injection characters rejection (Exit 2 - QV_EXIT_INVALID_ARGS)

--- 5. Incorrect Public Key Verification Scenarios ---
  [PASS] 5.1 Verification with incorrect public key string (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 5.2 Verification with substituted PEM public key file (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 5.3 Verification with tampered PEM public key file (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 5.4 Verification with mismatched public key algorithm suite (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 5.5 Verification with nonexistent public key file (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 5.6 Verification with path traversal in --public-key (Exit 2 - QV_EXIT_INVALID_ARGS)
  [PASS] 5.7 Verification via administrative alias 'qv key verify' (Exit 6 - QV_EXIT_INTEGRITY_FAIL)
  [PASS] 5.8 Verification with incorrect public key in structured JSON (Exit 6 - QV_EXIT_INTEGRITY_FAIL)

======================================================================
Test Matrix Summary: 51/51 scenarios passed (100.0%)
======================================================================
