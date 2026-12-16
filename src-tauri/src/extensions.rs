// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Tool extension runtime: install / verify / remove `.skpack` packages,
//! serve their files over `http://ext-asset.localhost/`, and check for updates.
//!
//! Trust model (see docs/应用商店与收纳格-设计方案.md §4 / §7.5):
//! * Official packages are signed by the publisher key embedded in the binary.
//! * Third-party packages carry their own Ed25519 key; the user confirms the
//!   fingerprint on first install and it is pinned in the `extension` table.
//! * Every file is hashed against `manifest.files` before the package is served.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::store::Store;

/// Ed25519 public key of the official ShineKy publisher (raw 32 bytes, hex).
/// The matching private key lives only on the publisher's machine
/// (`~/.shineky/publisher.pem`); it is never committed. Fingerprint:
/// SHA256:BNlfRdGHhFQcEd3PMpWLUTCCsI4t8maTRFUUuFa640g
pub const OFFICIAL_PUBLISHER_KEY: &str =
    "02e08197895ae399fe862305dc1bc069fb431cc389a9714cd988f78a41b95467";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub name: serde_json::Value,
    #[serde(default)]
    pub description: serde_json::Value,
    #[serde(default, alias = "builtAt")]
    pub built_at: Option<String>,
    #[serde(default, alias = "sdkVersion")]
    pub sdk_version: Option<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    pub tools: Vec<ManifestTool>,
    /// file name → sha256 hex
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    #[serde(default, alias = "releaseNotes")]
    pub release_notes: Option<serde_json::Value>,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestTool {
    pub id: String,
    pub name: serde_json::Value,
    pub description: serde_json::Value,
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Icon for this tool. Three forms are accepted, tried in order:
    /// a Lucide icon name (`binary`), a package-relative path
    /// (`assets/icon-foo.svg`), or an inline `<svg>` string.
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureFile {
    pub algorithm: String,
    /// camelCase in the SDK (`publicKey`); snake_case accepted too.
    #[serde(alias = "publicKey", rename = "public_key")]
    pub public_key: String,
    pub signature: String,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub signed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstalledPackage {
    pub id: String,
    pub version: String,
    pub source: String,
    pub state: String,
    pub fingerprint: Option<String>,
    pub manifest: Option<Manifest>,
    pub installed_at: i64,
    /// Tool ids that currently have a launcher item pointing at them.
    pub placed_tools: Vec<String>,
    /// Categories the package's pocket is shown in (owner first). Empty when
    /// the package has not been placed yet.
    #[serde(default)]
    pub pocket_categories: Vec<String>,
    pub directory: String,
    pub bytes: usize,
    pub has_update: bool,
    pub latest_version: Option<String>,
    pub release_notes: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct InstallResult {
    pub package: InstalledPackage,
    /// True when the user must confirm the fingerprint before the package is trusted.
    pub needs_trust: bool,
    pub fingerprint: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InstallRequest {
    /// Path to a `.skpack` on disk (store download or user-chosen file).
    pub path: String,
    /// `store` or `import`.
    pub source: Option<String>,
    /// User-confirmed fingerprint (hex) for third-party packages.
    pub trusted_fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogTool {
    pub id: String,
    #[serde(default)]
    pub name: serde_json::Value,
    #[serde(default)]
    pub description: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub version: String,
    pub name: serde_json::Value,
    pub description: serde_json::Value,
    pub license: Option<String>,
    pub price: Option<f64>,
    pub size: Option<u64>,
    pub url: Option<String>,
    pub sha256: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    /// Tool list published in the catalog so the store can preview a package
    /// before it is installed.
    #[serde(default)]
    pub tools: Vec<CatalogTool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Catalog {
    pub version: u32,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub packages: Vec<CatalogEntry>,
}

pub fn extensions_dir() -> Result<PathBuf, String> {
    let dir = Store::data_dir()?.join("extensions");
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建扩展目录：{e}"))?;
    Ok(dir)
}

fn pkg_dir(id: &str, version: &str) -> Result<PathBuf, String> {
    if !valid_id(id) || !valid_version(version) {
        return Err("扩展 id 或版本号格式无效".into());
    }
    Ok(extensions_dir()?.join(format!("{id}-{version}")))
}

fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

/// A relative path inside a package must be a plain, single-tree relative path.
/// Rejects traversal (`..`), separators at the root, back-slashes, and Windows
/// drive/UNC prefixes (`C:`, `\\?\`, `\\server`), which `Path::join` would
/// otherwise treat as absolute and escape the package directory.
fn safe_rel_path(rel: &str) -> bool {
    if rel.is_empty() || rel.len() > 512 {
        return false;
    }
    if rel.starts_with('/') || rel.starts_with('\\') || rel.contains('\\') {
        return false;
    }
    if rel.contains("..") || rel.contains(':') || rel.contains('\0') {
        return false;
    }
    rel.split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

fn valid_version(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.split('.').count() == 3
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// Canonical JSON used by the signing tool (sorted keys, no whitespace).
fn canonical_json(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(k).unwrap(),
                        canonical_json(&map[k])
                    )
                })
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        serde_json::Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical_json).collect::<Vec<_>>().join(",")
        ),
        // serde_json renders `29.0` where JS `JSON.stringify` renders `29`;
        // signatures are produced by the JS SDK, so match its number format.
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f.abs() < 1e21 {
                    return format!("{}", f as i64);
                }
                format!("{f}")
            } else {
                n.to_string()
            }
        }
        other => serde_json::to_string(other).unwrap(),
    }
}

