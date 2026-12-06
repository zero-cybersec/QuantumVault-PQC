use fuser::{
    FileAttr, FileType, Filesystem, ReplyAttr, ReplyCreate, ReplyData,
    ReplyDirectory, ReplyEntry, ReplyOpen, ReplyWrite, Request, TimeOrNow
};
use libc::{EEXIST, EIO, ENOENT};
use std::{
    collections::hash_map::DefaultHasher,
    ffi::{OsStr, OsString},
    fs::{self, OpenOptions},
    hash::{Hash, Hasher},
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const TTL: Duration = Duration::from_secs(1);
const DATA_DIR: &str = "/root/.quantumvault/data";
const KEY_FILE: &str = "/root/.quantumvault/master.key";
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
    ) -> i32;

    fn qv_aes256gcm_decrypt(
        key: *const u8,
        nonce: *const u8,
        ciphertext: *const u8,
        ciphertext_len: usize,
        tag: *const u8,
        plaintext: *mut u8,
    ) -> i32;
}

fn random_bytes(buf: &mut [u8]) -> Result<(), i32> {
    let mut done = 0;
    while done < buf.len() {
        let n = unsafe {
            libc::getrandom(
                buf[done..].as_mut_ptr() as *mut libc::c_void,
                buf.len() - done,
                0,
            )
        };
        if n <= 0 {
            return Err(EIO);
        }
        done += n as usize;
    }
    Ok(())
}

fn load_key() -> Result<[u8; 32], i32> {
    fs::create_dir_all("/root/.quantumvault").map_err(|_| EIO)?;

    if Path::new(KEY_FILE).exists() {
        let bytes = fs::read(KEY_FILE).map_err(|_| EIO)?;
        if bytes.len() != 32 {
            return Err(EIO);
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(&bytes);
        return Ok(key);
    }

    let mut key = [0u8; 32];
    random_bytes(&mut key)?;

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(KEY_FILE)
        .map_err(|_| EIO)?;

    use std::io::Write;
    file.write_all(&key).map_err(|_| EIO)?;
    file.sync_all().map_err(|_| EIO)?;
    Ok(key)
}

fn encrypt_data(plain: &[u8]) -> Result<Vec<u8>, i32> {
    let key = load_key()?;
    let mut nonce = [0u8; NONCE_SIZE];
    random_bytes(&mut nonce)?;

    let mut ciphertext = vec![0u8; plain.len()];
    let mut tag = [0u8; TAG_SIZE];

    let result = unsafe {
        qv_aes256gcm_encrypt(
            key.as_ptr(),
            nonce.as_ptr(),
            plain.as_ptr(),
            plain.len(),
            ciphertext.as_mut_ptr(),
            tag.as_mut_ptr(),
        )
    };

    if result != 0 {
        return Err(EIO);
    }

    let mut output = Vec::with_capacity(NONCE_SIZE + TAG_SIZE + ciphertext.len());
    output.extend_from_slice(&nonce);
    output.extend_from_slice(&tag);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

fn decrypt_data(blob: &[u8]) -> Result<Vec<u8>, i32> {
    if blob.len() < NONCE_SIZE + TAG_SIZE {
        return Err(EIO);
    }

    let key = load_key()?;
    let nonce = &blob[..NONCE_SIZE];
    let tag = &blob[NONCE_SIZE..NONCE_SIZE + TAG_SIZE];
    let ciphertext = &blob[NONCE_SIZE + TAG_SIZE..];

    let mut plaintext = vec![0u8; ciphertext.len()];
    let result = unsafe {
        qv_aes256gcm_decrypt(
            key.as_ptr(),
            nonce.as_ptr(),
            ciphertext.as_ptr(),
            ciphertext.len(),
            tag.as_ptr(),
            plaintext.as_mut_ptr(),
        )
    };

    if result != 0 {
        plaintext.fill(0);
        return Err(EIO);
    }

    Ok(plaintext)
}

fn encode_name(name: &OsStr) -> String {
    let mut result = String::new();
    for byte in name.as_bytes() {
        result.push_str(&format!("{byte:02x}"));
    }
    result
}

fn decode_name(encoded: &str) -> Option<OsString> {
    if encoded.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(encoded.len() / 2);
    for i in (0..encoded.len()).step_by(2) {
        bytes.push(u8::from_str_radix(&encoded[i..i + 2], 16).ok()?);
    }
    Some(OsString::from(String::from_utf8(bytes).ok()?))
}

fn inode(name: &OsStr) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.as_bytes().hash(&mut hasher);
    hasher.finish().max(2)
}

fn backing_path(name: &OsStr) -> PathBuf {
    Path::new(DATA_DIR).join(encode_name(name))
}

fn save_encrypted(name: &OsStr, data: &[u8]) -> Result<(), i32> {
    fs::create_dir_all(DATA_DIR).map_err(|_| EIO)?;
    let encrypted = encrypt_data(data)?;
    let path = backing_path(name);
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));

    fs::write(&temp, encrypted).map_err(|_| EIO)?;
    fs::rename(&temp, &path).map_err(|_| EIO)?;
    Ok(())
}

