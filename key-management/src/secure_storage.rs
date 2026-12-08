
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
        .map_err(|_| SecureStorageError::StorageFailed)?;

    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|_| SecureStorageError::StorageFailed)?;

    file.write_all(&data)
        .map_err(|_| SecureStorageError::StorageFailed)?;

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

pub fn delete_encrypted_key(
    path: &str,
) -> Result<(), SecureStorageError> {
    fs::remove_file(path)
        .map_err(|_| SecureStorageError::StorageFailed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn unique_path(label: &str) -> std::path::PathBuf {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        std::env::temp_dir().join(format!(
            "qv-{label}-{}-{id}.bin",
            std::process::id()
        ))
    }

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
        let path = unique_path("storage");
        let path_string = path.to_string_lossy().to_string();

        save_key_with_random_nonce(&path_string, secret, &key).unwrap();

        let retrieved = load_encrypted_key(&path_string, &key).unwrap();
        assert_eq!(retrieved.as_slice(), secret);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_missing_file_rejected() {
        let key = [7u8; 32];
        let path = unique_path("missing");

        assert_eq!(
            load_encrypted_key(path.to_str().unwrap(), &key),
            Err(SecureStorageError::StorageFailed)
        );
    }

    #[test]
    fn test_encrypted_key_deletion() {
        let key = [7u8; 32];
        let secret = b"sample-secret-key";
        let path = unique_path("delete");
        let path_string = path.to_string_lossy().to_string();

        save_key_with_random_nonce(&path_string, secret, &key).unwrap();
        assert!(path.exists());

        delete_encrypted_key(&path_string).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn test_encrypted_key_storage_round_trip() {
        let path = unique_path("roundtrip");
        let secret = [0xA5u8; 32];
        let key = [0x42u8; 32];

        save_key_with_random_nonce(
            path.to_str().unwrap(),
            &secret,
            &key,
        ).unwrap();

        let recovered =
            load_encrypted_key(path.to_str().unwrap(), &key).unwrap();

        assert_eq!(recovered, secret);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_wrong_encryption_key_fails() {
        let path = unique_path("wrong-key");
        let secret = [0xA5u8; 32];
        let correct_key = [0x42u8; 32];
        let wrong_key = [0x24u8; 32];

        save_key_with_random_nonce(
            path.to_str().unwrap(),
            &secret,
            &correct_key,
        ).unwrap();

        assert!(load_encrypted_key(
            path.to_str().unwrap(),
            &wrong_key,
        ).is_err());

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_encrypted_key_file_permissions() {
        let path = unique_path("permissions");
        let secret = [0xA5u8; 32];
        let key = [0x42u8; 32];

        save_key_with_random_nonce(
            path.to_str().unwrap(),
            &secret,
            &key,
        ).unwrap();

        let mode = fs::metadata(&path)
            .unwrap()
            .permissions()
            .mode() & 0o777;

        assert_eq!(mode, 0o600);
        fs::remove_file(path).unwrap();
    }
#[test]
fn test_secret_key_zeroization() {
    let mut secret = vec![0xAB; 32];

    clear_secret_key(&mut secret);

    assert!(secret.iter().all(|byte| *byte == 0));
}
}

