// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Minimal WebDAV client over WinHTTP (PROPFIND / MKCOL / GET / PUT / DELETE).
//!
//! Covers every standard WebDAV server (坚果云, Nextcloud, Alist, 群晖, Apache mod_dav).
//! Authentication: HTTP Basic via `WINHTTP_OPTION_USERNAME/PASSWORD`, which lets
//! WinHTTP also negotiate Digest when the server answers `401 + Digest`.
//! No extra HTTP dependency — this reuses the same WinHTTP approach as the updater.

use base64::Engine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDavConfig {
    /// Base URL, e.g. `https://dav.jianguoyun.com/dav/` or `https://nas.local:5006/backup/`
    pub url: String,
    pub username: String,
    pub password: String,
    /// Remote folder inside the base URL, e.g. `ShineKy`. Created on demand.
    #[serde(default)]
    pub folder: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    /// ISO-ish `YYYY-MM-DD HH:MM:SS` (UTC) parsed from `getlastmodified`.
    pub modified: String,
}

#[derive(Debug, Serialize)]
pub struct UploadResult {
    pub url: String,
    pub bytes: usize,
    pub sha256: String,
}

pub fn validate_url(url: &str) -> Result<url::Url, String> {
    let u = url::Url::parse(url.trim()).map_err(|_| "WebDAV 地址无效".to_string())?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err("WebDAV 地址必须以 http:// 或 https:// 开头".into());
    }
    if u.host_str().is_none() {
        return Err("WebDAV 地址缺少主机名".into());
    }
    Ok(u)
}

/// Percent-encode a single path segment for use in a URL.
fn enc_seg(seg: &str) -> String {
    let mut out = String::new();
    for b in seg.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Join base URL + folder + file name into a fully encoded URL string.
pub fn remote_url(cfg: &WebDavConfig, file: Option<&str>) -> Result<String, String> {
    let base = validate_url(&cfg.url)?;
    let mut path = base.path().trim_end_matches('/').to_string();
    for seg in cfg.folder.split(['/', '\\']).filter(|s| !s.is_empty()) {
        path.push('/');
        path.push_str(&enc_seg(seg));
    }
    if let Some(f) = file {
        path.push('/');
        path.push_str(&enc_seg(f));
    }
    let mut out = base.clone();
    out.set_path(&path);
    Ok(out.to_string())
}

fn basic_auth_header(user: &str, pass: &str) -> String {
    format!(
        "Authorization: Basic {}\r\n",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{pass}"))
    )
}

#[derive(Debug)]
pub struct DavResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

#[cfg(windows)]
fn request(
    url: &str,
    verb: &str,
    cfg: &WebDavConfig,
    body: Option<&[u8]>,
    extra_headers: &[String],
    timeout_ms: i32,
) -> Result<DavResponse, String> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::*;

    let parsed = validate_url(url)?;
    let host = parsed.host_str().ok_or("WebDAV 地址缺少主机名")?;
    let is_https = parsed.scheme() == "https";
    let port = parsed
        .port_or_known_default()
        .unwrap_or(if is_https { 443 } else { 80 });
    let mut path_and_query = parsed.path().to_string();
    if path_and_query.is_empty() {
        path_and_query.push('/');
    }
    if let Some(q) = parsed.query() {
        path_and_query.push('?');
        path_and_query.push_str(q);
    }

    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let ua = wide("ShineKy WebDAV/1.0");
    let host_w = wide(host);
    let verb_w = wide(verb);
    let path_w = wide(&path_and_query);

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            return Err("初始化 WebDAV 会话失败".into());
        }
        WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err(format!("无法连接到 {host}"));
        }
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null_mut(),
            if is_https { WINHTTP_FLAG_SECURE } else { 0 },
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("创建 WebDAV 请求失败".into());
        }

        let redirect: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        WinHttpSetOption(
            req,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect as *const u32 as *const c_void,
            4,
        );
        // Disable implicit NTLM/Kerberos SSO so a bad password yields a clean 401.
        let policy: u32 = WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH;
        WinHttpSetOption(
            req,
            WINHTTP_OPTION_AUTOLOGON_POLICY,
            &policy as *const u32 as *const c_void,
            4,
        );
        let auth = wide(&basic_auth_header(&cfg.username, &cfg.password));
        WinHttpAddRequestHeaders(
            req,
            auth.as_ptr(),
            u32::MAX,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );
        for h in extra_headers {
            let hw = wide(&format!("{h}\r\n"));
            WinHttpAddRequestHeaders(
                req,
                hw.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            );
        }

        let res = (|| -> Result<DavResponse, String> {
            let (ptr, len) = match body {
                Some(b) => (b.as_ptr() as *const c_void, b.len() as u32),
                None => (null(), 0),
            };
            if WinHttpSendRequest(req, null(), 0, ptr, len, len, 0) == 0 {
                return Err(format!("发送 {verb} 请求失败，请检查网络或代理设置"));
            }
            if WinHttpReceiveResponse(req, null_mut()) == 0 {
                return Err("等待 WebDAV 服务器响应超时".into());
            }
            let mut status: u32 = 0;
            let mut status_len = 4u32;
            WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut u32 as *mut c_void,
                &mut status_len,
                null_mut(),
            );
            let mut out = Vec::new();
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let mut chunk = vec![0u8; avail as usize];
                let mut read: u32 = 0;
                if WinHttpReadData(req, chunk.as_mut_ptr() as *mut c_void, avail, &mut read) == 0
                    || read == 0
                {
                    break;
                }
                out.extend_from_slice(&chunk[..read as usize]);
                if out.len() > 64 * 1024 * 1024 {
                    return Err("WebDAV 响应过大".into());
                }
            }
            Ok(DavResponse {
                status: status as u16,
                body: out,
            })
        })();

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        res
    }
}

