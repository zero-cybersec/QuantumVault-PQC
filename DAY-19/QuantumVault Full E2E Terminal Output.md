=== 1. Vault initialization ===
$ qv status
Error [QV_EXIT_VAULT_LOCKED]: No vault found at '$VAULT'.
Hint: Run 'qv init' (or pass --vault-dir / set QV_VAULT_DIR to an initialized vault).
[PASS] rc=3  status before init -> vault missing

$ qv init --shares 5 --threshold 3 --algorithm ml-kem-768
Vault initialized successfully.
Vault ID: qv-vault-1b03528b59
Vault Directory: $VAULT
PQC Suite: ml-kem-768
Storage Backend: local-encrypted
Root Fingerprint: SHA256:a3f54cd3bfc2e3e75eebcf2baccb2f650326a41be69e5a49fac95ef2e950a3bf
Threshold: 3 of 5 shards required for recovery.
Generated 5 recovery shard labels (placeholder; Shamir sharing not implemented).
[PASS] rc=0  init vault

[PASS] vault dir 0700, master.key 0600 and 32 bytes

$ qv init
Error [QV_EXIT_INVALID_ARGS]: A vault is already initialized at '$VAULT'.
Hint: Use a different --vault-dir, or pass --force to re-initialize (destroys existing data).
[PASS] rc=2  re-init without --force refused

$ qv init --shares 2 --threshold 3 --force
Error [QV_EXIT_INVALID_ARGS]: Threshold (3) cannot exceed total shares (2).
Hint: Adjust --threshold to be less than or equal to --shares.
[PASS] rc=2  threshold > shares refused

$ qv status
QuantumVault Status: HEALTHY
Sealed: False (Unlocked)
Vault ID: qv-vault-1b03528b59
Vault Directory: $VAULT
Version: 0.1.0-alpha
PQC Suite: ml-kem-768
Identities: 0  Mounts: 2  Keys: 1
Crypto Backend: simulation (NOT production cryptography)
[PASS] rc=0  status healthy

=== 2. Identity and key generation ===
$ qv identity create alice-dev --type user --role developer
Identity 'alice-dev' created successfully with ID 'id-use-9577' (Type: user, Auth: ml-dsa-65).
============================================================
  Identity ID:     id-use-9577
  Name:            alice-dev
  Type:            user
  Status:          ACTIVE
  Auth Method:     ml-dsa-65
  PQC Fingerprint: SHA256:b0bad44c2f81109b76c0d2682817cb4d
  Assigned Roles:  developer
  Created At:      2026-12-05T19:39:19Z
  Metadata:
    - provisioned_by: qv-cli
[PASS] rc=0  create identity

$ qv identity create alice-dev --type user
Usage: qv identity create [OPTIONS] NAME
Try 'qv identity create -h' for help.

Error: Invalid value: Vault identity 'alice-dev' already exists with ID 'id-use-9577'. Use --force to overwrite.
[PASS] rc=2  duplicate identity refused

$ qv identity get ghost-user
Error [QV_EXIT_SECRET_NOT_FOUND]: Vault identity 'ghost-user' was not found.
Hint: Run 'qv identity list' to see all registered identities.
[PASS] rc=4  unknown identity

$ qv key generate app-kem -a ml-kem-768
Generated ML-KEM-768 kem key 'app-kem'.
  Fingerprint: SHA256:552f180f6cd9d918d78082a29e36d95dee290c2ca0db90ab9c5868e0858f2ee1
  Export public key with: qv key export-public app-kem
[PASS] rc=0  generate KEM key

$ qv key generate app-signer -a ml-dsa-65
Generated ML-DSA-65 signature key 'app-signer'.
  Fingerprint: SHA256:45eee38c85a7df95295ce9802d728a4d
  Export public key with: qv key export-public app-signer
[PASS] rc=0  generate signing key

$ qv key generate app-kem -a ml-kem-768
Error [QV_EXIT_INVALID_ARGS]: Key 'app-kem' already exists in this vault.
Hint: Choose another key ID or pass --force to replace it.
[PASS] rc=2  duplicate key refused

