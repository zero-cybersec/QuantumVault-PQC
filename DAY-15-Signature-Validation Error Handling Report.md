# QuantumVault CLI: Signing with Key Files & Signature-Validation Error Handling Report

**Component:** QuantumVault Post-Quantum Cryptography CLI (`qv sign`, `qv verify`, `qv key`)  
**Status:** All 292 Unit Tests Passed | 63 Subtests Passed | 71/71 POSIX CLI Integration Scenarios Passed (100.0%)  
**Security Classification:** Deterministic CLI Testing Simulation (HMAC-based mockup; NIST byte-size aligned)

---

## 1. Executive Summary

This report documents the implementation and verification of **client-side key-file signing** (`--key-file` / `-K` and `--private-key` alias), private-key export (`qv key export-private`), and **rigorous signature-validation error handling** across the QuantumVault CLI toolset.

### Key Deliverables Completed:
1. **Private Key File Support in `qv sign`**:
   - Added `--key-file` / `-K` and `--private-key` flags accepting PEM strings or files.
   - Strict input validation rejecting empty files, path traversals (`..`), malformed encodings, and missing files with `QV_EXIT_INVALID_ARGS` (exit code 2).
   - Cryptographic validation rejecting tampered private keys, public-key-as-private-key substitutions, algorithm suite mismatches, and diverging `--key-id` arguments with `QV_EXIT_PQC_ALGO_ERROR` (exit code 7).
2. **Private Key Export Command (`qv key export-private`)**:
   - Export simulated PQC private keys in PEM, DER, JSON, and HEX formats aligned with standard NIST private key byte allocations (e.g., 4,032 bytes for ML-DSA-65, 4,896 bytes for ML-DSA-87, 1,281 bytes for Falcon-512, 2,305 bytes for Falcon-1024).
3. **Comprehensive Signature-Validation Error Matrix**:
   - Verified exact exit-code mapping for all error paths in `qv verify`:
     * Argument & parameter errors: code 2 (`QV_EXIT_INVALID_ARGS`)
     * Sealed vault state: code 3 (`QV_EXIT_VAULT_LOCKED`)
     * Key identifier not found in catalog: code 4 (`QV_EXIT_SECRET_NOT_FOUND`)
     * Cryptographic integrity failures (tampered payload, corrupted signature, wrong public key, context mismatch): code 6 (`QV_EXIT_INTEGRITY_FAIL`)
     * Algorithm suite and key format mismatches: code 7 (`QV_EXIT_PQC_ALGO_ERROR`)
4. **Verification Evidence**:
   - **292 unit tests** passing with 0 errors and 0 failures.
   - **63 subtests** passing across 7 post-quantum algorithms.
   - **71/71 POSIX integration scenarios** executed via subprocess and passing (100.0%).

---

## 2. PQC Key File Architecture & Size Specifications

| Algorithm Suite | NIST Standard Security Level | Simulated Private Key Size | Simulated Public Key Size | Signature Size |
| :--- | :--- | :--- | :--- | :--- |
| **ML-DSA-65** | Category 3 (AES-192 equivalent) | **4,032 bytes** | **1,952 bytes** | **3,309 bytes** |
| **ML-DSA-87** | Category 5 (AES-256 equivalent) | **4,896 bytes** | **2,592 bytes** | **4,627 bytes** |
| **Falcon-512** | Category 1 (AES-128 equivalent) | **1,281 bytes** | **897 bytes** | **690 bytes** |
| **Falcon-1024** | Category 5 (AES-256 equivalent) | **2,305 bytes** | **1,793 bytes** | **1,330 bytes** |
| **SPHINCS+-SHA2-128s** | Category 1 (State-free hash) | **64 bytes** | **32 bytes** | **7,856 bytes** |
| **SPHINCS+-SHAKE-256s** | Category 5 (State-free hash) | **128 bytes** | **64 bytes** | **29,792 bytes** |
| **Hybrid ML-DSA-65 + Ed25519** | Dual PQC + Classical Composite | **4,064 bytes** | **1,984 bytes** | **3,373 bytes** |

