
use zeroize::Zeroize;
use std::marker::PhantomData;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

#[derive(Debug, PartialEq)]
pub enum SecureStorageError {
    InvalidKey,
    EncryptionFailed,
    DecryptionFailed,
    StorageFailed,
MemoryLockFailed,
}
pub struct MemoryLockGuard<'a> {
    ptr: *const u8,
    len: usize,
    _marker: PhantomData<&'a [u8]>,
}

pub fn lock_secret_memory(
    secret: &[u8],
) -> Result<MemoryLockGuard<'_>, SecureStorageError> {
    if secret.is_empty() {
        return Err(SecureStorageError::MemoryLockFailed);
    }

    let result = unsafe {
        libc::mlock(
            secret.as_ptr() as *const libc::c_void,
            secret.len(),
        )
    };

    if result != 0 {
        return Err(SecureStorageError::MemoryLockFailed);
    }

    Ok(MemoryLockGuard {
        ptr: secret.as_ptr(),
        len: secret.len(),
        _marker: PhantomData,
    })
}

impl Drop for MemoryLockGuard<'_> {
    fn drop(&mut self) {
        unsafe {
            libc::munlock(
                self.ptr as *const libc::c_void,
                self.len,
            );
        }
    }
}
pub fn encrypt_secret_key(
    secret: &[u8],
    encryption_key: &[u8],
    nonce: &[u8; 24],
) -> Result<Vec<u8>, SecureStorageError> {
    let cipher = XChaCha20Poly1305::new_from_slice(encryption_key)
        .map_err(|_| SecureStorageError::InvalidKey)?;

    cipher
        .encrypt(XNonce::from_slice(nonce), secret)
        .map_err(|_| SecureStorageError::EncryptionFailed)
}

pub fn decrypt_secret_key(
    encrypted: &[u8],
    encryption_key: &[u8],
    nonce: &[u8; 24],
) -> Result<Vec<u8>, SecureStorageError> {
    let cipher = XChaCha20Poly1305::new_from_slice(encryption_key)
        .map_err(|_| SecureStorageError::InvalidKey)?;

    cipher
        .decrypt(XNonce::from_slice(nonce), encrypted)
        .map_err(|_| SecureStorageError::DecryptionFailed)
}

pub fn clear_secret_key(secret: &mut Vec<u8>) {
    secret.zeroize();
}

pub fn save_encrypted_key(
    path: &str,
    secret: &[u8],
    encryption_key: &[u8],
    nonce: &[u8; 24],
) -> Result<(), SecureStorageError> {
    let encrypted = encrypt_secret_key(secret, encryption_key, nonce)?;

    let mut data = nonce.to_vec();
    data.extend_from_slice(&encrypted);

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .map_err(|_| SecureStorageError::EncryptionFailed)?;

    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|_| SecureStorageError::EncryptionFailed)?;

    file.write_all(&data)
        .map_err(|_| SecureStorageError::EncryptionFailed)?;

    Ok(())
}

pub fn load_encrypted_key(
    path: &str,
    encryption_key: &[u8],
) -> Result<Vec<u8>, SecureStorageError> {
    let data = fs::read(path)
    .map_err(|_| SecureStorageError::StorageFailed)?;
    if data.len() < 24 {
        return Err(SecureStorageError::DecryptionFailed);
    }

    let (nonce_bytes, encrypted) = data.split_at(24);

    let nonce: &[u8; 24] = nonce_bytes
        .try_into()
        .map_err(|_| SecureStorageError::DecryptionFailed)?;

    decrypt_secret_key(encrypted, encryption_key, nonce)
}

pub fn save_key_with_random_nonce(
    path: &str,
    secret: &[u8],
    encryption_key: &[u8],
) -> Result<(), SecureStorageError> {
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);

    save_encrypted_key(path, secret, encryption_key, &nonce)
}

#[cfg(test)]
pub fn delete_encrypted_key(
    path: &str,
) -> Result<(), SecureStorageError> {
    fs::remove_file(path)
        .map_err(|_| SecureStorageError::StorageFailed)
}
mod tests {
    use super::*;

    #[test]
    fn test_encryption_and_decryption() {
        let key = [7u8; 32];
        let nonce = [1u8; 24];
        let secret = b"sample-secret-key";

        let encrypted = encrypt_secret_key(secret, &key, &nonce).unwrap();
        assert_ne!(encrypted, secret);

        let decrypted =
            decrypt_secret_key(&encrypted, &key, &nonce).unwrap();

        assert_eq!(decrypted.as_slice(), secret);
    }

    #[test]
    fn test_wrong_key_rejected() {
        let key = [7u8; 32];
        let wrong_key = [8u8; 32];
        let nonce = [1u8; 24];

        let encrypted =
            encrypt_secret_key(b"secret", &key, &nonce).unwrap();

        assert_eq!(
            decrypt_secret_key(&encrypted, &wrong_key, &nonce),
            Err(SecureStorageError::DecryptionFailed)
        );
    }

    #[test]
    fn test_tampered_data_rejected() {
        let key = [7u8; 32];
        let nonce = [1u8; 24];

        let mut encrypted =
            encrypt_secret_key(b"secret", &key, &nonce).unwrap();

        encrypted[0] ^= 1;

        assert_eq!(
            decrypt_secret_key(&encrypted, &key, &nonce),
            Err(SecureStorageError::DecryptionFailed)
        );
    }

    #[test]
    fn test_file_storage_and_retrieval() {
        let key = [7u8; 32];
        let secret = b"sample-secret-key";
        let path = std::env::temp_dir()
            .join(format!("quantumvault_test_{}.bin", std::process::id()));

        let path_string = path.to_string_lossy().to_string();

        save_key_with_random_nonce(&path_string, secret, &key).unwrap();

        let retrieved = load_encrypted_key(&path_string, &key).unwrap();

        assert_eq!(retrieved.as_slice(), secret);

        let metadata = fs::metadata(&path).unwrap();
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_missing_file_rejected() {
        let key = [7u8; 32];

        let result = load_encrypted_key(
            "/tmp/quantumvault_missing_test_file.bin",
            &key,
        );

        assert_eq!(result, Err(SecureStorageError::StorageFailed));
    }
    #[test]
    fn test_encrypted_key_deletion() {
        let key = [7u8; 32];
        let secret = b"sample-secret-key";

        let path = std::env::temp_dir()
            .join(format!("quantumvault_delete_test_{}.bin", std::process::id()));

        let path_string = path.to_string_lossy().to_string();

        save_key_with_random_nonce(&path_string, secret, &key).unwrap();

        assert!(path.exists());

        delete_encrypted_key(&path_string).unwrap();

        assert!(!path.exists());
    }
}