$ qv key generate bad -a rsa-2048
Error [QV_EXIT_PQC_ALGO_ERROR]: Algorithm 'rsa-2048' cannot be used for key generation.
Hint: Use one of: hybrid-kyber768-x25519, ml-kem-1024, ml-kem-768, falcon-1024, falcon-512, hybrid-mldsa65-ed25519, ml-dsa-65, ml-dsa-87, sphincs+-sha2-128s, sphincs+-shake-256s.
[PASS] rc=7  unsupported algorithm

$ qv key generate bad id! -a ml-kem-768
Usage: qv key generate [OPTIONS] KEY_ID
Try 'qv key generate -h' for help.

Error: Invalid value for 'KEY_ID': Invalid Key ID 'bad id!'. Must be 2-64 alphanumeric characters, '.', '_', or '-'.
[PASS] rc=2  invalid key id

=== 3. Filesystem mount (CLI -> key management -> encrypted FS) ===
$ qv mount enable fs/secure/ --type fuse-vfs --quota 1M
Successfully mounted 'fuse-vfs' engine at 'fs/secure/'
  PQC Algorithm:      ml-kem-768
  Mode:               read-write
  Default Lease TTL:  1h
  Max Lease TTL:      24h
  Description:        User-defined secret engine mount
  Encryption KEK:     fs-kek-501220409ed4-c07f7a (AES-256-GCM, HKDF from vault master key)
  Quota:              1048576 bytes
  Backing data:       new encrypted store
  Backend:            encrypted-fs ready via 'qv fs'; kernel FUSE unavailable (missing: fusepy)
[PASS] rc=0  mount encrypted fuse-vfs with 1M quota

$ qv mount enable fs/secure/ --type fuse-vfs
Error [QV_EXIT_INVALID_ARGS]: Mount point 'fs/secure/' is already mounted by 'fuse-vfs'.
Hint: Choose a unique mount path or unmount the existing engine first.
[PASS] rc=2  duplicate mount refused

$ qv mount enable team/kv/ --quota 1M
Error [QV_EXIT_INVALID_ARGS]: --quota is only valid for --type fuse-vfs mounts.
[PASS] rc=2  --quota on non-fuse mount refused

$ qv key list
app-kem                              ml-kem-768             kem        v1  active
app-signer                           ml-dsa-65              signature  v1  active
fs-kek-501220409ed4-c07f7a           aes-256-gcm+hkdf-sha256 fs-kek     v1  active
identity.id-use-9577                 ml-dsa-65              signature  v1  active
root-kek-01                          ml-kem-768             kem        v1  active
[PASS] rc=0  key list shows mount KEK

$ qv fs backend
dev_fuse: True
fusermount: True
fusepy: False
fusepy_error: Unable to find libfuse
available: False
[PASS] rc=0  kernel FUSE prerequisites

=== 4. Encrypted file IO ===
$ qv fs write fs/secure/ docs/plan.txt -i $WORK/plan.txt
Wrote 37 bytes (encrypted) to fs/secure/docs/plan.txt
[PASS] rc=0  write text file

$ qv fs write fs/secure/ bin/blob.bin -i $WORK/blob.bin
Wrote 600000 bytes (encrypted) to fs/secure/bin/blob.bin
[PASS] rc=0  write 600 KB binary

$ qv fs write fs/secure/ empty.txt -i $WORK/empty.txt
Wrote 0 bytes (encrypted) to fs/secure/empty.txt
[PASS] rc=0  write empty file

$ sh -c echo piped | python -m quantumvault.cli --vault-dir '$VAULT' fs write fs/secure/ notes/piped.txt -i -
Wrote 6 bytes (encrypted) to fs/secure/notes/piped.txt
[PASS] rc=0  write from stdin

$ qv fs ls fs/secure/
    600000  2026-12-05T19:39:23Z  /bin/blob.bin
        37  2026-12-05T19:39:22Z  /docs/plan.txt
         0  2026-12-05T19:39:23Z  /empty.txt
         6  2026-12-05T19:39:23Z  /notes/piped.txt
