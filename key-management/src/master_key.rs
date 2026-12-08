use rand::{rngs::OsRng, RngCore};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

const MASTER_KEY_SIZE: usize = 32;

pub fn initialize_master_key(
    path: &Path,
) -> Result<[u8; MASTER_KEY_SIZE], String> {
    if path.exists() {
        let mut file = fs::File::open(path)
            .map_err(|e| e.to_string())?;

        let mut key = [0u8; MASTER_KEY_SIZE];

        file.read_exact(&mut key)
            .map_err(|_| "Invalid or incomplete master key".to_string())?;

        let mut extra = [0u8; 1];
        if file.read(&mut extra).map_err(|e| e.to_string())? != 0 {
            return Err("Invalid master key size".to_string());
        }

        return Ok(key);
    }

    let mut key = [0u8; MASTER_KEY_SIZE];
    OsRng.fill_bytes(&mut key);

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| e.to_string())?;

    if let Err(e) = file.write_all(&key).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(path);
        key.fill(0);
        return Err(e.to_string());
    }

    Ok(key)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_master_key_generation_and_initialization() {
        let path = env::temp_dir().join(format!(
            "quantumvault_master_key_{}.bin",
            std::process::id()
        ));

        let _ = fs::remove_file(&path);

        let first_key = initialize_master_key(&path).unwrap();
        assert_eq!(first_key.len(), MASTER_KEY_SIZE);

        let second_key = initialize_master_key(&path).unwrap();
        assert_eq!(first_key, second_key);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_master_key_file_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let path = env::temp_dir().join(format!(
            "quantumvault_master_permissions_{}.bin",
            std::process::id()
        ));

        let _ = fs::remove_file(&path);

        let _key = initialize_master_key(&path).unwrap();

        let permissions = fs::metadata(&path).unwrap().permissions();
        assert_eq!(permissions.mode() & 0o777, 0o600);

        let _ = fs::remove_file(&path);
    }
}