fn short_fp(hex: &str) -> String {
    let d = Sha256::digest(hex.as_bytes());
    let b = d.iter().map(|x| format!("{x:02X}")).collect::<String>();
    format!("{} {}", &b[0..8], &b[8..16])
}

/// Verify an Ed25519 signature over `manifest` (minus nothing: the SDK signs the
/// manifest *without* `files` hashed? No — it signs the full manifest as written).
pub fn verify_signature(manifest: &serde_json::Value, sig: &SignatureFile) -> Result<bool, String> {
    if sig.algorithm != "ed25519" {
        return Err(format!("不支持的签名算法 {}", sig.algorithm));
    }
    let pk = hex_decode(&sig.public_key).ok_or("公钥格式无效")?;
    if pk.len() != 32 {
        return Err("公钥长度无效".into());
    }
    let signature = hex_decode(&sig.signature).ok_or("签名格式无效")?;
    if signature.len() != 64 {
        return Err("签名长度无效".into());
    }
    let payload = canonical_json(manifest);
    let key = ed25519_dalek::VerifyingKey::from_bytes(&pk.try_into().unwrap())
        .map_err(|_| "无法解析公钥")?;
    let Ok(sig) = ed25519_dalek::Signature::from_slice(&signature) else {
        return Err("签名解析失败".into());
    };
    Ok(key.verify_strict(payload.as_bytes(), &sig).is_ok())
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Read + validate a `.skpack`. Returns the manifest, signature, and file map.
pub fn inspect(
    path: &Path,
) -> Result<(Manifest, Option<SignatureFile>, BTreeMap<String, Vec<u8>>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取扩展包失败：{e}"))?;
    let file = std::io::Cursor::new(bytes);
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("扩展包不是有效的 zip：{e}"))?;
    let manifest_bytes = read_zip_entry(&mut zip, "manifest.json")?;
    let manifest_value: serde_json::Value =
        serde_json::from_slice(&manifest_bytes).map_err(|e| format!("manifest.json 无效：{e}"))?;
    let manifest: Manifest = serde_json::from_value(manifest_value.clone())
        .map_err(|e| format!("manifest 字段缺失：{e}"))?;
    if !valid_id(&manifest.id) || !valid_version(&manifest.version) {
        return Err(format!(
            "扩展 id「{}」或版本「{}」格式无效",
            manifest.id, manifest.version
        ));
    }
    let signature = match read_zip_entry(&mut zip, "signature.json") {
        Ok(b) => Some(
            serde_json::from_slice::<SignatureFile>(&b)
                .map_err(|e| format!("signature.json 无效：{e}"))?,
        ),
        Err(_) => None,
    };
    let mut files = BTreeMap::new();
    let mut total_bytes: u64 = 0;
    if zip.len() > 4096 {
        return Err("扩展包内文件数量过多".into());
    }
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        if entry.is_dir()
            || name.ends_with('/')
            || name == "manifest.json"
            || name == "signature.json"
        {
            continue;
        }
        if !safe_rel_path(&name) {
            return Err(format!("扩展包含不安全的路径：{name}"));
        }
        // Zip-bomb guard: inspect() runs before signature verification, so an
        // untrusted archive must never be able to exhaust memory.
        const MAX_TOTAL: u64 = 64 * 1024 * 1024;
        const MAX_ENTRY: u64 = 32 * 1024 * 1024;
        if entry.compressed_size() > MAX_ENTRY {
            return Err(format!("扩展文件 {name} 过大"));
        }
        let mut buf = Vec::new();
        let mut limited = (&mut entry).take(MAX_ENTRY + 1);
        limited.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        if buf.len() as u64 > MAX_ENTRY {
            return Err(format!("扩展文件 {name} 过大"));
        }
        total_bytes += buf.len() as u64;
        if total_bytes > MAX_TOTAL {
            return Err("扩展包解压后体积过大".into());
        }
        files.insert(name, buf);
    }
    for (name, expected) in &manifest.files {
        let actual = files
            .get(name)
            .map(|b| hex(&Sha256::digest(b)))
            .ok_or_else(|| format!("扩展缺少文件 {name}"))?;
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(format!("扩展文件 {name} 哈希不匹配，包已损坏或被篡改"));
        }
    }
    Ok((manifest, signature, files))
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|x| format!("{x:02x}")).collect()
}

