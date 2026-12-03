#define _DEFAULT_SOURCE
#include "include/quantumvault_crypto.h"
#include <oqs/oqs.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>

int main(void)
{
    int exit_code = 1;
    int secret_key_locked = 0;
    int wrong_secret_key_locked = 0;

    uint8_t public_key[QV_MLDSA65_PUBLIC_KEY_SIZE];
    uint8_t secret_key[QV_MLDSA65_SECRET_KEY_SIZE];
    uint8_t signature[QV_MLDSA65_SIGNATURE_SIZE];
    uint8_t wrong_public_key[QV_MLDSA65_PUBLIC_KEY_SIZE];
    uint8_t wrong_secret_key[QV_MLDSA65_SECRET_KEY_SIZE];
    uint8_t wrong_signature[QV_MLDSA65_SIGNATURE_SIZE];

    const uint8_t message[] = "QuantumVault Day 12 API test";
    uint8_t modified_message[sizeof(message)];

    memcpy(modified_message, message, sizeof(message));

    if (mlock(secret_key, sizeof(secret_key)) != 0) {
        perror("mlock secret_key");
        goto cleanup;
    }
    secret_key_locked = 1;

    if (mlock(wrong_secret_key, sizeof(wrong_secret_key)) != 0) {
        perror("mlock wrong_secret_key");
        goto cleanup;
    }
    wrong_secret_key_locked = 1;

    printf("PASS: Both secret-key buffers locked in memory\n");

    if (qv_mldsa65_keypair(
        public_key, sizeof(public_key),
        secret_key, sizeof(secret_key)) != 0) {
        printf("FAIL: Keypair generation\n");
        goto cleanup;
    }

    printf("PASS: ML-DSA-65 API keypair generation\n");

    if (qv_mldsa65_sign(
        message, sizeof(message) - 1,
        secret_key, sizeof(secret_key),
        signature, sizeof(signature)) != 0) {
        printf("FAIL: Signature generation\n");
        goto cleanup;
    }

    printf("PASS: ML-DSA-65 API signature generation\n");

    if (qv_mldsa65_verify(
        message, sizeof(message) - 1,
        signature, sizeof(signature),
        public_key, sizeof(public_key)) != 0) {
        printf("FAIL: Signature verification\n");
        goto cleanup;
    }

    printf("PASS: Valid signature verification\n");

    modified_message[0] ^= 0x01;

    if (qv_mldsa65_verify(
        modified_message, sizeof(message) - 1,
        signature, sizeof(signature),
        public_key, sizeof(public_key)) == 0) {
        printf("FAIL: Modified message accepted\n");
        goto cleanup;
    }

    printf("PASS: Modified message rejected\n");

    /* Generate an unrelated keypair */
if (qv_mldsa65_keypair(
        wrong_public_key, sizeof(wrong_public_key),
        wrong_secret_key, sizeof(wrong_secret_key)) != 0) {
    printf("FAIL: Second keypair generation\n");
    goto cleanup;
}

printf("PASS: Second keypair generated\n");

/* Original signature must fail with unrelated public key */
if (qv_mldsa65_verify(
        message, sizeof(message) - 1,
        signature, sizeof(signature),
        wrong_public_key, sizeof(wrong_public_key)) == 0) {
    printf("FAIL: Wrong public key accepted\n");
    goto cleanup;
}

printf("PASS: Wrong public key rejected\n");

/* Sign using the unrelated secret key */
if (qv_mldsa65_sign(
        message, sizeof(message) - 1,
        wrong_secret_key, sizeof(wrong_secret_key),
        wrong_signature, sizeof(wrong_signature)) != 0) {
    printf("FAIL: Wrong-key signature generation\n");
    goto cleanup;
}

printf("PASS: Wrong secret key signature generated\n");

/* Wrong-key signature must fail with original public key */
if (qv_mldsa65_verify(
        message, sizeof(message) - 1,
        wrong_signature, sizeof(wrong_signature),
        public_key, sizeof(public_key)) == 0) {
    printf("FAIL: Wrong secret key signature accepted by original public key\n");
    goto cleanup;
}

printf("PASS: Wrong secret key signature rejected by original public key\n");

/* It should verify with its matching public key */
if (qv_mldsa65_verify(
        message, sizeof(message) - 1,
        wrong_signature, sizeof(wrong_signature),
        wrong_public_key, sizeof(wrong_public_key)) != 0) {
    printf("FAIL: Wrong-key signature failed with matching public key\n");
    goto cleanup;
}

printf("PASS: Wrong-key signature verified with matching public key\n");

        /* Test corrupted signature rejection */
    signature[0] ^= 0x01;

    if (qv_mldsa65_verify(
            message, sizeof(message) - 1,
            signature, sizeof(signature),
            public_key, sizeof(public_key)) == 0) {
        printf("FAIL: Modified signature accepted\n");
        goto cleanup;
    }

    printf("PASS: Modified signature rejected\n");

   printf("\nALL ML-DSA API TESTS PASSED\n");
   exit_code = 0;

   cleanup:
       OQS_MEM_cleanse(secret_key, sizeof(secret_key));
       OQS_MEM_cleanse(wrong_secret_key, sizeof(wrong_secret_key));

       explicit_bzero(secret_key, sizeof(secret_key));
       explicit_bzero(wrong_secret_key, sizeof(wrong_secret_key));

       if (wrong_secret_key_locked) {
           munlock(wrong_secret_key, sizeof(wrong_secret_key));
       }

       if (secret_key_locked) {
           munlock(secret_key, sizeof(secret_key));
       }

       return exit_code;
   }
