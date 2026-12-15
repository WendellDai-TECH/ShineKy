// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Backup container: `manifest.json` + `data/*` + `packages/*.skpack`, zipped,
//! optionally encrypted with a password (Argon2id → AES-256-GCM).
//!
//! Format (little-endian on the wire for the header fields):
//!
//! ```text
//! magic   "SKBK"            4 bytes
//! version u8                1 byte    = 2
//! flags   u8                1 byte    bit0 = encrypted
//! salt    [u8; 16]          16 bytes  Argon2id salt (zeros when plain)
//! nonce   [u8; 12]          12 bytes  AES-GCM nonce (zeros when plain)
//! argon_m u32               4 bytes   memory KiB (0 when plain)
//! argon_t u32               4 bytes   iterations (0 when plain)
//! argon_p u32               4 bytes   parallelism (0 when plain)
//! body    …                 rest      zip (plain) or ciphertext+tag (encrypted)
//! ```
//! The zip is built with the `zip` crate and never touches disk until written.

use std::io::{Cursor, Read, Write};
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::Aes256Gcm;
use argon2::Argon2;
use base64::Engine;
use getrandom::getrandom;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::{ZipArchive, ZipWriter};

pub const MAGIC: &[u8; 4] = b"SKBK";
pub const FORMAT_VERSION: u8 = 2;
const FLAG_ENCRYPTED: u8 = 0x01;
const ARGON_M_KIB: u32 = 64 * 1024;
const ARGON_T: u32 = 3;
const ARGON_P: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackupManifest {
    pub format: u8,
    pub app_version: String,
    pub created_at: i64,
    pub encrypted: bool,
    /// What the archive contains, so a restore can explain itself before touching data.
    pub includes: Vec<String>,
    /// Package ids and versions recorded in `data/extensions.json`.
    pub packages: Vec<PackageRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRef {
    pub id: String,
    pub version: String,
    /// True when the `.skpack` body is inside `packages/`.
    pub bundled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackupPayload {
    pub items_json: String,
    pub settings_json: String,
    /// `{ "extensions": [{ id, version, source, fingerprint }], "pockets": [...] }`
    pub extensions_json: String,
    /// `<file name> → bytes` for bundled `.skpack` bodies.
    pub packages: Vec<(String, Vec<u8>)>,
}

/// Derive a 32-byte AES key from a password and raw 16-byte salt (Argon2id).
fn derive_key(
    password: &str,
    salt: &[u8; 16],
    m_kib: u32,
    t: u32,
    p: u32,
) -> Result<[u8; 32], String> {
    let params = argon2::Params::new(m_kib, t, p, Some(32)).map_err(|e| e.to_string())?;
    let argon = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| e.to_string())?;
    Ok(key)
}

#[derive(Debug)]
pub enum BackupError {
    /// Wrong password or corrupted ciphertext.
    Decrypt,
    /// Not a ShineKy backup at all.
    NotBackup,
    /// Recognised header but an unsupported future version.
    Unsupported(u8),
    /// Any other I/O or format failure.
    Other(String),
}

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupError::Decrypt => write!(f, "密码错误或备份文件已损坏"),
            BackupError::NotBackup => write!(f, "不是有效的 ShineKy 备份文件"),
            BackupError::Unsupported(v) => write!(
                f,
                "备份格式版本 {v} 高于当前支持的 {FORMAT_VERSION}，请升级 ShineKy"
            ),
            BackupError::Other(s) => write!(f, "{s}"),
        }
    }
}

pub struct WriteOptions {
    pub app_version: String,
    pub password: Option<String>,
}

