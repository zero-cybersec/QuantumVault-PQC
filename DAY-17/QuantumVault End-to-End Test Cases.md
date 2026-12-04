# QuantumVault End-to-End Test Cases

Each case maps to an ID in `run_cli_e2e_verification.py`. "Expected" is the correct behaviour; cases currently failing are tracked in `CLI_FUNCTIONALITY_TEST_RESULTS.md`.

## E2E-1  Key lifecycle (ML-DSA-65)
1. `qv key export-private dsa-file -o dsa.priv.pem` -> exit 0, file mode 0600 (SEC-09)
2. `qv key export-public dsa-file -a ml-dsa-65 -o dsa.pub.pem` -> exit 0
3. `qv sign -K dsa.priv.pem -d "msg" --raw` -> exit 0, 3309-byte signature (DSA-02, DSA-08)
4. `qv verify -p dsa.pub.pem -d "msg" -s "$SIG"` -> exit 0 (VER-08)
5. Same with `-d "msg!"` -> exit 6 (VER-02)

## E2E-2  ML-KEM-768 key generation and export
1. `qv key generate -a ml-kem-768 kem-alice` -> exit 0 (INV-15, **not integrated**)
2. `qv key export-public kem-alice` -> complete PEM, 1184-byte key, unique per key ID (KEM-02..04)
3. `qv key export-private kem-alice -a ml-kem-768` -> KEM secret key or exit 7, never a DSA key (KEM-09)
4. `qv key rotate -a ml-kem-768` -> exit 0; `-a rsa-2048` -> exit 2 (KEM-07/08)

## E2E-3  Release signing pipeline
1. `qv sign app.tar.gz -k rel -o app.tar.gz.sig` -> exit 0 (DSA-06)
2. `qv verify app.tar.gz -k rel` -> auto-detects `.sig`, exit 0 (VER-07)
3. Modify `app.tar.gz` -> verify exit 6
4. `SIG=$(qv sign -k rel -d m --raw); echo "$SIG" | qv verify -k rel -d m -s -` -> exit 0

## E2E-4  Signature negative matrix
Wrong key (VER-04), bit flip (VER-03), truncation (VER-10), context mismatch (VER-05), algorithm mismatch (VER-06): all non-zero, integrity failures exit 6.

## E2E-5  Secret storage round trip (encryption/decryption)
1. `qv secret put app/db -v "S3cr3t"` -> exit 0, value not echoed (ENC-01, SEC-11)
2. `qv secret get app/db` -> prints `S3cr3t` (ENC-02, **fails: hardcoded value**)
3. `qv secret get does/not/exist` -> exit 4 (ENC-03)
4. `qv secret put app/f -F file.txt` -> payload_bytes equals file size (ENC-04); missing file -> exit 2 (ENC-05)
5. `qv secret list` -> includes `app/db` (ENC-07)
6. Stored data on disk is an envelope with fresh IV per write (ENC-10)

## E2E-6  File encryption CLI
1. `qv encrypt -k kem-alice -i plain.txt -o plain.qv` -> envelope written (ENC-12, **not integrated**)
2. `qv decrypt -k kem-alice -i plain.qv` -> original bytes; tampered envelope -> exit 6 (ENC-13)

## E2E-7  Error handling
ERR-01..ERR-20: missing payload/key/signature, unknown command/option, bad algorithm, key-ID injection, path traversal, missing file, bad base64, oversize context, invalid secret path/TTL, bad Shamir threshold, structured JSON/YAML errors, double-stdin. All expect exit 2.

## E2E-8  Sensitive output
SEC-01..SEC-13: sign output in text/JSON/YAML/verbose never contains private key bytes; corrupted-key errors don't echo the key; `key status` and `--metadata-only` show metadata only; `export-private` requires auth (SEC-08); public key must not allow forgery (SEC-10).

## E2E-9  Smoke
CMD-01..CMD-08: `status`, `version`, `audit verify`, `policy list`, `identity list`, `mount list`, `auth status`, JSON status.
