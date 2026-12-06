# QuantumVault-PQC – Key Management Security Review

## 1. Overview

This document reviews cryptographic key storage, retrieval, memory protection, and cleanup in the QuantumVault-PQC project.

## 2. Secret-Key Handling

- ML-KEM-768 secret-key buffers use Rust's `Zeroizing<Vec<u8>>`.
- ML-DSA signature private keys use `Zeroizing<Vec<u8>>`.
- The key-management service also uses `Zeroizing` for secret-key data.
- Secret keys should never be printed in terminal output or application logs.
- Unnecessary copies of secret-key material should be avoided.

## 3. Secure Storage and Retrieval

- Secret keys are encrypted before being stored in files.
- XChaCha20-Poly1305 is used for authenticated encryption.
- Random nonces are generated using the operating system random number generator.
- Stored files are restricted to owner-only permissions on Linux.
- Retrieved key material is decrypted before use.
- Encrypted key files can be deleted through the storage deletion function.

## 4. Memory Cleanup

- Rust `Zeroizing` is used to clear sensitive buffers when they are dropped.
- The `clear_secret_key` function uses `zeroize()` for explicit cleanup.
- The C cryptographic bridge uses `OQS_MEM_cleanse()` after ML-KEM key generation.
- Cleanup behaviour should be checked on both successful and failed operations.

## 5. Memory Protection Review

The project documentation identifies `mlock()` as a memory-protection requirement.

Current source-code review did not identify an implementation of `mlock()` or `munlock()` in the inspected project files.

Memory locking and unlocking therefore remain items for further implementation and testing.

## 6. Key Lifecycle

1. Generate the cryptographic key pair.
2. Keep secret-key material in protected memory buffers.
3. Encrypt secret keys before persistent storage.
4. Apply restricted file permissions.
5. Retrieve encrypted key material when required.
6. Decrypt the key before cryptographic operations.
7. Use the key only for its intended operation.
8. Clear temporary secret-key buffers after use.
9. Delete stored key files when they are no longer required.

## 7. Security Findings

| Area | Review finding |
|---|---|
| Secret-key buffers | `Zeroizing` is used |
| Persistent storage | Authenticated encryption implemented |
| File permissions | Owner-only permissions configured |
| Memory cleanup | `zeroize()` and `OQS_MEM_cleanse()` found |
| Memory locking | `mlock()` / `munlock()` not found in inspected source |
| Shared-secret handling | Further integration verification required |
| Error-path cleanup | Requires additional testing |
| Secret logging | No print/log matches found in the inspected key-management source |

## 8. Recommendations

- Implement and test memory locking for sensitive buffers where appropriate.
- Ensure memory is unlocked on every success and failure path.
- Verify shared-secret cleanup after ML-KEM decapsulation.
- Test cleanup behaviour for failed cryptographic operations.
- Avoid unnecessary copies of secret-key material.
- Protect encryption keys using a dedicated key-management mechanism.
- Review key rotation and revocation requirements.

## 9. Conclusion

The project includes encrypted secret-key storage, restricted file permissions, and memory-cleansing mechanisms.

Further work is required to verify memory locking, shared-secret handling, and cleanup across all error paths.

This review records the current implementation findings and the remaining security recommendations.