/// Build the backup bytes. `payload.packages` is embedded under `packages/`.
pub fn write_backup(payload: &BackupPayload, opts: &WriteOptions) -> Result<Vec<u8>, String> {
    let zip_buf = build_zip(payload)?;
    let created_at = now();
    let packages = read_package_refs(&payload.extensions_json)?;
    let manifest = BackupManifest {
        format: FORMAT_VERSION,
        app_version: opts.app_version.clone(),
        created_at,
        encrypted: opts.password.is_some(),
        includes: {
            let mut v = vec!["items".into(), "settings".into(), "extensions".into()];
            if !payload.packages.is_empty() {
                v.push("packages".into());
            }
            v
        },
        packages,
    };
    // The manifest is written *inside* the zip so the plain header stays small
    // and an encrypted archive reveals nothing about its contents.
    let zip_buf = add_to_zip(
        zip_buf,
        "manifest.json",
        serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;

    let Some(password) = opts.password.as_ref().filter(|p| !p.is_empty()) else {
        let mut out = Vec::with_capacity(41 + zip_buf.len());
        out.extend_from_slice(MAGIC);
        out.push(FORMAT_VERSION);
        out.push(0);
        out.extend_from_slice(&[0u8; 16]);
        out.extend_from_slice(&[0u8; 12]);
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&zip_buf);
        return Ok(out);
    };

    let mut salt_array = [0u8; 16];
    let mut nonce_array = [0u8; 12];
    getrandom(&mut salt_array).map_err(|e| e.to_string())?;
    getrandom(&mut nonce_array).map_err(|e| e.to_string())?;
    let key = derive_key(password, &salt_array, ARGON_M_KIB, ARGON_T, ARGON_P)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let ciphertext = cipher
        .encrypt(&nonce_array.into(), zip_buf.as_slice())
        .map_err(|e| e.to_string())?;

    let mut out = Vec::with_capacity(41 + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.push(FORMAT_VERSION);
    out.push(FLAG_ENCRYPTED);
    out.extend_from_slice(&salt_array);
    out.extend_from_slice(&nonce_array);
    out.extend_from_slice(&ARGON_M_KIB.to_le_bytes());
    out.extend_from_slice(&ARGON_T.to_le_bytes());
    out.extend_from_slice(&ARGON_P.to_le_bytes());
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Peek at the header without decrypting: `(encrypted, needs_password)`.
pub fn probe(bytes: &[u8]) -> Result<(bool, bool), BackupError> {
    if bytes.len() < 41 || &bytes[0..4] != MAGIC {
        return Err(BackupError::NotBackup);
    }
    if bytes[4] != FORMAT_VERSION {
        return Err(BackupError::Unsupported(bytes[4]));
    }
    let encrypted = bytes[5] & FLAG_ENCRYPTED != 0;
    Ok((encrypted, encrypted))
}

pub fn read_backup(
    bytes: &[u8],
    password: Option<&str>,
) -> Result<(BackupManifest, BackupPayload), BackupError> {
    let (encrypted, _) = probe(bytes)?;
    let zip_buf: Vec<u8> = if encrypted {
        let password = password.ok_or(BackupError::Decrypt)?;
        if password.is_empty() {
            return Err(BackupError::Decrypt);
        }
        let salt_array: [u8; 16] = bytes[6..22]
            .try_into()
            .map_err(|_| BackupError::NotBackup)?;
        let nonce_array: [u8; 12] = bytes[22..34]
            .try_into()
            .map_err(|_| BackupError::NotBackup)?;
        let m = u32::from_le_bytes(
            bytes[34..38]
                .try_into()
                .map_err(|_| BackupError::NotBackup)?,
        );
        let t = u32::from_le_bytes(
            bytes[38..42]
                .try_into()
                .map_err(|_| BackupError::NotBackup)?,
        );
        let p = u32::from_le_bytes(
            bytes[42..46]
                .try_into()
                .map_err(|_| BackupError::NotBackup)?,
        );
        let body = &bytes[46..];
        let key = derive_key(password, &salt_array, m, t, p).map_err(|_| BackupError::Decrypt)?;
        let cipher =
            Aes256Gcm::new_from_slice(&key).map_err(|e| BackupError::Other(e.to_string()))?;
        cipher
            .decrypt(&nonce_array.into(), body)
            .map_err(|_| BackupError::Decrypt)?
    } else {
        bytes[41..].to_vec()
    };

    let mut archive = ZipArchive::new(Cursor::new(zip_buf))
        .map_err(|e| BackupError::Other(format!("备份压缩包损坏：{e}")))?;
    let manifest: BackupManifest = {
        let mut f = archive
            .by_name("manifest.json")
            .map_err(|_| BackupError::Other("备份缺少 manifest.json".into()))?;
        let mut s = String::new();
        f.read_to_string(&mut s)
            .map_err(|e| BackupError::Other(e.to_string()))?;
        serde_json::from_str(&s)
            .map_err(|e| BackupError::Other(format!("manifest.json 无效：{e}")))?
    };
    let mut payload = BackupPayload::default();
    payload.items_json = read_entry(&mut archive, "data/items.json")?;
    payload.settings_json = read_entry(&mut archive, "data/settings.json")?;
    payload.extensions_json =
        read_entry(&mut archive, "data/extensions.json").unwrap_or_else(|_| "{}".into());
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| BackupError::Other(e.to_string()))?;
        let name = entry.name().to_string();
        if name.starts_with("packages/") && name.ends_with(".skpack") && !entry.is_dir() {
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .map_err(|e| BackupError::Other(e.to_string()))?;
            payload
                .packages
                .push((name.trim_start_matches("packages/").to_string(), buf));
        }
    }
    Ok((manifest, payload))
}

#[allow(dead_code)]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn read_entry(
    archive: &mut ZipArchive<Cursor<Vec<u8>>>,
    name: &str,
) -> Result<String, BackupError> {
    let mut f = archive
        .by_name(name)
        .map_err(|_| BackupError::Other(format!("备份缺少 {name}")))?;
    let mut s = String::new();
    f.read_to_string(&mut s)
        .map_err(|e| BackupError::Other(e.to_string()))?;
    Ok(s)
}

fn read_package_refs(extensions_json: &str) -> Result<Vec<PackageRef>, String> {
    #[derive(Deserialize)]
    struct Ext {
        #[serde(default)]
        extensions: Vec<ExtEntry>,
    }
    #[derive(Deserialize)]
    struct ExtEntry {
        id: String,
        version: String,
    }
    let ext: Ext = serde_json::from_str(extensions_json).unwrap_or(Ext { extensions: vec![] });
    Ok(ext
        .extensions
        .into_iter()
        .map(|e| PackageRef {
            id: e.id,
            version: e.version,
            bundled: true,
        })
        .collect())
}

