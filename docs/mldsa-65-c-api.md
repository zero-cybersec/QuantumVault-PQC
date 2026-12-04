# ML-DSA-65 Reusable C API

## Overview
Implemented reusable ML-DSA-65 digital signature functions
using liboqs 0.16.0.

## API Functions
- qv_mldsa65_keypair()
- qv_mldsa65_sign()
- qv_mldsa65_verify()

## Parameter Sizes
- Public key: 1952 bytes
- Secret key: 4032 bytes
- Signature: 3309 bytes

## Functional Testing
- Keypair generation
- Signature generation
- Valid signature verification
- Modified message rejection

## Invalid Input Testing
- NULL pointer validation
- Insufficient buffer capacity
- Invalid secret key length
- Invalid signature length
- Invalid public key length

## Integration
ML-DSA-65 successfully integrated with:
- AES-256-GCM
- ML-KEM-768

Shared library:
`/tmp/libquantumvault_crypto.so`

All 8 expected API symbols verified using nm.

## Signature Integrity Testing

Additional ML-DSA-65 signature integrity tests:

- Valid signature accepted
- Modified message rejected
- Modified signature rejected

### Test Coverage

The verification API was tested against:
- Original valid signature
- Signature generated for original message
- Modified message
- Tampered signature (first byte modified)

Result:
- All signature integrity tests passed.
- Modified signatures were rejected.
- No test failures reported.

## Wrong Public Key Verification Testing

Additional ML-DSA-65 verification test:

- Generated a second independent ML-DSA-65 keypair.
- Verified the original signature using the unrelated public key.
- Confirmed that verification with the wrong public key fails.

### Test Results

- Second keypair generation: PASS
- Wrong public key rejection: PASS
- Modified message rejection: PASS
- Modified signature rejection: PASS

Result:
All wrong-key verification tests passed.
No test failures reported.

## Wrong Secret Key Testing

Additional ML-DSA-65 signing and verification tests:

- Generated an independent ML-DSA-65 keypair.
- Generated a signature using the second secret key.
- Confirmed that the signature fails with the original public key.
- Confirmed that the signature succeeds with its matching public key.

### Test Results

- Wrong secret key signature generation: PASS
- Original public key rejection: PASS
- Matching public key verification: PASS

Result:
All wrong-secret-key validation tests passed.
No test failures reported.

## Secure Memory Cleanup

Additional ML-DSA-65 secure memory handling improvements:

- Implemented a centralized cleanup path in the ML-DSA-65 API test.
- Replaced direct failure returns with `goto cleanup`.
- Used `OQS_MEM_cleanse()` to securely clear secret-key buffers.
- Ensured secret-key cleanup on both success and failure paths.

### Test Results

- Centralized cleanup implementation: PASS
- Secret-key memory cleansing: PASS
- Failure-path cleanup handling: PASS
- ML-DSA API tests: PASS

Result:
Secure memory cleanup handling was improved successfully.
All ML-DSA API tests passed.

## Secure Memory Protection

- Added `mlock()` to lock both ML-DSA-65 secret-key buffers in memory.
- Added lock-state tracking for safe cleanup.
- Used `OQS_MEM_cleanse()` and `explicit_bzero()` to clear secret-key buffers.
- Added `munlock()` to release successfully locked memory.
- Ensured cleanup runs on both success and failure paths.

### Test Results

- `mlock()` / `munlock()` support: PASS
- `explicit_bzero()` support: PASS
- Both secret-key buffers locked: PASS
- ML-DSA API regression tests: PASS

Result: ML-DSA-65 secure memory protection improvements completed successfully.

## Crypto Regression Testing

- ML-DSA-65 functional and invalid-input tests: PASS
- ML-KEM-768 keypair, encapsulation and decapsulation: PASS
- AES-256-GCM encryption and decryption: PASS
- HKDF-SHA256 key derivation: PASS
- Modified ciphertext and authentication tag rejection: PASS
- Combined crypto shared library built successfully.
- All 8 expected AES-GCM, ML-KEM and ML-DSA API symbols exported.

Result: All executed crypto regression tests passed.