4 file(s), 600043 of 1048576 bytes used
[PASS] rc=0  list files

$ qv fs read fs/secure/ docs/plan.txt
Quarterly roadmap: CONFIDENTIAL-7731
[PASS] rc=0  read text file

$ qv fs read fs/secure/ bin/blob.bin -o $WORK/blob.out
Decrypted 600000 bytes to $WORK/blob.out
[PASS] rc=0  read binary to file

[PASS] binary round-trip identical

[PASS] decrypted output file is 0600

[PASS] no plaintext or file names in backing store

[PASS] master key never printed

$ qv fs write fs/secure/ big.bin -i $WORK/blob.bin
Error [QV_EXIT_GENERAL_ERROR]: Write of 600000 bytes to '/big.bin' exceeds mount quota (600043 of 1048576 bytes used).
Hint: Delete files or re-mount with a larger --quota.
[PASS] rc=1  write past quota refused

$ qv fs verify fs/secure/
OK    /bin/blob.bin
OK    /docs/plan.txt
OK    /empty.txt
OK    /notes/piped.txt
4 verified, 0 failed, 0 orphan object(s)
[PASS] rc=0  integrity verify all

=== 5. Key rotation ===
$ qv key rotate --key-id fs-kek-501220409ed4-c07f7a
Filesystem KEK 'fs-kek-501220409ed4-c07f7a' rotated v1 -> v2; re-wrapped 4 file key(s).
[PASS] rc=0  rotate mount KEK (re-wrap DEKs)

$ qv fs read fs/secure/ docs/plan.txt
Quarterly roadmap: CONFIDENTIAL-7731
[PASS] rc=0  read after rotation

=== 6. Seal / unseal ===
$ qv seal
Vault qv-vault-1b03528b59 sealed.
[PASS] rc=0  seal

$ qv fs read fs/secure/ docs/plan.txt
Error [QV_EXIT_VAULT_LOCKED]: Vault at '$VAULT' is sealed.
Hint: Run 'qv unseal' before accessing secrets.
[PASS] rc=3  read while sealed refused

$ qv fs write fs/secure/ x.txt --value x
Error [QV_EXIT_VAULT_LOCKED]: Vault at '$VAULT' is sealed.
Hint: Run 'qv unseal' before accessing secrets.
[PASS] rc=3  write while sealed refused

$ qv unseal
Vault qv-vault-1b03528b59 unsealed.
[PASS] rc=0  unseal

=== 7. Tamper detection ===
$ qv fs verify fs/secure/
OK    /bin/blob.bin
OK    /docs/plan.txt
OK    /notes/piped.txt
FAIL  /empty.txt: Integrity check failed for encrypted file '/empty.txt': authentication tag mismatch (tampered, corrupted, or wrong key).
3 verified, 1 failed, 0 orphan object(s)
[PASS] rc=6  verify detects tampered object

$ qv fs verify fs/secure/
OK    /bin/blob.bin
OK    /docs/plan.txt
OK    /empty.txt
OK    /notes/piped.txt
4 verified, 0 failed, 0 orphan object(s)
[PASS] rc=0  verify clean after restore

=== 8. Invalid inputs ===
$ qv fs write fs/secure/ ../../etc/passwd --value x
Error [QV_EXIT_INVALID_ARGS]: File path '../../etc/passwd' cannot contain '..' traversal.
[PASS] rc=2  path traversal refused

$ qv fs write fs/secure/ a.txt
Error [QV_EXIT_INVALID_ARGS]: Provide exactly one of --input/-i or --value.
Hint: Example: qv fs write fs/secure/ docs/a.txt -i ./a.txt
[PASS] rc=2  missing content option

$ qv fs write fs/secure/ a.txt -i /no/such/file
Error [QV_EXIT_INVALID_ARGS]: Input file '/no/such/file' does not exist.
[PASS] rc=2  input file missing

$ qv fs read fs/secure/ nope.txt
Error [QV_EXIT_SECRET_NOT_FOUND]: File '/nope.txt' does not exist on mount 'fs/secure/'.
Hint: List files with: qv fs ls fs/secure/
[PASS] rc=4  read missing file