fn load_decrypted(name: &OsStr) -> Result<Vec<u8>, i32> {
    let blob = fs::read(backing_path(name)).map_err(|_| ENOENT)?;
    decrypt_data(&blob)
}

pub struct VaultFS;

impl VaultFS {
    pub fn new() -> Self {
        fs::create_dir_all(DATA_DIR).expect("Cannot create QuantumVault data directory");
        load_key().expect("Cannot load or create QuantumVault master key");
        Self
    }

    fn attr(ino: u64, size: u64, kind: FileType) -> FileAttr {
        FileAttr {
            ino,
            size,
            blocks: (size + 511) / 512,
            atime: SystemTime::now(),
            mtime: SystemTime::now(),
            ctime: SystemTime::now(),
            crtime: SystemTime::now(),
            kind,
            perm: if kind == FileType::Directory { 0o700 } else { 0o600 },
            nlink: 1,
            uid: unsafe { libc::getuid() },
            gid: unsafe { libc::getgid() },
            rdev: 0,
            blksize: 4096,
            flags: 0,
        }
    }
}

impl Filesystem for VaultFS {
    fn lookup(
        &mut self,
        _req: &Request<'_>,
        parent: u64,
        name: &OsStr,
        reply: ReplyEntry,
    ) {
        if parent != 1 {
            reply.error(ENOENT);
            return;
        }

        match load_decrypted(name) {
            Ok(data) => {
                let attr = Self::attr(
                    inode(name),
                    data.len() as u64,
                    FileType::RegularFile,
                );
                reply.entry(&TTL, &attr, 0);
            }
            Err(error) => reply.error(error),
        }
    }

    fn getattr(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        reply: ReplyAttr,
    ) {
        if ino == 1 {
            reply.attr(
                &TTL,
                &Self::attr(1, 0, FileType::Directory),
            );
            return;
        }

        let entries = match fs::read_dir(DATA_DIR) {
            Ok(entries) => entries,
            Err(_) => {
                reply.error(ENOENT);
                return;
            }
        };

        for entry in entries.flatten() {
            let encoded = entry.file_name().to_string_lossy().into_owned();
            if let Some(name) = decode_name(&encoded) {
                if inode(&name) == ino {
                    match load_decrypted(&name) {
                        Ok(data) => {
                            reply.attr(
                                &TTL,
                                &Self::attr(ino, data.len() as u64, FileType::RegularFile),
                            );
                            return;
                        }
                        Err(error) => {
                            reply.error(error);
                            return;
                        }
                    }
                }
            }
        }
        reply.error(ENOENT);
    }

    fn readdir(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _fh: u64,
        offset: i64,
        mut reply: ReplyDirectory,
    ) {
        if ino != 1 {
            reply.error(ENOENT);
            return;
        }

        let mut entries: Vec<(u64, FileType, OsString)> = vec![
            (1, FileType::Directory, OsString::from(".")),
            (1, FileType::Directory, OsString::from("..")),
        ];

        if let Ok(files) = fs::read_dir(DATA_DIR) {
            for file in files.flatten() {
                let encoded = file.file_name().to_string_lossy().into_owned();
                if let Some(name) = decode_name(&encoded) {
                    if load_decrypted(&name).is_ok() {
                        entries.push((inode(&name), FileType::RegularFile, name));
                    }
                }
            }
        }

        for (index, (entry_ino, kind, name)) in entries.iter().enumerate() {
            let current = index as i64;
            if current < offset {
                continue;
            }
            if reply.add(*entry_ino, current + 1, *kind, name) {
                break;
            }
        }
        reply.ok();
    }

    fn open(
        &mut self,
        _req: &Request<'_>,
        _ino: u64,
        _flags: i32,
        reply: ReplyOpen,
    ) {
        reply.opened(0, 0);
    }

    fn setattr(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _mode: Option<u32>,
        _uid: Option<u32>,
        _gid: Option<u32>,
        size: Option<u64>,
        _atime: Option<TimeOrNow>,
        _mtime: Option<TimeOrNow>,
        _ctime: Option<SystemTime>,
        _fh: Option<u64>,
        _crtime: Option<SystemTime>,
        _chgtime: Option<SystemTime>,
        _bkuptime: Option<SystemTime>,
        _flags: Option<u32>,
        reply: ReplyAttr,
    ) {
        if ino == 1 {
            let attr = Self::attr(1, 0, FileType::Directory);
            reply.attr(&TTL, &attr);
            return;
        }

        let entries = match fs::read_dir(DATA_DIR) {
            Ok(entries) => entries,
            Err(_) => {
                reply.error(EIO);
                return;
            }
        };

        for entry in entries.flatten() {
            let filename = entry.file_name();
            let encoded = filename.to_string_lossy();

            if let Some(name) = decode_name(&encoded) {
                if inode(&name) == ino {
                    let Some(new_size) = size else {
                        reply.error(EIO);
                        return;
                    };

                    match load_decrypted(&name) {
                        Ok(mut data) => {
                            data.resize(new_size as usize, 0);

                            if save_encrypted(&name, &data).is_err() {
                                reply.error(EIO);
                                return;
                            }

                            let attr = Self::attr(
                                ino,
                                data.len() as u64,
                                FileType::RegularFile,
                            );
                            reply.attr(&TTL, &attr);
                            return;
                        }
                        Err(_) => {
                            reply.error(EIO);
                            return;
                        }
                    }
                }
            }
        }

        reply.error(ENOENT);
    }