### PEM Private Key Structure
```
-----BEGIN ML-DSA-65 PRIVATE KEY-----
UVZTSwEB... (Base64-encoded structured private key material)
-----END ML-DSA-65 PRIVATE KEY-----
```
Binary payload starts with magic header `QVSK` (version `1`), 1-byte algorithm identifier, key ID length and bytes, SHA-256 HMAC authentication tag, followed by deterministic expanded noise vector matching NIST key size.

---

## 3. Error Handling Taxonomy & Exit Codes

| Exit Code | Constant | Trigger Conditions | Example Error Message |
| :--- | :--- | :--- | :--- |
| **0** | `QV_EXIT_SUCCESS` | Successful signature generation or verification. | `VERIFIED (Valid Cryptographic Signature)` |
| **2** | `QV_EXIT_INVALID_ARGS` | Missing key (`neither -k nor -K`), missing signature (`neither -s nor --signature-file`), missing payload (`no -d, -f, or -`), non-existent key file, path traversal (`..`), malformed base64/hex signature. | `Error [QV_EXIT_INVALID_ARGS]: Signing key file not found: '/path'` |
| **3** | `QV_EXIT_VAULT_LOCKED` | Simulated locked session or sealed vault (`QV_SIMULATE_LOCKED=1`). | `Error [QV_EXIT_VAULT_LOCKED]: Vault is sealed or session is locked.` |
| **4** | `QV_EXIT_SECRET_NOT_FOUND` | Key identifier not found in local vault catalog. | `Error [QV_EXIT_SECRET_NOT_FOUND]: Signing key 'missing-key' not found.` |
| **6** | `QV_EXIT_INTEGRITY_FAIL` | Cryptographic signature failure: altered payload, altered signature bits, wrong public key, context string mismatch, altered detached signature file. | `Error [QV_EXIT_INTEGRITY_FAIL]: Signature verification FAILED.` |
| **7** | `QV_EXIT_PQC_ALGO_ERROR` | Tampered private key file, public key passed as private key, private key algorithm mismatch against CLI `--algorithm`, conflicting `--key-id` and `--key-file`. | `Error [QV_EXIT_PQC_ALGO_ERROR]: Private key tampering detected.` |

---

## 4. Test Matrix & Execution Results

### 4.1 Unit Test Suite Execution
Command:
```bash
python3 -m unittest discover -s tests -v
```
**Results:**
- Ran **292 unit tests** in 0.533s.
- Executed **63 subtests** across all algorithm parameter variations.
- **Failures:** 0
- **Errors:** 0

### 4.2 POSIX Integration Scenarios Matrix (`run_posix_signature_scenarios.py`)
Command:
```bash
python3 run_posix_signature_scenarios.py
```
**Results:** **71/71 scenarios passed (100.0%)**

#### Breakdown by Scenario Category:
- **Section 1: Valid Signatures & Roundtrip Scenarios (1.1 - 1.13)**: 13 passed (100%)
- **Section 2: Invalid Signature Scenarios (2.1 - 2.10)**: 10 passed (100%)
- **Section 3: Corrupted Message / Payload Scenarios (3.1 - 3.9)**: 9 passed (100%)
- **Section 4: Parameter & System State Error Scenarios (4.1 - 4.11)**: 11 passed (100%)
- **Section 5: Incorrect Public Key Verification Scenarios (5.1 - 5.8)**: 8 passed (100%)
- **Section 6: Signing with Valid/Incorrect Key Files & Error Handling (6.1 - 6.20)**: 20 passed (100%)

---

## 5. Sample CLI Workflows & Output Evidence

