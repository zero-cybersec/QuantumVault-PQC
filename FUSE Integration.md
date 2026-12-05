# QuantumVault — CLI ↔ Key Management ↔ FUSE Integration Report

 **Scope:** Tasks 1–6 (integration, init, identity/keys, mount/unmount, error handling, full E2E)

## Summary

| Check | Result |
|---|---|
| Full pytest suite | **382 passed**, 70 subtests (was 334; +48 new) |
| New `tests/test_fs_integration.py` | **48 / 48 passed** |
| Complete workflow `scripts/run_full_e2e.sh` | **57 / 57 steps passed** |
| Previous vault workflow `scripts/run_vault_e2e.sh` | 49 / 49 passed (no regression) |
| POSIX signature matrix | 78 / 78 passed (after fixing a hardcoded path in the runner) |
| Real kernel FUSE mount | **Not exercised** — host lacks libfuse2 and CAP_SYS_ADMIN |

## 1. What was integrated

**New modules**
- `quantumvault/keymgmt.py` — `KeyManager`: 32-byte random master key (`keys/master.key`, 0600), HKDF-SHA256 per-mount KEKs (versioned), AES-256-GCM wrap/unwrap, fs-KEK records in the vault keyring.
- `quantumvault/fusefs.py` — `EncryptedFS`: the storage engine behind fuse-vfs mounts. Per-write random DEK, AES-256-GCM content with AAD binding mount/path/object/generation, encrypted index (file names and sizes are not visible on disk), atomic writes, `flock` writer serialisation, quotas, secure delete, integrity verify, KEK rotation (re-wraps DEKs, ciphertext untouched), purge (crypto-shred).
- `quantumvault/fuse_adapter.py` — fusepy-style operations (`getattr`, `readdir`, `create`, `open`, `read`, `write`, `truncate`, `flush`, `release`, `unlink`, `rename`) mapped to `EncryptedFS`, with errno mapping (ENOENT, EROFS, EACCES, EDQUOT, EINVAL, EIO) and a prerequisite check.
- `quantumvault/commands/fs_cmd.py` — `qv fs write | read | ls | stat | rm | verify | serve | backend`.

**Changed**
- `qv init` creates the master key and provisions any seeded fuse-vfs mounts.
- `qv mount enable --type fuse-vfs [--quota]` creates or re-attaches the encrypted store and registers its KEK.
- `qv unmount` / `mount disable` keep data by default; `--purge` destroys data + KEK.
- `qv key rotate --key-id fs-kek-…` performs real DEK re-wrapping.
- `run_posix_signature_scenarios.py` now uses the caller's `PYTHONPATH` and an isolated temp vault.

## 2. Test results by task

| Task | Verified behaviour |
|---|---|
| Vault initialization | status before init → 3; init creates 0700 dir, 0600 32-byte master key; re-init refused (2); threshold > shares (2) |
| Identity & keys | create/duplicate (2)/unknown (4) identity; KEM + ML-DSA key generation; duplicate key (2); unsupported algorithm (7); invalid key id (2); mount KEK appears in `key list`; master key never printed |
| Mount / unmount | fuse-vfs mount with quota; duplicate (2); `--quota` on non-fs (2); unmount retains data; read after unmount (4); remount re-attaches with data intact; `--purge` removes KEK + objects; `sys/` protected (2) |
| File IO | text, empty, 1-byte, 1 KiB binary, 1 MiB+7 random, 600 KB, stdin; byte-exact round-trip; plaintext and file names absent from backing store; all backing files 0600; overwrite uses a new object + DEK |
| Boundaries | quota exactly reached succeeds; +1 write refused (1); same-size overwrite at quota succeeds |
| Tampering | flipped object byte, flipped index byte, swapped objects, truncated object, deleted object, wrong master key → all exit 6, no plaintext leaked; `fs verify` reports the bad file |
| Locked / read-only | sealed vault blocks write/read/ls/rm/verify (3); read-only mount blocks write (5) but allows ls |
| Concurrency | 16 processes writing distinct files: all present, verified, no orphans; 12 processes writing the same file: one complete writer's content wins, exactly one object, no orphans |
| Invalid input | traversal, empty, `/`, NUL, 300-char component, missing/both content options, missing input file, absolute mount path, unknown mount (4), non-fuse mount (2), unknown subcommand (2), JSON error envelope |
| FUSE adapter | create/write at offsets/release, readdir, dir getattr, truncate, rename, unlink, ENOENT and EACCES mapping |
| Kernel serve | `qv fs serve` exits 1 with a clear "missing: fusepy/libfuse" message on this host |

Full terminal transcript: `FULL_E2E_TERMINAL_OUTPUT.txt`.

## 3. Bug found during the run
- E2E script's quota step initially used a file that still fit inside the quota (test bug, fixed by using a 600 KB file).
- POSIX signature runner hardcoded `/mnt/documents/quantumvault` and the default vault dir, so `6.1 export-private` failed in a fresh environment; fixed to use an isolated vault.

## 4. Known limitations / pending work
1. **Kernel FUSE mount not verified.** `/dev/fuse` and `fusermount3` exist, but there is no libfuse2 for fusepy, `fusermount3` is not setuid, and the process lacks CAP_SYS_ADMIN. Run `qv fs serve` on a host with fuse support to close this.
2. **Master key is stored unwrapped.** Seal/unseal is enforced by the CLI only. Next step: wrap the master key with a passphrase-derived key or Shamir shares so `seal` is cryptographic.
3. **PQC is still simulated.** File encryption uses real AES-256-GCM/HKDF, but ML-KEM/ML-DSA remain the HMAC simulation; the fs KEK is not yet encapsulated with a real ML-KEM key.
4. **KEK rotation is not crash-atomic** across index + key record (a crash between the two writes would need manual recovery).
5. FUSE adapter buffers whole files in memory and re-encrypts on flush; fine for documents, not for multi-GB files.
6. C API / Rust FFI sources are still not in this repository.