$ qv fs ls fs/nope/
Error [QV_EXIT_SECRET_NOT_FOUND]: Mount 'fs/nope/' is not mounted.
Hint: Mount it with: qv mount enable fs/nope/ --type fuse-vfs
[PASS] rc=4  fs on unknown mount

$ qv fs ls secret/kv/
Error [QV_EXIT_INVALID_ARGS]: Mount 'secret/kv/' is a 'kv-v2' engine, not fuse-vfs.
Hint: Use a mount created with: qv mount enable <path> --type fuse-vfs
[PASS] rc=2  fs on non-fuse mount

$ qv mount enable /abs --type fuse-vfs
Usage: qv mount enable [OPTIONS] PATH
Try 'qv mount enable -h' for help.

Error: Invalid value for 'PATH': Mount path '/abs' must be relative and cannot start with '/'. Example valid mount paths: 'secret/kv', 'pki/root', 'transit/data'.
[PASS] rc=2  absolute mount path refused

$ qv fs frobnicate
Usage: qv fs [OPTIONS] COMMAND [ARGS]...
Try 'qv fs -h' for help.

Error: No such command 'frobnicate'.
[PASS] rc=2  unknown command

$ qv -f json fs read fs/secure/ nope.txt
{
  "error": {
    "code": "QV_EXIT_SECRET_NOT_FOUND",
    "exit_code": 4,
    "message": "File '/nope.txt' does not exist on mount 'fs/secure/'.",
    "resolution": "List files with: qv fs ls fs/secure/"
  }
}
[PASS] rc=4  JSON error envelope

=== 9. Unmount / remount / purge ===
$ qv unmount fs/secure/
Successfully unmounted engine 'fuse-vfs' at path 'fs/secure/'. Encrypted data retained; re-mount the same path to re-attach.
[PASS] rc=0  unmount (data retained)

$ qv fs read fs/secure/ docs/plan.txt
Error [QV_EXIT_SECRET_NOT_FOUND]: Mount 'fs/secure/' is not mounted.
Hint: Mount it with: qv mount enable fs/secure/ --type fuse-vfs
[PASS] rc=4  read after unmount refused

$ qv mount enable fs/secure/ --type fuse-vfs
Successfully mounted 'fuse-vfs' engine at 'fs/secure/'
  PQC Algorithm:      ml-kem-768
  Mode:               read-write
  Default Lease TTL:  1h
  Max Lease TTL:      24h
  Description:        User-defined secret engine mount
  Encryption KEK:     fs-kek-501220409ed4-c07f7a (AES-256-GCM, HKDF from vault master key)
  Quota:              1048576 bytes
  Backing data:       re-attached existing data
  Backend:            encrypted-fs ready via 'qv fs'; kernel FUSE unavailable (missing: fusepy)
[PASS] rc=0  remount re-attaches encrypted data

$ qv fs read fs/secure/ docs/plan.txt
Quarterly roadmap: CONFIDENTIAL-7731
[PASS] rc=0  data intact after remount

$ sh -c python -m quantumvault.cli --vault-dir '$VAULT' fs serve fs/secure/ '$WORK/mnt'; test $? -eq 1
Error [QV_EXIT_GENERAL_ERROR]: Kernel FUSE mount unavailable on this host (missing: fusepy).
Hint: Install fusepy + libfuse and run where mounting is permitted; the encrypted filesystem remains usable via 'qv fs' commands.
[PASS] rc=0  kernel FUSE serve (expected to report host limits)

$ qv unmount fs/secure/ --purge
Successfully unmounted engine 'fuse-vfs' at path 'fs/secure/'. Encrypted data and KEK destroyed (4 objects).
[PASS] rc=0  unmount with purge (crypto-shred)

[PASS] KEK destroyed and backing data removed

$ qv unmount sys/
Error [QV_EXIT_INVALID_ARGS]: Cannot unmount protected system mount point 'sys/' without --force flag.
Hint: Use --force only for emergency vault maintenance.
[PASS] rc=2  protected sys/ refuses unmount

==================================================
RESULT: 57 passed, 0 failed