### 5.1 Exporting Private Key and Signing with Key File
```bash
# 1. Export private key
qv key export-private alice-prod-key -a ml-dsa-65 -o alice.sk.pem

# 2. Export matching public key
qv key export-public alice-prod-key -a ml-dsa-65 -o alice.pub.pem

# 3. Sign message using private key file
qv sign -K alice.sk.pem -d "Critical financial transaction" -o tx.sig

# Output:
QuantumVault Post-Quantum Signature Generated
============================================================
  Key ID:          alice-prod-key (file: alice.sk.pem)
  Algorithm:       ML-DSA-65
  Encoding:        base64
  Context:         (none)
  Signature Size:  3309 bytes
  Output File:     tx.sig
============================================================

# 4. Verify using matching public key file
qv verify -p alice.pub.pem -d "Critical financial transaction" --signature-file tx.sig

# Output:
Signature Verification Result
============================================================
  Status:          VERIFIED (Valid Cryptographic Signature)
  Key Identifier:  alice.pub.pem
  Algorithm:       ML-DSA-65
  Context:         (none)
  Verification At: 2026-11-29T20:53:00Z
============================================================
```

### 5.2 Structured JSON Error on Incorrect / Tampered Key File
```bash
qv --format json sign -K tampered_key.sk.pem -d "payload"

# Output (Exit Code 7):
{
  "error": {
    "code": "QV_EXIT_PQC_ALGO_ERROR",
    "exit_code": 7,
    "message": "Signing key validation failed: Private key tampering detected: cryptographic tag verification failed."
  }
}
```

### 5.3 Structured JSON Error on Missing Key Arguments
```bash
qv --format json sign -d "payload without key"

# Output (Exit Code 2):
{
  "error": {
    "code": "QV_EXIT_INVALID_ARGS",
    "exit_code": 2,
    "message": "No signing key supplied. Supply key via --key-id/-k or --key-file/-K.",
    "resolution": "Try 'qv sign -k KEY_ID -d \"message\"' or 'qv sign -K /path/to/key.pem -d \"message\"'"
  }
}
```

---

## 6. Critical Security & Implementation Caveats

1. **Deterministic Test Mockup:** The implementation in `quantumvault.crypto_sign` is a **deterministic HMAC-based test harness** using `hashlib.sha512` and `hmac` with NIST-standard output lengths (ML-DSA-65 at 3,309 bytes, Falcon-512 at 690 bytes, etc.).
2. **Not Production Asymmetric Cryptography:** Neither `parse_pqc_private_key`, `generate_pqc_signature`, nor `verify_pqc_signature` run true lattice-based arithmetic (FIPS 204 ML-DSA or Falcon). They parse embedded identifier tags and check deterministic seeds to evaluate CLI parameter flow, error handling, and pipeline contracts.
3. **Do Not Deploy in Production:** This implementation is intended for CLI UX validation, integration automation, and error-handling testing. It must not be deployed for cryptographic security.

---

## 7. Summary of Changes

- `quantumvault/crypto_sign.py`: Added `PQC_PRIVATE_KEY_SIZES`, `PQC_SK_MAGIC`, `generate_pqc_private_key_bytes`, `export_pqc_private_key`, and `parse_pqc_private_key`.
- `quantumvault/commands/sign_cmd.py`: Added `--key-file` (`-K`) and `--private-key` alias; validated against missing key, path traversal, non-existent files, format corruption, tampering, algorithm mismatch, and key-id divergence; updated formatting and exit codes.
- `quantumvault/commands/verify_cmd.py`: Aligned payload extraction to require explicit positional, `--data`, `--file`, or `-` for stdin; strictly maps error exit codes.
- `quantumvault/commands/key_cmd.py`: Added `qv key export-private` CLI command supporting PEM, DER, JSON, and HEX formats.
- `tests/test_signature_commands.py`: Added unit tests `test_39` through `test_49` covering key-file signing and validation error handling (49 tests total).
- `tests/test_signature_scenarios.py`: Added scenario tests `test_scn_signkey_01` through `test_scn_signkey_08` with comprehensive error matrix (44 tests, 63 subtests total).
- `run_posix_signature_scenarios.py`: Extended test runner with Section 6 scenarios 6.1 through 6.20 (71 scenarios total, 100% passing).