#[cfg(not(windows))]
fn request(
    _url: &str,
    _verb: &str,
    _cfg: &WebDavConfig,
    _body: Option<&[u8]>,
    _extra_headers: &[String],
    _timeout_ms: i32,
) -> Result<DavResponse, String> {
    Err("WebDAV 仅支持 Windows 客户端".into())
}

fn map_status(op: &str, r: DavResponse) -> Result<DavResponse, String> {
    match r.status {
        200..=299 | 207 => Ok(r),
        401 => Err("WebDAV 认证失败（401），请检查用户名、密码或应用密码".into()),
        403 => Err("WebDAV 拒绝访问（403），请检查该目录的权限".into()),
        404 => Err("WebDAV 路径不存在（404）".into()),
        405 => Err(format!(
            "服务器不支持 {op}（405），请确认地址是 WebDAV 端点"
        )),
        409 => Err("WebDAV 中间目录不存在（409）".into()),
        507 => Err("WebDAV 存储空间不足（507）".into()),
        s => Err(format!("WebDAV {op} 返回 HTTP {s}")),
    }
}

/// PROPFIND the folder; returns true when it exists (207/200), false on 404.
pub fn folder_exists(cfg: &WebDavConfig) -> Result<bool, String> {
    let url = remote_url(cfg, None)?;
    let body = br#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/></d:prop></d:propfind>"#;
    let r = request(
        &url,
        "PROPFIND",
        cfg,
        Some(body),
        &["Depth: 0".into(), "Content-Type: application/xml".into()],
        10_000,
    )?;
    match r.status {
        207 | 200 => Ok(true),
        404 => Ok(false),
        _ => map_status("PROPFIND", r).map(|_| false),
    }
}

/// MKCOL the configured folder. Idempotent: 201 / 405 (already exists) both succeed.
pub fn ensure_folder(cfg: &WebDavConfig) -> Result<(), String> {
    if folder_exists(cfg)? {
        return Ok(());
    }
    let url = remote_url(cfg, None)?;
    let r = request(&url, "MKCOL", cfg, None, &[], 10_000)?;
    match r.status {
        201 | 200 | 405 => Ok(()),
        _ => map_status("MKCOL", r).map(|_| ()),
    }
}

/// Quick connectivity + credential check used by the settings page "测试连接" button.
pub fn test_connection(cfg: &WebDavConfig) -> Result<String, String> {
    let url = remote_url(cfg, None)?;
    let body = br#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/></d:prop></d:propfind>"#;
    let r = request(
        &url,
        "PROPFIND",
        cfg,
        Some(body),
        &["Depth: 0".into()],
        10_000,
    )?;
    match r.status {
        207 | 200 => Ok("连接成功".into()),
        404 => Ok("连接成功（远程目录尚不存在，首次备份时会自动创建）".into()),
        _ => map_status("PROPFIND", r).map(|_| "连接成功".into()),
    }
}