fn read_zip_entry<R: std::io::Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
) -> Result<Vec<u8>, String> {
    let mut entry = zip.by_name(name).map_err(|_| format!("扩展缺少 {name}"))?;
    let mut buf = Vec::new();
    entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

/// Install from a `.skpack` file. Extracts into `extensions/<id>-<version>/`.
/// Rejects unsigned packages and signatures that do not verify.
/// The manifest exactly as stored in the archive. Signatures are verified over
/// this value's canonical form — never over a re-serialised struct, whose field
/// order / renames would differ from what the signing tool produced.
pub fn manifest_raw(path: &Path) -> Result<serde_json::Value, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取扩展包失败：{e}"))?;
    let file = std::io::Cursor::new(bytes);
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let raw = read_zip_entry(&mut zip, "manifest.json")?;
    serde_json::from_slice(&raw).map_err(|e| format!("manifest.json 无效：{e}"))
}

pub fn install(state: &Store, req: &InstallRequest) -> Result<InstallResult, String> {
    let path = Path::new(&req.path);
    let (manifest, signature, files) = inspect(path)?;
    let Some(sig) = signature else {
        return Err(
            "扩展包没有签名，无法安装。请用官方商店或让开发者用 @shineky/tool-sdk 签名".into(),
        );
    };
    let manifest_value = manifest_raw(path)?;
    if !verify_signature(&manifest_value, &sig)? {
        return Err("签名校验失败：扩展包被篡改或不是该开发者的版本".into());
    }
    let fp = short_fp(&sig.public_key);
    let is_official = sig.public_key.eq_ignore_ascii_case(OFFICIAL_PUBLISHER_KEY);

    // Trust gate: official key is always trusted; third-party must match a pinned
    // fingerprint or the one the user just confirmed.
    let pinned = state.extension_fingerprint(&manifest.id)?;
    let trusted = if is_official {
        true
    } else if let Some(p) = pinned.as_deref() {
        p.eq_ignore_ascii_case(&sig.public_key)
    } else if let Some(user) = req.trusted_fingerprint.as_deref() {
        user.eq_ignore_ascii_case(&fp) || user.eq_ignore_ascii_case(&sig.public_key)
    } else {
        false
    };
    if !trusted {
        return Ok(InstallResult {
            needs_trust: true,
            fingerprint: Some(fp),
            package: InstalledPackage {
                id: manifest.id.clone(),
                version: manifest.version.clone(),
                source: req.source.clone().unwrap_or_else(|| "import".into()),
                state: "untrusted".into(),
                fingerprint: Some(sig.public_key.clone()),
                manifest: Some(manifest),
                installed_at: 0,
                placed_tools: vec![],
                pocket_categories: vec![],
                directory: String::new(),
                bytes: 0,
                has_update: false,
                latest_version: None,
                release_notes: None,
            },
        });
    }

    let dir = pkg_dir(&manifest.id, &manifest.version)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("清理旧版本失败：{e}"))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建扩展目录：{e}"))?;
    let mut total = 0usize;
    for (name, bytes) in &files {
        let target = dir.join(name);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("无法创建目录：{e}"))?;
        }
        std::fs::write(&target, bytes).map_err(|e| format!("写入扩展文件失败：{e}"))?;
        total += bytes.len();
    }
    // manifest.json is excluded from `files` (it is the hash table itself) but
    // `serve()` needs it on disk to detect tampering, so write it explicitly.
    std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest_value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("写入 manifest.json 失败：{e}"))?;
    // Keep the original archive next to the extracted files so backups can re-bundle it.
    let archive = dir.with_extension("skpack");
    if path != archive {
        std::fs::copy(path, &archive).map_err(|e| format!("保存扩展包副本失败：{e}"))?;
    }

    // Remove other installed versions of the same id (one version per id).
    let current_dir = format!("{}-{}", manifest.id, manifest.version);
    let current_archive = format!("{current_dir}.skpack");
    for p in paths_of(&manifest.id)? {
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == current_dir || name == current_archive {
            continue;
        }
        if p.is_dir() {
            let _ = std::fs::remove_dir_all(&p);
        } else {
            let _ = std::fs::remove_file(&p);
        }
    }

    let manifest_json = manifest_value.to_string();
    state.upsert_extension_record(&serde_json::json!({
        "id": manifest.id,
        "version": manifest.version,
        "source": req.source.clone().unwrap_or_else(|| "import".into()),
        "fingerprint": sig.public_key,
        "state": "ok",
        "manifest": manifest_value,
    }))?;
    let _ = manifest_json;
    Ok(InstallResult {
        needs_trust: false,
        fingerprint: Some(fp),
        package: InstalledPackage {
            id: manifest.id.clone(),
            version: manifest.version.clone(),
            source: req.source.clone().unwrap_or_else(|| "import".into()),
            state: "ok".into(),
            fingerprint: Some(sig.public_key),
            manifest: Some(manifest),
            installed_at: now(),
            placed_tools: vec![],
            pocket_categories: vec![],
            directory: dir.to_string_lossy().into_owned(),
            bytes: total,
            has_update: false,
            latest_version: None,
            release_notes: None,
        },
    })
}