    fn unlink(
        &mut self,
        _req: &Request<'_>,
        parent: u64,
        name: &OsStr,
        reply: fuser::ReplyEmpty,
    ) {
        if parent != 1 {
            reply.error(ENOENT);
            return;
        }

        let path = backing_path(name);

        match fs::remove_file(path) {
            Ok(()) => reply.ok(),
            Err(error) => {
                reply.error(error.raw_os_error().unwrap_or(EIO));
            }
        }
    }

    fn mknod(
        &mut self,
        _req: &Request<'_>,
        parent: u64,
        name: &OsStr,
        _mode: u32,
        _umask: u32,
        _rdev: u32,
        reply: ReplyEntry,
    ) {
        if parent != 1 {
            reply.error(ENOENT);
            return;
        }

        if backing_path(name).exists() {
            reply.error(EEXIST);
            return;
        }

        match save_encrypted(name, &[]) {
            Ok(()) => {
                let attr = Self::attr(inode(name), 0, FileType::RegularFile);
                reply.entry(&TTL, &attr, 0);
            }
            Err(error) => reply.error(error),
        }
    }

    fn create(
        &mut self,
        _req: &Request<'_>,
        parent: u64,
        name: &OsStr,
        _mode: u32,
        _umask: u32,
        _flags: i32,
        reply: ReplyCreate,
    ) {
        if parent != 1 {
            reply.error(ENOENT);
            return;
        }
        if backing_path(name).exists() {
            reply.error(EEXIST);
            return;
        }

        match save_encrypted(name, &[]) {
            Ok(()) => {
                let attr = Self::attr(inode(name), 0, FileType::RegularFile);
                reply.created(&TTL, &attr, 0, 0, 0);
            }
            Err(error) => reply.error(error),
        }
    }

    fn read(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _fh: u64,
        offset: i64,
        size: u32,
        _flags: i32,
        _lock_owner: Option<u64>,
        reply: ReplyData,
    ) {
        let entries = match fs::read_dir(DATA_DIR) {
            Ok(entries) => entries,
            Err(_) => {
                reply.error(EIO);
                return;
            }
        };

        for entry in entries.flatten() {
            let encoded = entry.file_name().to_string_lossy().into_owned();
            if let Some(name) = decode_name(&encoded) {
                if inode(&name) == ino {
                    match load_decrypted(&name) {
                        Ok(data) => {
                            let start = offset.max(0) as usize;
                            let end = std::cmp::min(
                                start.saturating_add(size as usize),
                                data.len(),
                            );
                            if start >= data.len() {
                                reply.data(&[]);
                            } else {
                                reply.data(&data[start..end]);
                            }
                            return;
                        }
                        Err(error) => {
                            reply.error(error);
                            return;
                        }
                    }
                }
            }
        }
        reply.error(ENOENT);
    }

    fn write(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _fh: u64,
        offset: i64,
        data: &[u8],
        _write_flags: u32,
        _flags: i32,
        _lock_owner: Option<u64>,
        reply: ReplyWrite,
    ) {
        let entries = match fs::read_dir(DATA_DIR) {
            Ok(entries) => entries,
            Err(_) => {
                reply.error(EIO);
                return;
            }
        };

        for entry in entries.flatten() {
            let encoded = entry.file_name().to_string_lossy().into_owned();
            if let Some(name) = decode_name(&encoded) {
                if inode(&name) == ino {
                    let mut content = match load_decrypted(&name) {
                        Ok(data) => data,
                        Err(error) => {
                            reply.error(error);
                            return;
                        }
                    };

                    let start = offset.max(0) as usize;
                    if start > 16 * 1024 * 1024
                        || start.saturating_add(data.len()) > 16 * 1024 * 1024
                    {
                        reply.error(EIO);
                        return;
                    }

                    if content.len() < start + data.len() {
                        content.resize(start + data.len(), 0);
                    }
                    content[start..start + data.len()].copy_from_slice(data);

                    match save_encrypted(&name, &content) {
                        Ok(()) => reply.written(data.len() as u32),
                        Err(error) => reply.error(error),
                    }
                    return;
                }
            }
        }
        reply.error(ENOENT);
    }
}
