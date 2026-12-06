use std::ffi::c_int;

const KEY_SIZE: usize = 32;
const NONCE_SIZE: usize = 12;
const TAG_SIZE: usize = 16;

unsafe extern "C" {
    fn qv_aes256gcm_encrypt(
        key: *const u8,
        nonce: *const u8,
        plaintext: *const u8,
        plaintext_len: usize,
        ciphertext: *mut u8,
        tag: *mut u8,
    ) -> c_int;

    fn qv_aes256gcm_decrypt(
        key: *const u8,
        nonce: *const u8,
        ciphertext: *const u8,
        ciphertext_len: usize,
        tag: *const u8,
        plaintext: *mut u8,
    ) -> c_int;

    // ML-KEM-768
    fn qv_mlkem768_keypair(
        public_key: *mut u8,
        public_key_capacity: usize,
        secret_key: *mut u8,
        secret_key_capacity: usize,
    ) -> c_int;

    fn qv_mlkem768_encaps(
        public_key: *const u8,
        public_key_len: usize,
        ciphertext: *mut u8,
        ciphertext_capacity: usize,
        shared_secret: *mut u8,
        shared_secret_capacity: usize,
    ) -> c_int;

    fn qv_mlkem768_decaps(
        ciphertext: *const u8,
        ciphertext_len: usize,
        secret_key: *const u8,
        secret_key_len: usize,
        shared_secret: *mut u8,
        shared_secret_capacity: usize,
    ) -> c_int;

    // ML-DSA-65
    fn qv_mldsa65_keypair(
        public_key: *mut u8,
        public_key_capacity: usize,
        secret_key: *mut u8,
        secret_key_capacity: usize,
    ) -> c_int;

    fn qv_mldsa65_sign(
        message: *const u8,
        message_len: usize,
        secret_key: *const u8,
        secret_key_len: usize,
        signature: *mut u8,
        signature_capacity: usize,
    ) -> c_int;

    fn qv_mldsa65_verify(
        message: *const u8,
        message_len: usize,
        signature: *const u8,
        signature_len: usize,
        public_key: *const u8,
        public_key_len: usize,
    ) -> c_int;
}