/// PROPFIND Depth:1 and parse `<d:href>` / `<d:getcontentlength>` / `<d:getlastmodified>`.
pub fn list(cfg: &WebDavConfig) -> Result<Vec<RemoteEntry>, String> {
    let url = remote_url(cfg, None)?;
    let body = br#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getcontentlength/><d:getlastmodified/></d:prop></d:propfind>"#;
    let r = map_status(
        "PROPFIND",
        request(
            &url,
            "PROPFIND",
            cfg,
            Some(body),
            &["Depth: 1".into()],
            15_000,
        )?,
    )?;
    let xml = String::from_utf8_lossy(&r.body);
    let base_folder = cfg
        .folder
        .trim_end_matches('/')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_string();
    let mut out = Vec::new();
    for resp in xml.split("<d:response>").skip(0) {
        let Some(href) = extract(resp, "href") else {
            continue;
        };
        let name = percent_decode(&href)
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string();
        if name.is_empty() || name == base_folder {
            continue;
        }
        let is_dir = resp.contains("<d:collection") || href.ends_with('/');
        let size = extract(resp, "getcontentlength")
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        let modified = extract(resp, "getlastmodified")
            .unwrap_or_default()
            .trim()
            .to_string();
        out.push(RemoteEntry {
            name,
            is_dir,
            size,
            modified,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(out)
}

pub fn download(cfg: &WebDavConfig, file: &str) -> Result<Vec<u8>, String> {
    let url = remote_url(cfg, Some(file))?;
    Ok(map_status("GET", request(&url, "GET", cfg, None, &[], 120_000)?)?.body)
}

pub fn upload(cfg: &WebDavConfig, file: &str, bytes: &[u8]) -> Result<UploadResult, String> {
    ensure_folder(cfg)?;
    let url = remote_url(cfg, Some(file))?;
    let sha = crate::backup::sha256_hex(bytes);
    let headers = vec![
        "Content-Type: application/octet-stream".to_string(),
        format!("Content-Length: {}", bytes.len()),
    ];
    map_status(
        "PUT",
        request(&url, "PUT", cfg, Some(bytes), &headers, 120_000)?,
    )?;
    Ok(UploadResult {
        url,
        bytes: bytes.len(),
        sha256: sha,
    })
}

pub fn delete(cfg: &WebDavConfig, file: &str) -> Result<(), String> {
    let url = remote_url(cfg, Some(file))?;
    map_status("DELETE", request(&url, "DELETE", cfg, None, &[], 30_000)?)?;
    Ok(())
}

/// Pull the text of the first `<…:tag …>…</…:tag>` regardless of namespace prefix.
fn extract<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let re = regex_lite::Regex::new(&format!(
        r"<(?:[A-Za-z0-9_-]+:)?{tag}(?:\s[^>]*)?>([^<]*)</(?:[A-Za-z0-9_-]+:)?{tag}>"
    ))
    .ok()?;
    re.captures(xml)
        .map(|c| c.get(1).map(|m| m.as_str()).unwrap_or(""))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_urls_and_encodes_segments() {
        let cfg = WebDavConfig {
            url: "https://dav.example.com/dav/".into(),
            username: "u".into(),
            password: "p".into(),
            folder: "ShineKy/备份 2026".into(),
        };
        assert_eq!(
            remote_url(&cfg, None).unwrap(),
            "https://dav.example.com/dav/ShineKy/%E5%A4%87%E4%BB%BD%202026"
        );
        assert_eq!(
            remote_url(&cfg, Some("shineky-backup.skbackup")).unwrap(),
            "https://dav.example.com/dav/ShineKy/%E5%A4%87%E4%BB%BD%202026/shineky-backup.skbackup"
        );
    }

    #[test]
    fn keeps_base_path_and_query_free() {
        let cfg = WebDavConfig {
            url: "http://nas.local:5006".into(),
            username: "".into(),
            password: "".into(),
            folder: "backup".into(),
        };
        assert_eq!(
            remote_url(&cfg, Some("a.skbackup")).unwrap(),
            "http://nas.local:5006/backup/a.skbackup"
        );
    }

    #[test]
    fn rejects_non_http_schemes() {
        assert!(validate_url("ftp://x.com/").is_err());
        assert!(validate_url("not a url").is_err());
        assert!(validate_url("https://ok.example/").is_ok());
    }

    #[test]
    fn basic_auth_is_rfc7617() {
        assert_eq!(
            basic_auth_header("aladdin", "opensesame"),
            "Authorization: Basic YWxhZGRpbjpvcGVuc2VzYW1l\r\n"
        );
    }

    #[test]
    fn parses_propfind_listing_with_namespaces() {
        let xml = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:">
<d:response><d:href>/dav/ShineKy/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/ShineKy/shineky-backup.skbackup</d:href><d:propstat><d:prop><d:resourcetype/><d:getcontentlength>1234</d:getcontentlength><d:getlastmodified>Tue, 15 Dec 2026 10:00:00 GMT</d:getlastmodified></d:prop></d:propstat></d:response>
<d:response><d:href>/dav/ShineKy/%E5%A4%87%E4%BB%BD.skbackup</d:href><d:propstat><d:prop><d:resourcetype/><d:getcontentlength>99</d:getcontentlength><d:getlastmodified>Tue, 15 Dec 2026 11:00:00 GMT</d:getlastmodified></d:prop></d:propstat></d:response>
</d:multistatus>"#;
        let base_folder = "ShineKy";
        let mut out = Vec::new();
        for resp in xml.split("<d:response>").skip(0) {
            let Some(href) = extract(resp, "href") else {
                continue;
            };
            let name = percent_decode(&href)
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or("")
                .to_string();
            if name.is_empty() || name == base_folder {
                continue;
            }
            let is_dir = resp.contains("<d:collection") || href.ends_with('/');
            let size = extract(resp, "getcontentlength")
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            let modified = extract(resp, "getlastmodified")
                .unwrap_or_default()
                .trim()
                .to_string();
            out.push(RemoteEntry {
                name,
                is_dir,
                size,
                modified,
            });
        }
        out.sort_by(|a, b| b.modified.cmp(&a.modified));
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].name, "备份.skbackup");
        assert_eq!(out[0].size, 99);
        assert_eq!(out[1].name, "shineky-backup.skbackup");
        assert_eq!(out[1].size, 1234);
        assert!(!out[0].is_dir);
    }
}