/// Paths under `extensions/` that belong to `id`: the current/other version
/// directories and their `.skpack` archives. Compares full file names so a
/// version like `0.1.0` is not split at the last `.0`.
fn paths_of(id: &str) -> Result<Vec<PathBuf>, String> {
    let prefix = format!("{id}-");
    let mut out = Vec::new();
    for e in std::fs::read_dir(extensions_dir()?)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == id || name.starts_with(&prefix) {
            out.push(p);
        }
    }
    Ok(out)
}

pub fn uninstall(state: &Store, id: &str) -> Result<usize, String> {
    if !valid_id(id) {
        return Err("扩展 id 无效".into());
    }
    let removed = state.remove_extension_items(id)?;
    let mut dirs = 0;
    for p in paths_of(id)? {
        if p.is_dir() {
            std::fs::remove_dir_all(&p).map_err(|e| format!("删除扩展目录失败：{e}"))?;
            dirs += 1;
        } else {
            let _ = std::fs::remove_file(&p);
        }
    }
    state.delete_extension_record(id)?;
    Ok(removed + dirs)
}

/// Serve a file from an installed package. Resolves `<pkgDir>/<rel>` after
/// verifying the hash still matches (detects on-disk tampering).
pub fn serve(pkg_id: &str, version: &str, rel: &str) -> Result<(Vec<u8>, &'static str), String> {
    if !safe_rel_path(rel) {
        return Err("非法路径".into());
    }
    let dir = pkg_dir(pkg_id, version)?;
    let file = dir.join(rel);
    let bytes = std::fs::read(&file).map_err(|_| "扩展文件不存在".to_string())?;
    let manifest_path = dir.join("manifest.json");
    if manifest_path.exists() {
        let m: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&manifest_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        if let Some(expected) = m["files"].get(rel).and_then(|v| v.as_str()) {
            if !hex(&Sha256::digest(&bytes)).eq_ignore_ascii_case(expected) {
                return Err("扩展文件哈希不匹配，请重新安装".into());
            }
        }
    }
    let mime = match Path::new(rel).extension().and_then(|e| e.to_str()) {
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    Ok((bytes, mime))
}

/// Bare import specifiers are rewritten by the build tool; the host only needs
/// to map the SDK entry and `vue` so packages share one runtime instance.
#[allow(dead_code)]
pub fn shared_module_url(name: &str) -> Option<&'static str> {
    match name {
        "vue" => Some("http://ext-asset.localhost/_shared/vue/index.js"),
        "@shineky/tool-sdk" | "@shineky/runtime" => {
            Some("http://ext-asset.localhost/_shared/sdk/index.js")
        }
        _ => None,
    }
}