fn build_zip(payload: &BackupPayload) -> Result<Vec<u8>, String> {
    let buf = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(buf);
    put_text(&mut zip, "data/items.json", &payload.items_json)?;
    put_text(&mut zip, "data/settings.json", &payload.settings_json)?;
    put_text(&mut zip, "data/extensions.json", &payload.extensions_json)?;
    for (name, bytes) in &payload.packages {
        put_bytes(&mut zip, &format!("packages/{name}"), bytes)?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

fn add_to_zip(zip_buf: Vec<u8>, name: &str, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip_buf)).map_err(|e| e.to_string())?;
    let buf = Cursor::new(Vec::new());
    let mut out = ZipWriter::new(buf);
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.name() == name {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
        put_bytes(&mut out, entry.name(), &data)?;
    }
    put_bytes(&mut out, name, &bytes)?;
    Ok(out.finish().map_err(|e| e.to_string())?.into_inner())
}

fn put_text<W: Write + std::io::Seek>(
    zip: &mut ZipWriter<W>,
    name: &str,
    text: &str,
) -> Result<(), String> {
    put_bytes(zip, name, text.as_bytes())
}

fn put_bytes<W: Write + std::io::Seek>(
    zip: &mut ZipWriter<W>,
    name: &str,
    bytes: &[u8],
) -> Result<(), String> {
    use zip::write::FileOptions;
    zip.start_file(
        name,
        FileOptions::<()>::default().compression_method(zip::CompressionMethod::Deflated),
    )
    .map_err(|e| e.to_string())?;
    zip.write_all(bytes).map_err(|e| e.to_string())
}

/// Convenience for callers that want to hash the on-disk file.
#[allow(dead_code)]
pub fn file_sha256(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取备份文件失败：{e}"))?;
    Ok(sha256_hex(&bytes))
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[allow(dead_code)]
pub fn b64_encode(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> BackupPayload {
        BackupPayload {
            items_json: r#"{"version":3,"items":[{"id":1}]}"#.into(),
            settings_json: r#"{"theme":"dark"}"#.into(),
            extensions_json: r#"{"extensions":[{"id":"app.shineky.encode","version":"0.1.0","source":"store","fingerprint":"AB"}]}"#.into(),
            packages: vec![("app.shineky.encode-0.1.0.skpack".into(), b"PK\x03\x04fake".to_vec())],
        }
    }

    #[test]
    fn plain_roundtrip_preserves_everything() {
        let bytes = write_backup(
            &sample(),
            &WriteOptions {
                app_version: "0.3.0".into(),
                password: None,
            },
        )
        .unwrap();
        assert_eq!(&bytes[0..4], MAGIC);
        assert_eq!(probe(&bytes).unwrap(), (false, false));
        let (manifest, payload) = read_backup(&bytes, None).unwrap();
        assert!(!manifest.encrypted);
        assert_eq!(manifest.packages.len(), 1);
        assert_eq!(payload.items_json, sample().items_json);
        assert_eq!(payload.packages[0].1, b"PK\x03\x04fake");
        assert!(manifest.includes.contains(&"packages".to_string()));
    }

    #[test]
    fn encrypted_roundtrip_requires_the_right_password() {
        let bytes = write_backup(
            &sample(),
            &WriteOptions {
                app_version: "0.3.0".into(),
                password: Some("s3cret".into()),
            },
        )
        .unwrap();
        assert_eq!(probe(&bytes).unwrap(), (true, true));
        assert!(matches!(
            read_backup(&bytes, None),
            Err(BackupError::Decrypt)
        ));
        assert!(matches!(
            read_backup(&bytes, Some("wrong")),
            Err(BackupError::Decrypt)
        ));
        let (manifest, payload) = read_backup(&bytes, Some("s3cret")).unwrap();
        assert!(manifest.encrypted);
        assert_eq!(payload.settings_json, r#"{"theme":"dark"}"#);
        // Encrypted body must not leak file names in plaintext.
        assert!(!bytes.windows(11).any(|w| w == b"items.json"));
    }

    #[test]
    fn rejects_non_backup_and_bad_version() {
        assert!(matches!(probe(b"nope"), Err(BackupError::NotBackup)));
        let mut bad = MAGIC.to_vec();
        bad.push(99);
        bad.extend_from_slice(&[0u8; 40]);
        assert!(matches!(probe(&bad), Err(BackupError::Unsupported(99))));
    }

    #[test]
    fn tampered_ciphertext_fails_cleanly() {
        let mut bytes = write_backup(
            &sample(),
            &WriteOptions {
                app_version: "0.3.0".into(),
                password: Some("s3cret".into()),
            },
        )
        .unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        assert!(matches!(
            read_backup(&bytes, Some("s3cret")),
            Err(BackupError::Decrypt)
        ));
    }
}