fn main() {
    // Fixed values are only for this FFI test.
    let key = [0x11u8; KEY_SIZE];
    let nonce = [0x22u8; NONCE_SIZE];

    let plaintext = b"QuantumVault Rust FFI Day 9";
    let mut ciphertext = vec![0u8; plaintext.len()];
    let mut tag = [0u8; TAG_SIZE];
    let mut decrypted = vec![0u8; plaintext.len()];

    let encrypt_result = unsafe {
        qv_aes256gcm_encrypt(
            key.as_ptr(),
            nonce.as_ptr(),
            plaintext.as_ptr(),
            plaintext.len(),
            ciphertext.as_mut_ptr(),
            tag.as_mut_ptr(),
        )
    };

    assert_eq!(encrypt_result, 0, "Encryption failed");
    println!("PASS: Rust called C AES-256-GCM encryption");

    let decrypt_result = unsafe {
        qv_aes256gcm_decrypt(
            key.as_ptr(),
            nonce.as_ptr(),
            ciphertext.as_ptr(),
            ciphertext.len(),
            tag.as_ptr(),
            decrypted.as_mut_ptr(),
        )
    };

    assert_eq!(decrypt_result, 0, "Decryption failed");
    assert_eq!(decrypted, plaintext);
    println!("PASS: Rust called C AES-256-GCM decryption");
    println!("PASS: Decrypted plaintext matches original");

    // Modify authentication tag and verify rejection.
    let mut bad_tag = tag;
    bad_tag[0] ^= 0x01;

    let tamper_result = unsafe {
        qv_aes256gcm_decrypt(
            key.as_ptr(),
            nonce.as_ptr(),
            ciphertext.as_ptr(),
            ciphertext.len(),
            bad_tag.as_ptr(),
            decrypted.as_mut_ptr(),
        )
    };

    assert_ne!(tamper_result, 0, "Modified tag was accepted");
    println!("PASS: Modified authentication tag rejected");

    // ML-KEM-768 INTEGRATION TEST
    let mut kem_public_key = vec![0u8; 1184];
    let mut kem_secret_key = vec![0u8; 2400];
    let mut kem_ciphertext = vec![0u8; 1088];
    let mut shared_secret_enc = vec![0u8; 32];
    let mut shared_secret_dec = vec![0u8; 32];

    let kem_keypair_result = unsafe {
        qv_mlkem768_keypair(
            kem_public_key.as_mut_ptr(),
            kem_public_key.len(),
            kem_secret_key.as_mut_ptr(),
            kem_secret_key.len(),
        )
    };

    assert_eq!(kem_keypair_result, 0, "ML-KEM keypair failed");
    println!("PASS: ML-KEM-768 keypair generation");

    let encaps_result = unsafe {
        qv_mlkem768_encaps(
            kem_public_key.as_ptr(),
            kem_public_key.len(),
            kem_ciphertext.as_mut_ptr(),
            kem_ciphertext.len(),
            shared_secret_enc.as_mut_ptr(),
            shared_secret_enc.len(),
        )
    };

    assert_eq!(encaps_result, 0, "ML-KEM encapsulation failed");
    println!("PASS: ML-KEM-768 encapsulation");

    let decaps_result = unsafe {
        qv_mlkem768_decaps(
            kem_ciphertext.as_ptr(),
            kem_ciphertext.len(),
            kem_secret_key.as_ptr(),
            kem_secret_key.len(),
            shared_secret_dec.as_mut_ptr(),
            shared_secret_dec.len(),
        )
    };

    assert_eq!(decaps_result, 0, "ML-KEM decapsulation failed");
    assert_eq!(shared_secret_enc, shared_secret_dec);

    println!("PASS: ML-KEM shared secrets match");

    // ML-DSA-65 INTEGRATION TEST
    let mut dsa_public_key = vec![0u8; 1952];
    let mut dsa_secret_key = vec![0u8; 4032];
    let mut signature = vec![0u8; 3309];

    let message = b"QuantumVault Day19 Integration Test";

    let dsa_keypair_result = unsafe {
        qv_mldsa65_keypair(
            dsa_public_key.as_mut_ptr(),
            dsa_public_key.len(),
            dsa_secret_key.as_mut_ptr(),
            dsa_secret_key.len(),
        )
    };

    assert_eq!(dsa_keypair_result, 0, "ML-DSA keypair failed");
    println!("PASS: ML-DSA-65 keypair generation");

    let sign_result = unsafe {
        qv_mldsa65_sign(
            message.as_ptr(),
            message.len(),
            dsa_secret_key.as_ptr(),
            dsa_secret_key.len(),
            signature.as_mut_ptr(),
            signature.len(),
        )
    };

    assert_eq!(sign_result, 0, "ML-DSA signing failed");
    println!("PASS: ML-DSA-65 message signing");

    let verify_result = unsafe {
        qv_mldsa65_verify(
            message.as_ptr(),
            message.len(),
            signature.as_ptr(),
            signature.len(),
            dsa_public_key.as_ptr(),
            dsa_public_key.len(),
        )
    };

    assert_eq!(verify_result, 0, "Valid signature rejected");
    println!("PASS: ML-DSA valid signature verification");

    let mut altered_message = message.to_vec();
    altered_message[0] ^= 1;

    let invalid_result = unsafe {
        qv_mldsa65_verify(
            altered_message.as_ptr(),
            altered_message.len(),
            signature.as_ptr(),
            signature.len(),
            dsa_public_key.as_ptr(),
            dsa_public_key.len(),
        )
    };

    assert_ne!(invalid_result, 0, "Invalid signature accepted");
    println!("PASS: ML-DSA modified message rejected");

    println!("\nALL RUST FFI TESTS PASSED");
    let mountpoint = "/tmp/quantumvault-mount";

    // Clean up a stale or previous FUSE mount before restarting.
    let _ = std::process::Command::new("fusermount3")
        .args(["-uz", mountpoint])
        .status();

    // Ensure the mountpoint directory exists.
    std::fs::create_dir_all(mountpoint)
        .expect("Failed to create mountpoint");

    println!("Mounting QuantumVault FUSE at {}", mountpoint);

    fuser::mount2(vault_fs::VaultFS::new(), mountpoint, &[])
        .expect("FUSE mount failed");
}
mod vault_fs;