pub fn list_installed(state: &Store) -> Result<Vec<InstalledPackage>, String> {
    let records = state.list_extensions()?;
    let placed = state.extension_placed_tools()?;
    let pocket_cats = state.extension_pocket_categories()?;
    let mut out = Vec::new();
    for r in records {
        let id = r["id"].as_str().unwrap_or("").to_string();
        let version = r["version"].as_str().unwrap_or("").to_string();
        let manifest: Option<Manifest> = r["manifest"].as_object().and_then(|m| {
            let mut v = serde_json::Value::Object(m.clone());
            if let Some(o) = v.as_object_mut() {
                o.remove("files");
            }
            serde_json::from_value(v).ok()
        });
        let dir = pkg_dir(&id, &version).ok();
        let bytes = dir.as_ref().map(|d| dir_size(d)).unwrap_or(0);
        out.push(InstalledPackage {
            placed_tools: placed.get(&id).cloned().unwrap_or_default(),
            pocket_categories: pocket_cats.get(&id).cloned().unwrap_or_default(),
            state: r["state"].as_str().unwrap_or("ok").into(),
            source: r["source"].as_str().unwrap_or("import").into(),
            fingerprint: r["fingerprint"].as_str().map(str::to_string),
            installed_at: r["installed_at"].as_i64().unwrap_or(0),
            directory: dir
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default(),
            has_update: false,
            latest_version: None,
            release_notes: None,
            bytes,
            version,
            manifest,
            id,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

fn dir_size(p: &Path) -> usize {
    let mut n = 0;
    if let Ok(entries) = std::fs::read_dir(p) {
        for e in entries.flatten() {
            let path = e.path();
            if path.is_dir() {
                n += dir_size(&path);
            } else if let Ok(md) = e.metadata() {
                n += md.len() as usize;
            }
        }
    }
    n
}

/// Compare SemVer `a > b`. Tolerates missing parts (treats as 0).
pub fn version_newer(a: &str, b: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        let core = s.split('-').next().unwrap_or(s);
        core.split('.').map(|p| p.parse().unwrap_or(0)).collect()
    };
    let (va, vb) = (parse(a), parse(b));
    for i in 0..3 {
        let x = va.get(i).copied().unwrap_or(0);
        let y = vb.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// Mark packages that have a newer version in the catalog.
pub fn attach_updates(state: &Store, catalog: &Catalog) -> Result<Vec<InstalledPackage>, String> {
    let mut list = list_installed(state)?;
    for pkg in list.iter_mut() {
        if let Some(entry) = catalog.packages.iter().find(|p| p.id == pkg.id) {
            if version_newer(&entry.version, &pkg.version) {
                pkg.has_update = true;
                pkg.latest_version = Some(entry.version.clone());
            }
        }
    }
    Ok(list)
}

/// Read the catalog from disk (fetched by `store_fetch_catalog`).
pub fn load_catalog() -> Result<Catalog, String> {
    let path = Store::data_dir()?.join("store").join("catalog.json");
    let bytes = std::fs::read(&path).map_err(|_| "尚未获取商店目录".to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| format!("商店目录无效：{e}"))
}

pub fn save_catalog(c: &Catalog) -> Result<(), String> {
    let dir = Store::data_dir()?.join("store");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("catalog.json"),
        serde_json::to_vec_pretty(c).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison() {
        assert!(version_newer("0.1.1", "0.1.0"));
        assert!(version_newer("0.2.0", "0.1.9"));
        assert!(version_newer("1.0.0", "0.9.9"));
        assert!(!version_newer("0.1.0", "0.1.0"));
        assert!(!version_newer("0.1.0", "0.2.0"));
        assert!(version_newer("1.2.3-beta", "1.2.2"));
    }

    #[test]
    fn canonical_json_sorts_keys_and_drops_whitespace() {
        let v: serde_json::Value =
            serde_json::from_str(r#"{"b":1,"a":{"d":2,"c":[3,1]},"z":"s"}"#).unwrap();
        assert_eq!(
            canonical_json(&v),
            r#"{"a":{"c":[3,1],"d":2},"b":1,"z":"s"}"#
        );
    }

    #[test]
    fn rejects_windows_drive_and_unescaping_paths() {
        assert!(safe_rel_path("index.js"));
        assert!(safe_rel_path("assets/icon-x.svg"));
        assert!(!safe_rel_path("C:foo"));
        assert!(!safe_rel_path("C:\\Windows\\x"));
        assert!(!safe_rel_path("\\\\?\\C:\\x"));
        assert!(!safe_rel_path("//server/share"));
        assert!(!safe_rel_path("a/../b"));
        assert!(!safe_rel_path("./a"));
        assert!(!safe_rel_path("a//b"));
        assert!(!safe_rel_path(""));
        assert!(!safe_rel_path("a/"));
    }

    #[test]
    fn canonical_numbers_match_js_json_stringify() {
        let v: serde_json::Value =
            serde_json::from_str(r#"{"a":29.0,"b":1.5,"c":1e2,"d":-0.0}"#).unwrap();
        assert_eq!(canonical_json(&v), r#"{"a":29,"b":1.5,"c":100,"d":0}"#);
    }

    #[test]
    fn id_and_version_guards() {
        assert!(valid_id("app.shineky.encode"));
        assert!(!valid_id("../evil"));
        assert!(!valid_id("a/b"));
        assert!(valid_version("0.1.0"));
        assert!(!valid_version("1.0"));
        assert!(!valid_version("../x"));
    }

    #[test]
    fn short_fingerprint_is_stable_and_grouped() {
        let fp = "ab".repeat(32);
        assert_eq!(short_fp(&fp).len(), 17);
        assert_eq!(short_fp(&fp), short_fp(&fp));
    }

    #[test]
    fn signature_verification_accepts_real_key() {
        // Generate a key, sign the canonical payload, verify — proves the Rust
        // side matches what scripts/lib/signing.mjs produces.
        use ed25519_dalek::Signer;
        let mut seed = [0u8; 32];
        getrandom::getrandom(&mut seed).unwrap();
        let sk = ed25519_dalek::SigningKey::from_bytes(&seed);
        let vk = ed25519_dalek::VerifyingKey::from(&sk);
        let manifest: serde_json::Value =
            serde_json::json!({"id": "x", "version": "1.0.0", "files": {"a": "b"}});
        let payload = canonical_json(&manifest);
        let sig = sk.sign(payload.as_bytes());
        let file = SignatureFile {
            algorithm: "ed25519".into(),
            public_key: hex(&vk.to_bytes()),
            signature: hex(&sig.to_bytes()),
            fingerprint: None,
            signed_at: None,
        };
        assert!(verify_signature(&manifest, &file).unwrap());
        let tampered: serde_json::Value =
            serde_json::json!({"id": "evil", "version": "1.0.0", "files": {"a": "b"}});
        assert!(!verify_signature(&tampered, &file).unwrap());
        let wrong = SignatureFile {
            public_key: "11".repeat(32),
            ..file
        };
        assert!(!verify_signature(&manifest, &wrong).unwrap());
    }

    /// Full install path against a real signed `.skpack` built by the Node SDK.
    #[test]
    fn installs_a_real_signed_package_end_to_end() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/e2e.skpack");
        if std::fs::read(&path).is_err() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("e2e.db")).unwrap();
        let (manifest, sig, files) = inspect(&path).expect("inspect e2e package");
        assert_eq!(manifest.id, "app.test.e2e");
        assert_eq!(manifest.version, "0.1.0");
        assert_eq!(manifest.tools.len(), 1);
        assert!(sig.is_some(), "package must carry a signature");
        assert_eq!(files.len(), 1);
        let path_s = path.to_string_lossy().into_owned();
        std::env::set_var("LOCALAPPDATA", dir.path());

        // Official key: installed immediately, no fingerprint prompt.
        let r1 = install(
            &store,
            &InstallRequest {
                path: path_s.clone(),
                source: Some("store".into()),
                trusted_fingerprint: None,
            },
        )
        .unwrap();
        assert!(
            !r1.needs_trust,
            "official-key packages must not prompt for trust"
        );
        assert_eq!(r1.package.state, "ok");
        let dir_path = r1.package.directory.clone();
        assert!(std::path::Path::new(&dir_path).join("index.js").exists());

        // Served through the ext-asset path with the right MIME.
        std::env::set_var("LOCALAPPDATA", dir.path());
        let (bytes, mime) = serve("app.test.e2e", "0.1.0", "index.js").unwrap();
        assert_eq!(mime, "application/javascript; charset=utf-8");
        assert!(String::from_utf8_lossy(&bytes).contains("app.test.e2e"));

        // Tamper: serve refuses.
        std::env::set_var("LOCALAPPDATA", dir.path());
        std::fs::write(std::path::Path::new(&dir_path).join("index.js"), b"evil").unwrap();
        assert!(serve("app.test.e2e", "0.1.0", "index.js").is_err());

        // Reinstall after tamper still trusts the official key.
        let _ = std::fs::remove_dir_all(&dir_path);
        std::env::set_var("LOCALAPPDATA", dir.path());
        let r3 = install(
            &store,
            &InstallRequest {
                path: path_s.clone(),
                source: Some("store".into()),
                trusted_fingerprint: None,
            },
        )
        .unwrap();
        assert!(!r3.needs_trust);
        assert_eq!(uninstall(&store, "app.test.e2e").unwrap(), 1);
        let _ = std::fs::remove_dir_all(&dir_path);
    }

    #[test]
    fn verifies_a_signature_made_by_the_node_sdk() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cross-sign.json");
        let Ok(bytes) = std::fs::read(&path) else {
            return;
        };
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let manifest = v["manifest"].clone();
        let sig: SignatureFile = serde_json::from_value(v["sig"].clone()).unwrap();
        assert!(
            verify_signature(&manifest, &sig).unwrap(),
            "Rust must accept what the Node SDK signed"
        );
    }
}
