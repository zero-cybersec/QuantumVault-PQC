cat > docs/ml_dsa_key_management.md <<'EOF'
# ML-DSA-65 Key Management Design

## Overview
The Key Management module will manage public and private keys used for ML-DSA-65 digital signatures.

## Key Handling
- Public keys can be retrieved and shared for signature verification.
- Private keys must be stored securely and accessed only by authorized operations.
- Private key data must never be printed in logs.
- Each key pair will have a unique key ID.
- Key metadata will include the key ID, algorithm, creation time, and key type.

## Key Storage
- Public key metadata will be stored using the existing KeyStorage module.
- Private keys must be protected from unauthorized access.
- Secure persistent storage for private keys will be handled in a future integration.

## Key Management Interface
The module should support:
- Store a generated ML-DSA-65 key pair.
- Retrieve a public key using its key ID.
- Retrieve a private key securely for signing.
- Delete a key pair using its key ID.
- Return an error when a key ID is missing or invalid.

## Key Lifecycle
1. Generate an ML-DSA-65 key pair.
2. Assign a unique key ID.
3. Store the public and private key data securely.
4. Retrieve the private key for signing.
5. Retrieve the public key for verification.
6. Delete the key pair when it is no longer required.

## Error Handling
The module should handle missing keys, duplicate key IDs, invalid key data, and storage errors.

## Conclusion
This design provides the required key management structure for ML-DSA-65 digital signatures in QuantumVault-PQC.


## Secure ML_DSA Secret-Key Storage and Retrieval

### 1. Secure Storage 
- Secret keys must never be stored in plain text.
- Secret keys should be encrypted before being stored permanently.
- Encryption keys must be protected separately from stored secret keys.
- Only authorized components should access secret-key storage.

### 2. Key Retrieval and Access Control
- Only authenticated and authorized users or services can request key access.
- Secret keys should be retrieved only when required for signing.
- Public keys can be accessed separately for signature verificatin.
- Secret keys must never be exposed through logs or error messages.

### 3. Key Lifecycle
1. Generate the ML-DSA-65 key pair.
2. Encrypt and securely store the secret key.
3. Retrieve the secret key onlyfor authorized signing operations.
4. Use the key for signing.
5. Clear sensitive key data from memory after use where possible.
6. Revoke or delete keys when they are no longer required.

### 4. Implementation Status
This section defines the secure storage and access-control design.Encrypted persistent storage and secure memory handling are requirements for future implementation. The current in-memory key store is a basic prototype and does not yet provide these protections.

## Day 14 – Secure Key Handling and Access Restrictions

### Access Restrictions
- Only authorized components can retrieve secret keys.
- Secret keys must be accessed only when required for signing operations.
- Public keys can be shared for signature verification.
- Unauthorized access requests must be rejected.
- Secret keys must never be displayed in logs or error messages.

### Secure Key Handling
- Secret keys must be encrypted before persistent storage.
- XChaCha20-Poly1305 authenticated encryption is used in the secure storage prototype.
- Incorrect encryption keys must result in decryption failure.
- Modified or corrupted ciphertext must be rejected.
- Sensitive key data should be cleared from memory after use.

### Security Testing
- Encryption and decryption test passed.
- Incorrect encryption key test passed.
- Tampered ciphertext test passed.
- Total key-management tests passed: 23.

### Implementation Note
The current secure storage module provides encryption and decryption functionality. Production deployment still requires secure encryption-key management, unique nonce generation, persistent storage integration, and authorization enforcement.


## Secure Key Storage and Retrieval

### Secret Key Storage
- Secret keys are encrypted using XChaCha20-Poly1305.
- A fresh 24-byte nonce is generated using the operating system random number generator.
- Encrypted key data and nonce are stored in a file.
- File permissions are restricted to owner read and write (600).

### Secret Key Retrieval
- The encrypted key file is read from storage.
- The nonce is extracted from the stored data.
- The secret key is decrypted using the encryption key.
- Invalid keys or modified ciphertext result in decryption failure.

### Access Control
- Only the authorized application or process should access the encryption key.
- Secret-key files must have restricted file permissions.
- Encryption keys must never be stored alongside encrypted secret keys in plaintext.

### Key Lifecycle
1. Generate the cryptographic key pair.
2. Encrypt the secret key before storage.
3. Store the nonce and encrypted secret key.
4. Retrieve and decrypt the secret key when authorized.
5. Clear secret-key data from memory after use.
6. Rotate or revoke keys when required.

### Implementation Limitations
- Secure master-key generation and management require further integration.
- Persistent storage and access authorization need production-level hardening.
- Integration with actual ML-DSA-65 key generation is still required.

## Secure Key Deletion and Lifecycle

- Secret keys are encrypted before being stored on disk.
- Keys are decrypted only when required for authorized operations.
- The `clear_secret_key` function uses zeroization to clear an in-memory secret-key buffer.
- The `delete_encrypted_key` function removes the encrypted key file from storage.
- Applications should restrict access to stored keys and protect the encryption key separately.

**Note:** File deletion removes the file reference from the filesystem. It does not guarantee physical erasure of all underlying storage data.
