// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use std::path::Path;

const GITHUB_OWNER: &str = "WendellDai-TECH";
const GITHUB_REPO: &str = "ShineKy";
const GITEE_OWNER: &str = "SmartVision";
const GITEE_REPO: &str = "ShineKy";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const ALLOWED_DOWNLOAD_HOSTS: &[&str] = &[
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitee.com",
    "foruda.gitee.com",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySetting {
    pub mode: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseAssetInfo {
    pub name: String,
    pub size: u64,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseNoteEntry {
    pub tag_name: String,
    pub version: String,
    pub name: String,
    pub published_at: String,
    pub body: String,
    pub html_url: String,
    pub prerelease: bool,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub source: String,
    pub source_label: String,
    pub latency_ms: u64,
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub tag_name: String,
    pub release_name: String,
    pub published_at: String,
    pub body: String,
    pub html_url: String,
    pub exe_asset: Option<ReleaseAssetInfo>,
    pub zip_asset: Option<ReleaseAssetInfo>,
    pub sha256_url: Option<String>,
    pub releases: Vec<ReleaseNoteEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    #[serde(default)]
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: Option<String>,
    published_at: Option<String>,
    created_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

pub fn check_for_updates(
    source_pref: &str,
    proxy: Option<&ProxySetting>,
) -> Result<UpdateCheckResult, String> {
    match source_pref.trim().to_ascii_lowercase().as_str() {
        "github" => fetch_github_releases(proxy),
        "gitee" => fetch_gitee_releases(proxy),
        _ => check_auto_best_source(proxy),
    }
}

fn fetch_github_releases(proxy: Option<&ProxySetting>) -> Result<UpdateCheckResult, String> {
    let api_url =
        format!("https://api.github.com/repos/{GITHUB_OWNER}/{GITHUB_REPO}/releases?per_page=8");
    let started = std::time::Instant::now();
    match http_get_bytes(
        &api_url,
        proxy,
        10_000,
        1_500_000,
        "application/vnd.github+json",
    ) {
        Ok(bytes) => {
            let latency_ms = started.elapsed().as_millis() as u64;
            parse_releases_json(&bytes, "github", latency_ms)
        }
        Err(api_err) => fetch_github_releases_web(proxy, started)
            .map_err(|web_err| format!("{api_err}（公开页回退也失败：{web_err}）")),
    }
}

fn fetch_gitee_releases(proxy: Option<&ProxySetting>) -> Result<UpdateCheckResult, String> {
    let api_url = format!(
        "https://gitee.com/api/v5/repos/{GITEE_OWNER}/{GITEE_REPO}/releases?per_page=8&direction=desc"
    );
    let started = std::time::Instant::now();
    let bytes = http_get_bytes(&api_url, proxy, 10_000, 1_500_000, "application/json")?;
    let latency_ms = started.elapsed().as_millis() as u64;
    parse_releases_json(&bytes, "gitee", latency_ms)
}

fn check_auto_best_source(proxy: Option<&ProxySetting>) -> Result<UpdateCheckResult, String> {
    let proxy_gitee = proxy.cloned();
    let proxy_github = proxy.cloned();
    let gitee_handle = std::thread::spawn(move || fetch_gitee_releases(proxy_gitee.as_ref()));
    let github_handle = std::thread::spawn(move || fetch_github_releases(proxy_github.as_ref()));

    let gitee_res = gitee_handle
        .join()
        .unwrap_or_else(|_| Err("Gitee 检查线程异常".into()));
    let github_res = github_handle
        .join()
        .unwrap_or_else(|_| Err("GitHub 检查线程异常".into()));

    select_best_update_result(gitee_res, github_res)
}

fn select_best_update_result(
    gitee_res: Result<UpdateCheckResult, String>,
    github_res: Result<UpdateCheckResult, String>,
) -> Result<UpdateCheckResult, String> {
    match (gitee_res, github_res) {
        (Ok(g), Ok(gh)) => match compare_semver(&g.latest_version, &gh.latest_version) {
            std::cmp::Ordering::Greater => Ok(g),
            std::cmp::Ordering::Less => Ok(gh),
            std::cmp::Ordering::Equal => {
                if g.latency_ms <= gh.latency_ms {
                    Ok(g)
                } else {
                    Ok(gh)
                }
            }
        },
        (Ok(g), Err(_)) => Ok(g),
        (Err(_), Ok(gh)) => Ok(gh),
        (Err(e1), Err(e2)) => Err(format!("自动检查更新失败（Gitee：{e1}；GitHub：{e2}）")),
    }
}

fn parse_releases_json(
    bytes: &[u8],
    source: &str,
    latency_ms: u64,
) -> Result<UpdateCheckResult, String> {
    let source_label = if source == "gitee" { "Gitee" } else { "GitHub" };
    let raw_list: Vec<GhRelease> = serde_json::from_slice(bytes)
        .map_err(|e| format!("解析 {source_label} 发布列表失败：{e}"))?;
    let published: Vec<GhRelease> = raw_list.into_iter().filter(|r| !r.draft).collect();
    build_update_check_result(published, source, latency_ms)
}

fn fetch_github_releases_web(
    proxy: Option<&ProxySetting>,
    started: std::time::Instant,
) -> Result<UpdateCheckResult, String> {
    let atom_url = format!("https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases.atom");
    let atom_bytes = http_get_bytes(
        &atom_url,
        proxy,
        10_000,
        1_500_000,
        "application/atom+xml, application/xml;q=0.9, */*;q=0.8",
    )?;
    let atom_text = String::from_utf8_lossy(&atom_bytes);
    let mut releases = parse_github_releases_atom(&atom_text)?;
    if releases.is_empty() {
        return Err("GitHub 暂无公开发布版本".into());
    }

    let latest_tag = releases[0].tag_name.clone();
    let assets_url = format!(
        "https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases/expanded_assets/{latest_tag}"
    );
    let assets = http_get_bytes(&assets_url, proxy, 10_000, 1_000_000, "text/html")
        .ok()
        .map(|b| parse_github_expanded_assets(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();
    releases[0].assets = assets;

    let latency_ms = started.elapsed().as_millis() as u64;
    build_update_check_result(releases, "github", latency_ms)
}

fn build_update_check_result(
    published: Vec<GhRelease>,
    source: &str,
    latency_ms: u64,
) -> Result<UpdateCheckResult, String> {
    let source_label = if source == "gitee" { "Gitee" } else { "GitHub" };
    if published.is_empty() {
        return Err(format!("{source_label} 暂无公开发布版本"));
    }

    let latest = published
        .iter()
        .find(|r| !r.prerelease)
        .unwrap_or(&published[0]);
    let latest_version = normalize_version(&latest.tag_name);
    let has_update = compare_semver(&latest_version, CURRENT_VERSION).is_gt();
    let release_page_url = |r: &GhRelease| -> String {
        r.html_url
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                if source == "gitee" {
                    format!(
                        "https://gitee.com/{GITEE_OWNER}/{GITEE_REPO}/releases/tag/{}",
                        r.tag_name
                    )
                } else {
                    format!(
                        "https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases/tag/{}",
                        r.tag_name
                    )
                }
            })
    };

    let exe_asset = latest
        .assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.ends_with(".exe")
        })
        .map(|a| ReleaseAssetInfo {
            name: a.name.clone(),
            size: a.size,
            download_url: a.browser_download_url.clone(),
        });
    let zip_asset = latest
        .assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.ends_with(".zip") && (lower.contains("portable") || lower.contains("windows"))
        })
        .or_else(|| {
            latest
                .assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".zip"))
        })
        .map(|a| ReleaseAssetInfo {
            name: a.name.clone(),
            size: a.size,
            download_url: a.browser_download_url.clone(),
        });
    let sha256_url = latest
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|a| a.browser_download_url.clone());

    let releases = published
        .iter()
        .map(|r| {
            let ver = normalize_version(&r.tag_name);
            ReleaseNoteEntry {
                tag_name: r.tag_name.clone(),
                version: ver.clone(),
                name: r
                    .name
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| r.tag_name.clone()),
                published_at: r
                    .published_at
                    .clone()
                    .or_else(|| r.created_at.clone())
                    .unwrap_or_default(),
                body: r.body.clone().unwrap_or_default(),
                html_url: release_page_url(r),
                prerelease: r.prerelease,
                is_current: compare_semver(&ver, CURRENT_VERSION).is_eq(),
            }
        })
        .collect();

    Ok(UpdateCheckResult {
        source: source.to_string(),
        source_label: source_label.to_string(),
        latency_ms,
        current_version: CURRENT_VERSION.to_string(),
        latest_version,
        has_update,
        tag_name: latest.tag_name.clone(),
        release_name: latest
            .name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| latest.tag_name.clone()),
        published_at: latest
            .published_at
            .clone()
            .or_else(|| latest.created_at.clone())
            .unwrap_or_default(),
        body: latest.body.clone().unwrap_or_default(),
        html_url: release_page_url(latest),
        exe_asset,
        zip_asset,
        sha256_url,
        releases,
    })
}

fn extract_xml_tag_body<'a>(src: &'a str, tag: &str) -> Option<&'a str> {
    let open_prefix = format!("<{tag}");
    let start = src.find(&open_prefix)?;
    let after_open = &src[start + open_prefix.len()..];
    let gt = after_open.find('>')?;
    let content_start = start + open_prefix.len() + gt + 1;
    let close_tag = format!("</{tag}>");
    let end_rel = src[content_start..].find(&close_tag)?;
    Some(&src[content_start..content_start + end_rel])
}

fn extract_xml_attr(src: &str, tag: &str, attr: &str) -> Option<String> {
    let open_prefix = format!("<{tag}");
    let start = src.find(&open_prefix)?;
    let after_open = &src[start + open_prefix.len()..];
    let gt = after_open.find('>')?;
    let attrs = &after_open[..gt];
    let needle = format!("{attr}=\"");
    let a_start = attrs.find(&needle)? + needle.len();
    let a_end = attrs[a_start..].find('"')?;
    Some(decode_xml_entities(&attrs[a_start..a_start + a_end]))
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn html_release_body_to_markdown(raw_html: &str) -> String {
    let mut s = raw_html.replace("\r\n", "\n").replace('\r', "\n");
    for (from, to) in [
        ("<h1>", "\n# "),
        ("</h1>", "\n"),
        ("<h2>", "\n## "),
        ("</h2>", "\n"),
        ("<h3>", "\n### "),
        ("</h3>", "\n"),
        ("<h4>", "\n### "),
        ("</h4>", "\n"),
        ("<li>", "\n- "),
        ("</li>", "\n"),
        ("<p>", "\n"),
        ("</p>", "\n"),
        ("<br>", "\n"),
        ("<br/>", "\n"),
        ("<br />", "\n"),
        ("<tr>", "\n| "),
        ("</tr>", "\n"),
        ("</th>", " | "),
        ("</td>", " | "),
    ] {
        s = s.replace(from, to);
    }

    let mut stripped = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => stripped.push(ch),
            _ => {}
        }
    }
    let decoded = decode_xml_entities(&stripped);
    let mut lines = Vec::new();
    for line in decoded.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cleaned = trimmed.trim_end_matches(" |").trim().to_string();
        if cleaned.starts_with("| ") {
            lines.push(format!("{cleaned} |"));
        } else {
            lines.push(cleaned);
        }
    }
    lines.join("\n")
}

fn parse_github_releases_atom(xml: &str) -> Result<Vec<GhRelease>, String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<entry>") {
        let after = &rest[start + 7..];
        let Some(end) = after.find("</entry>") else {
            break;
        };
        let entry = &after[..end];
        rest = &after[end + 8..];

        let html_url = extract_xml_attr(entry, "link", "href");
        let tag_from_link = html_url
            .as_deref()
            .and_then(|u| u.rsplit("/releases/tag/").next())
            .filter(|t| !t.is_empty() && !t.contains("://"))
            .map(|t| t.trim().to_string());
        let tag_from_id = extract_xml_tag_body(entry, "id")
            .and_then(|id| id.rsplit('/').next())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let Some(tag_name) = tag_from_link.or(tag_from_id) else {
            continue;
        };

        let name = extract_xml_tag_body(entry, "title")
            .map(|t| decode_xml_entities(t.trim()))
            .filter(|t| !t.is_empty());
        let published_at = extract_xml_tag_body(entry, "updated").map(|s| s.trim().to_string());
        let body = extract_xml_tag_body(entry, "content").map(|raw| {
            let unescaped_html = decode_xml_entities(raw);
            html_release_body_to_markdown(&unescaped_html)
        });
        let prerelease = {
            let lower = tag_name.to_ascii_lowercase();
            lower.contains("alpha") || lower.contains("beta") || lower.contains("rc")
        };

        out.push(GhRelease {
            tag_name,
            name,
            body,
            html_url,
            published_at,
            created_at: None,
            draft: false,
            prerelease,
            assets: Vec::new(),
        });
        if out.len() >= 8 {
            break;
        }
    }
    if out.is_empty() {
        return Err("未在 GitHub Atom 订阅中解析到发布记录".into());
    }
    Ok(out)
}

fn parse_human_size_to_bytes(text: &str) -> u64 {
    let trimmed = text.trim();
    let mut parts = trimmed.split_whitespace();
    let Some(num_str) = parts.next() else {
        return 0;
    };
    let Ok(val) = num_str.parse::<f64>() else {
        return 0;
    };
    let unit = parts.next().unwrap_or("").to_ascii_lowercase();
    let mult = match unit.as_str() {
        "b" | "byte" | "bytes" => 1.0,
        "kb" | "kib" => 1024.0,
        "mb" | "mib" => 1024.0 * 1024.0,
        "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    (val * mult).max(0.0) as u64
}

fn parse_github_expanded_assets(html: &str) -> Vec<GhAsset> {
    let prefix = format!("href=\"/{GITHUB_OWNER}/{GITHUB_REPO}/releases/download/");
    let mut out = Vec::new();
    let mut cursor = html;
    while let Some(pos) = cursor.find(&prefix) {
        let after_href = &cursor[pos + 6..];
        let Some(quote_end) = after_href.find('"') else {
            break;
        };
        let rel_path = &after_href[..quote_end];
        cursor = &after_href[quote_end + 1..];

        let Some(name) = rel_path.rsplit('/').next().filter(|n| !n.is_empty()) else {
            continue;
        };
        let download_url = format!("https://github.com{rel_path}");
        if out
            .iter()
            .any(|a: &GhAsset| a.browser_download_url == download_url)
        {
            continue;
        }

        let li_slice = cursor
            .find("</li>")
            .map(|end| &cursor[..end])
            .unwrap_or_else(|| &cursor[..cursor.len().min(2048)]);
        let size = extract_asset_size_from_li(li_slice);

        out.push(GhAsset {
            name: name.to_string(),
            size,
            browser_download_url: download_url,
        });
    }
    out
}

fn extract_asset_size_from_li(li_html: &str) -> u64 {
    let mut rest = li_html;
    while let Some(start) = rest.find('>') {
        rest = &rest[start + 1..];
        let end = rest.find('<').unwrap_or(rest.len());
        let text = rest[..end].trim();
        let lower = text.to_ascii_lowercase();
        if (lower.ends_with(" bytes")
            || lower.ends_with(" kb")
            || lower.ends_with(" mb")
            || lower.ends_with(" gb"))
            && text.chars().next().is_some_and(|c| c.is_ascii_digit())
        {
            return parse_human_size_to_bytes(text);
        }
        rest = &rest[end..];
    }
    0
}

pub fn download_and_apply_update<F>(
    download_url: &str,
    expected_name: &str,
    expected_size: u64,
    sha256_url: Option<&str>,
    proxy: Option<&ProxySetting>,
    mut on_progress: F,
) -> Result<String, String>
where
    F: FnMut(UpdateProgressEvent),
{
    validate_github_url(download_url)?;
    if let Some(sum_url) = sha256_url {
        validate_github_url(sum_url)?;
    }

    #[cfg(not(windows))]
    {
        let _ = (expected_name, expected_size, proxy);
        on_progress(UpdateProgressEvent {
            stage: "error".into(),
            downloaded: 0,
            total: 0,
            percent: 0,
            message: "仅 Windows 桌面端支持自动替换更新".into(),
        });
        return Err("仅 Windows 桌面端支持自动替换更新".into());
    }

    #[cfg(windows)]
    {
        let current_exe =
            std::env::current_exe().map_err(|e| format!("无法获取当前程序路径：{e}"))?;
        let exe_dir = current_exe
            .parent()
            .ok_or("无法定位当前程序所在目录")?
            .to_path_buf();

        // Verify target directory is writable before downloading ~35MB
        let probe = exe_dir.join(".shineky-update-probe.tmp");
        std::fs::write(&probe, b"ok").map_err(|_| {
            "当前程序目录无写入权限（如位于 Program Files），请前往发布页手动下载替换".to_string()
        })?;
        let _ = std::fs::remove_file(&probe);

        let staged_exe = exe_dir.join("shineky.exe.new");
        let _ = std::fs::remove_file(&staged_exe);

        on_progress(UpdateProgressEvent {
            stage: "downloading".into(),
            downloaded: 0,
            total: expected_size,
            percent: 0,
            message: "正在连接下载服务器…".into(),
        });

        let actual_hash =
            match http_download_to_file(download_url, &staged_exe, expected_size, proxy, |d, t| {
                let pct = if t > 0 {
                    ((d.saturating_mul(100) / t).min(100)) as u8
                } else {
                    0
                };
                on_progress(UpdateProgressEvent {
                    stage: "downloading".into(),
                    downloaded: d,
                    total: t,
                    percent: pct,
                    message: format!(
                        "正在下载新版本：{:.1} / {:.1} MB",
                        d as f64 / 1_048_576.0,
                        t.max(d) as f64 / 1_048_576.0
                    ),
                });
            }) {
                Ok(h) => h,
                Err(err) => {
                    let _ = std::fs::remove_file(&staged_exe);
                    return Err(err);
                }
            };

        // Basic PE executable sanity check
        let staged_meta =
            std::fs::metadata(&staged_exe).map_err(|e| format!("读取已下载更新文件失败：{e}"))?;
        if staged_meta.len() < 1_000_000 {
            let _ = std::fs::remove_file(&staged_exe);
            return Err("下载的更新文件体积异常偏小，已取消更新".into());
        }
        let mut magic = [0u8; 2];
        {
            use std::io::Read;
            let mut f =
                std::fs::File::open(&staged_exe).map_err(|e| format!("校验更新文件头失败：{e}"))?;
            f.read_exact(&mut magic)
                .map_err(|e| format!("读取更新文件头失败：{e}"))?;
        }
        if &magic != b"MZ" {
            let _ = std::fs::remove_file(&staged_exe);
            return Err("下载的文件不是有效的 Windows 可执行程序，已取消更新".into());
        }

        if let Some(sum_url) = sha256_url {
            on_progress(UpdateProgressEvent {
                stage: "verifying".into(),
                downloaded: staged_meta.len(),
                total: staged_meta.len(),
                percent: 100,
                message: "正在校验 SHA-256 完整性…".into(),
            });
            let sums_bytes = http_get_bytes(sum_url, proxy, 10_000, 131_072, "text/plain, */*")
                .map_err(|e| {
                    let _ = std::fs::remove_file(&staged_exe);
                    format!("获取 SHA256SUMS.txt 失败，已取消更新：{e}")
                })?;
            let sums_text = String::from_utf8_lossy(&sums_bytes);
            if let Some(expected_hash) = find_expected_sha256(&sums_text, expected_name) {
                if !expected_hash.eq_ignore_ascii_case(&actual_hash) {
                    let _ = std::fs::remove_file(&staged_exe);
                    return Err(format!(
                        "SHA-256 校验不匹配（期望 {}，实际 {}），已删除下载文件并中止更新",
                        &expected_hash[..12.min(expected_hash.len())],
                        &actual_hash[..12.min(actual_hash.len())]
                    ));
                }
            }
        }

        on_progress(UpdateProgressEvent {
            stage: "applying".into(),
            downloaded: staged_meta.len(),
            total: staged_meta.len(),
            percent: 100,
            message: "校验通过，正在准备重启并完成替换…".into(),
        });

        spawn_windows_replace_script(&current_exe, &staged_exe)?;
        Ok(actual_hash)
    }
}

#[cfg(windows)]
fn spawn_windows_replace_script(current_exe: &Path, staged_exe: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let pid = std::process::id();
    let cur_str = current_exe.to_string_lossy().replace('"', "");
    let new_str = staged_exe.to_string_lossy().replace('"', "");
    let bak_str = format!("{cur_str}.bak");
    let script_path = std::env::temp_dir().join(format!("shineky-apply-update-{pid}.cmd"));

    let script = format!(
        "@echo off\r\n\
chcp 65001 >nul\r\n\
set \"TARGET={cur_str}\"\r\n\
set \"STAGED={new_str}\"\r\n\
set \"BACKUP={bak_str}\"\r\n\
for /L %%i in (1,1,30) do (\r\n\
  tasklist /FI \"PID eq {pid}\" 2>nul | find \"{pid}\" >nul\r\n\
  if errorlevel 1 goto apply\r\n\
  ping -n 2 127.0.0.1 >nul\r\n\
)\r\n\
:apply\r\n\
if exist \"%BACKUP%\" del /f /q \"%BACKUP%\" >nul 2>&1\r\n\
move /y \"%TARGET%\" \"%BACKUP%\" >nul 2>&1\r\n\
move /y \"%STAGED%\" \"%TARGET%\" >nul 2>&1\r\n\
if errorlevel 1 (\r\n\
  if exist \"%BACKUP%\" move /y \"%BACKUP%\" \"%TARGET%\" >nul 2>&1\r\n\
  goto cleanup\r\n\
)\r\n\
start \"\" \"%TARGET%\"\r\n\
ping -n 3 127.0.0.1 >nul\r\n\
if exist \"%BACKUP%\" del /f /q \"%BACKUP%\" >nul 2>&1\r\n\
:cleanup\r\n\
del /f /q \"%~f0\" >nul 2>&1\r\n"
    );
    std::fs::write(&script_path, script.as_bytes())
        .map_err(|e| format!("写入更新替换脚本失败：{e}"))?;

    std::process::Command::new("cmd.exe")
        .args(["/C", &script_path.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("启动更新替换进程失败：{e}"))?;
    Ok(())
}

pub fn normalize_version(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .to_string()
}

pub fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<u64> {
        normalize_version(s)
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let va = parse(a);
    let vb = parse(b);
    let max_len = va.len().max(vb.len());
    for i in 0..max_len {
        let pa = *va.get(i).unwrap_or(&0);
        let pb = *vb.get(i).unwrap_or(&0);
        if pa != pb {
            return pa.cmp(&pb);
        }
    }
    std::cmp::Ordering::Equal
}

pub fn find_expected_sha256(sums_text: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.trim().to_ascii_lowercase();
    for line in sums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(file) = parts.next() else {
            continue;
        };
        let clean_file = file.trim_start_matches('*').to_ascii_lowercase();
        if clean_file == target && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn validate_github_url(raw_url: &str) -> Result<(), String> {
    let parsed = url::Url::parse(raw_url).map_err(|_| "更新下载地址格式无效".to_string())?;
    if parsed.scheme() != "https" {
        return Err("更新下载地址必须使用 HTTPS 协议".into());
    }
    let host = parsed
        .host_str()
        .ok_or("更新下载地址缺少主机名")?
        .to_ascii_lowercase();
    if !ALLOWED_DOWNLOAD_HOSTS.contains(&host.as_str()) {
        return Err(format!("拒绝从非官方更新源域名下载更新：{host}"));
    }
    Ok(())
}

#[cfg(not(windows))]
fn http_get_bytes(
    _raw_url: &str,
    _proxy: Option<&ProxySetting>,
    _timeout_ms: i32,
    _max_bytes: usize,
    _accept: &str,
) -> Result<Vec<u8>, String> {
    Err("在线更新检查仅支持 Windows 客户端".into())
}

#[cfg(windows)]
fn winhttp_open_session(proxy: Option<&ProxySetting>) -> Result<*mut std::ffi::c_void, String> {
    use std::ptr::null;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpOpen, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NAMED_PROXY,
        WINHTTP_ACCESS_TYPE_NO_PROXY,
    };

    let ua = wide_z(&format!(
        "ShineKy/{CURRENT_VERSION} (+https://github.com/{GITHUB_OWNER}/{GITHUB_REPO})"
    ));
    let (access_type, proxy_w) = match proxy {
        Some(p) if p.mode == "direct" => (WINHTTP_ACCESS_TYPE_NO_PROXY, None),
        Some(p) if p.mode == "manual" && !p.host.trim().is_empty() && p.port > 0 => (
            WINHTTP_ACCESS_TYPE_NAMED_PROXY,
            Some(wide_z(&format!("{}:{}", p.host.trim(), p.port))),
        ),
        _ => (WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None),
    };
    let session = unsafe {
        WinHttpOpen(
            ua.as_ptr(),
            access_type,
            proxy_w.as_ref().map_or(null(), |v| v.as_ptr()),
            null(),
            0,
        )
    };
    if session.is_null() {
        return Err("初始化网络更新会话失败".into());
    }
    Ok(session)
}

#[cfg(windows)]
fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Public wrappers for the store module (same WinHTTP stack, no new deps).
pub fn http_get_bytes_pub(
    raw_url: &str,
    proxy: Option<&ProxySetting>,
    timeout_ms: i32,
    max_bytes: usize,
    accept: &str,
) -> Result<Vec<u8>, String> {
    http_get_bytes(raw_url, proxy, timeout_ms, max_bytes, accept)
}

#[cfg(windows)]
pub fn http_download_to_file_pub<F: FnMut(u64, u64)>(
    url: &str,
    dest: &std::path::Path,
    expected_size: u64,
    proxy: Option<&ProxySetting>,
    on_progress: F,
) -> Result<String, String> {
    http_download_to_file(url, dest, expected_size, proxy, on_progress)
}

#[cfg(not(windows))]
pub fn http_download_to_file_pub<F: FnMut(u64, u64)>(
    _url: &str,
    _dest: &std::path::Path,
    _expected_size: u64,
    _proxy: Option<&ProxySetting>,
    _on_progress: F,
) -> Result<String, String> {
    Err("下载仅支持 Windows 客户端".into())
}

#[cfg(windows)]
fn http_get_bytes(
    raw_url: &str,
    proxy: Option<&ProxySetting>,
    timeout_ms: i32,
    max_bytes: usize,
    accept: &str,
) -> Result<Vec<u8>, String> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ADDREQ_FLAG_ADD,
        WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let parsed = url::Url::parse(raw_url).map_err(|_| "请求地址无效".to_string())?;
    let host = parsed.host_str().ok_or("请求地址缺少主机名")?;
    let provider_name = if host.to_ascii_lowercase().contains("gitee") {
        "Gitee"
    } else {
        "GitHub"
    };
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

    let session = winhttp_open_session(proxy)?;
    let host_w = wide_z(host);
    let verb_w = wide_z("GET");
    let path_w = wide_z(&path_and_query);
    let accept_header = wide_z(&format!("Accept: {accept}\r\n"));

    unsafe {
        WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err(format!("无法连接到 {provider_name} 服务器"));
        }
        let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null_mut(),
            flags,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("创建更新请求失败".into());
        }
        let redirect_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        WinHttpSetOption(
            req,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect_policy as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        WinHttpAddRequestHeaders(
            req,
            accept_header.as_ptr(),
            u32::MAX,
            WINHTTP_ADDREQ_FLAG_ADD,
        );

        let res = (|| -> Result<Vec<u8>, String> {
            if WinHttpSendRequest(req, null(), 0, null_mut(), 0, 0, 0) == 0 {
                return Err(format!("连接 {provider_name} 失败，请检查网络或代理设置"));
            }
            if WinHttpReceiveResponse(req, null_mut()) == 0 {
                return Err(format!("等待 {provider_name} 响应超时，请稍后重试"));
            }
            let mut status: u32 = 0;
            let mut status_len = std::mem::size_of::<u32>() as u32;
            if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut u32 as *mut c_void,
                &mut status_len,
                null_mut(),
            ) != 0
                && !(200..300).contains(&status)
            {
                if status == 403 {
                    return Err(format!(
                        "{provider_name} 接口访问受限（403），请稍后再试或检查代理"
                    ));
                }
                return Err(format!("{provider_name} 返回状态码 HTTP {status}"));
            }

            let mut out = Vec::new();
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let remaining = max_bytes.saturating_sub(out.len());
                if remaining == 0 {
                    break;
                }
                let to_read = (avail as usize).min(remaining).min(32_768);
                let mut chunk = vec![0u8; to_read];
                let mut read: u32 = 0;
                if WinHttpReadData(
                    req,
                    chunk.as_mut_ptr() as *mut c_void,
                    to_read as u32,
                    &mut read,
                ) == 0
                    || read == 0
                {
                    break;
                }
                out.extend_from_slice(&chunk[..read as usize]);
            }
            Ok(out)
        })();

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        res
    }
}

#[cfg(windows)]
fn http_download_to_file<F>(
    raw_url: &str,
    dest_path: &Path,
    expected_size: u64,
    proxy: Option<&ProxySetting>,
    mut on_chunk: F,
) -> Result<String, String>
where
    F: FnMut(u64, u64),
{
    use std::ffi::c_void;
    use std::io::Write;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let parsed = url::Url::parse(raw_url).map_err(|_| "下载地址无效".to_string())?;
    let host = parsed.host_str().ok_or("下载地址缺少主机名")?;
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

    let session = winhttp_open_session(proxy)?;
    let host_w = wide_z(host);
    let verb_w = wide_z("GET");
    let path_w = wide_z(&path_and_query);

    unsafe {
        WinHttpSetTimeouts(session, 15_000, 15_000, 30_000, 60_000);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("无法连接到下载服务器".into());
        }
        let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null_mut(),
            flags,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("创建下载请求失败".into());
        }
        let redirect_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        WinHttpSetOption(
            req,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect_policy as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        let res = (|| -> Result<String, String> {
            if WinHttpSendRequest(req, null(), 0, null_mut(), 0, 0, 0) == 0 {
                return Err("发起下载请求失败，请检查网络或代理".into());
            }
            if WinHttpReceiveResponse(req, null_mut()) == 0 {
                return Err("等待下载服务器响应失败".into());
            }
            let mut status: u32 = 0;
            let mut status_len = std::mem::size_of::<u32>() as u32;
            if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut u32 as *mut c_void,
                &mut status_len,
                null_mut(),
            ) != 0
                && !(200..300).contains(&status)
            {
                return Err(format!("下载失败，服务器返回 HTTP {status}"));
            }

            let mut content_len: u32 = 0;
            let mut cl_size = std::mem::size_of::<u32>() as u32;
            let total = if WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut content_len as *mut u32 as *mut c_void,
                &mut cl_size,
                null_mut(),
            ) != 0
                && content_len > 0
            {
                content_len as u64
            } else {
                expected_size
            };

            let mut file = std::fs::File::create(dest_path)
                .map_err(|e| format!("创建临时更新文件失败：{e}"))?;
            let mut hasher = Sha256::new();
            let mut downloaded: u64 = 0;
            let mut last_emit: u64 = 0;
            let max_allowed: u64 = 200 * 1024 * 1024;
            let mut buf = vec![0u8; 65_536];

            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 {
                    return Err("读取下载流中断".into());
                }
                if avail == 0 {
                    break;
                }
                let to_read = (avail as usize).min(buf.len());
                let mut read: u32 = 0;
                if WinHttpReadData(
                    req,
                    buf.as_mut_ptr() as *mut c_void,
                    to_read as u32,
                    &mut read,
                ) == 0
                {
                    return Err("写入下载数据中断".into());
                }
                if read == 0 {
                    break;
                }
                let slice = &buf[..read as usize];
                file.write_all(slice)
                    .map_err(|e| format!("保存更新文件失败：{e}"))?;
                hasher.update(slice);
                downloaded += read as u64;
                if downloaded > max_allowed {
                    return Err("更新文件超过 200MB 安全上限，已中止下载".into());
                }
                if downloaded.saturating_sub(last_emit) >= 262_144
                    || (total > 0 && downloaded >= total)
                {
                    last_emit = downloaded;
                    on_chunk(downloaded, total);
                }
            }
            file.flush().map_err(|e| format!("刷盘更新文件失败：{e}"))?;
            on_chunk(downloaded, total.max(downloaded));
            Ok(hasher.finalize_hex())
        })();

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        res
    }
}

// Minimal pure-Rust FIPS 180-4 SHA-256 implementation (zero extra crate dependencies)
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_bits: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0u8; 64],
            buffer_len: 0,
            total_bits: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u64) * 8);
        if self.buffer_len > 0 {
            let take = (64 - self.buffer_len).min(data.len());
            self.buffer[self.buffer_len..self.buffer_len + take].copy_from_slice(&data[..take]);
            self.buffer_len += take;
            data = &data[take..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffer_len = data.len();
        }
    }

    pub fn finalize_hex(mut self) -> String {
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 56 {
            self.buffer[self.buffer_len..64].fill(0);
            let block = self.buffer;
            self.compress(&block);
            self.buffer_len = 0;
        }
        self.buffer[self.buffer_len..56].fill(0);
        self.buffer[56..64].copy_from_slice(&self.total_bits.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);

        let mut out = String::with_capacity(64);
        for word in self.state {
            use std::fmt::Write;
            let _ = write!(&mut out, "{word:08x}");
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    /// `0.2.4` -> `0.2.5`. Used to build fixtures that are always newer than
    /// the running version, so a release does not break this test suite.
    fn bump_patch(version: &str) -> String {
        let mut parts: Vec<u32> = version
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect();
        if parts.len() < 3 {
            parts.resize(3, 0);
        }
        let last = parts.len() - 1;
        parts[last] += 1;
        parts
            .iter()
            .map(|part| part.to_string())
            .collect::<Vec<_>>()
            .join(".")
    }

    #[test]
    fn compares_semver_versions_accurately() {
        assert_eq!(compare_semver("v0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_semver("v0.1.1", "0.1.0"), Ordering::Greater);
        assert_eq!(compare_semver("0.10.0", "0.2.9"), Ordering::Greater);
        assert_eq!(compare_semver("0.1.0", "0.2.0"), Ordering::Less);
        assert_eq!(compare_semver("v1.0.0-beta.1", "0.9.9"), Ordering::Greater);
    }

    #[test]
    fn computes_standard_sha256_vectors() {
        let mut h_empty = Sha256::new();
        h_empty.update(b"");
        assert_eq!(
            h_empty.finalize_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        let mut h_abc = Sha256::new();
        h_abc.update(b"abc");
        assert_eq!(
            h_abc.finalize_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );

        let mut h_multi = Sha256::new();
        h_multi.update(b"abcdbcdecdefdefgefghfghighijhijk");
        h_multi.update(b"ijkljklmklmnlmnomnopnopq");
        assert_eq!(
            h_multi.finalize_hex(),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn parses_sha256sums_and_release_payload() {
        let sums = "\
242adf45d7e4f902d3d45239e83028d0745c5775e75721f873684e382035f69e  ShineKy-v0.1.0-windows-x64-portable.zip
f71f0e99a0b3b2c81c21015e212839be1489cb3980b6098ec9927ea3824199f0 *ShineKy-v0.1.0-windows-x64.exe
";
        assert_eq!(
            find_expected_sha256(sums, "ShineKy-v0.1.0-windows-x64.exe").as_deref(),
            Some("f71f0e99a0b3b2c81c21015e212839be1489cb3980b6098ec9927ea3824199f0")
        );
        assert!(find_expected_sha256(sums, "missing.exe").is_none());

        // Build the fixture version from the running one, so this test does
        // not need editing on every release: a "latest" that equals the
        // current version is by definition not an update.
        let next = bump_patch(CURRENT_VERSION);
        let sample = format!(
            r###"[
          {{
            "tag_name": "v{next}",
            "name": "ShineKy v{next} (Portable)",
            "body": "## What's New\n- Online updater",
            "html_url": "https://github.com/WendellDai-TECH/ShineKy/releases/tag/v{next}",
            "published_at": "2026-12-15T08:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [
              {{"name": "ShineKy-v{next}-windows-x64.exe", "size": 37000000, "browser_download_url": "https://github.com/WendellDai-TECH/ShineKy/releases/download/v{next}/ShineKy-v{next}-windows-x64.exe"}},
              {{"name": "SHA256SUMS.txt", "size": 200, "browser_download_url": "https://github.com/WendellDai-TECH/ShineKy/releases/download/v{next}/SHA256SUMS.txt"}}
            ]
          }}
        ]"###
        );
        let parsed = parse_releases_json(sample.as_bytes(), "github", 120).unwrap();
        assert_eq!(parsed.source, "github");
        assert_eq!(parsed.latest_version, next);
        assert!(parsed.has_update);
        assert_eq!(
            parsed.exe_asset.as_ref().map(|a| a.name.as_str()),
            Some(format!("ShineKy-v{next}-windows-x64.exe").as_str())
        );
        assert!(parsed.sha256_url.is_some());
        assert_eq!(parsed.releases.len(), 1);
    }

    #[test]
    fn parses_gitee_releases_payload_and_selects_best_source_in_auto_mode() {
        let gitee_sample = r###"[
          {
            "id": 1450857,
            "tag_name": "v0.2.0",
            "prerelease": false,
            "name": "ShineKy v0.2.0 (Portable)",
            "body": "## 更新说明\n- 支持双源更新",
            "created_at": "2026-12-15T10:00:00+08:00",
            "assets": [
              {"name": "ShineKy-v0.2.0-windows-x64-portable.zip", "browser_download_url": "https://gitee.com/SmartVision/ShineKy/releases/download/v0.2.0/ShineKy-v0.2.0-windows-x64-portable.zip"},
              {"name": "ShineKy-v0.2.0-windows-x64.exe", "browser_download_url": "https://gitee.com/SmartVision/ShineKy/releases/download/v0.2.0/ShineKy-v0.2.0-windows-x64.exe"},
              {"name": "SHA256SUMS.txt", "browser_download_url": "https://gitee.com/SmartVision/ShineKy/releases/download/v0.2.0/SHA256SUMS.txt"},
              {"name": "v0.2.0.zip", "browser_download_url": "https://gitee.com/SmartVision/ShineKy/archive/refs/tags/v0.2.0.zip"}
            ]
          }
        ]"###
        .as_bytes();
        let g = parse_releases_json(gitee_sample, "gitee", 95).unwrap();
        assert_eq!(g.source, "gitee");
        assert_eq!(
            g.html_url,
            "https://gitee.com/SmartVision/ShineKy/releases/tag/v0.2.0"
        );
        assert_eq!(
            g.zip_asset.as_ref().map(|a| a.name.as_str()),
            Some("ShineKy-v0.2.0-windows-x64-portable.zip")
        );
        assert_eq!(
            g.exe_asset.as_ref().map(|a| a.name.as_str()),
            Some("ShineKy-v0.2.0-windows-x64.exe")
        );

        let mut gh_same_slower = g.clone();
        gh_same_slower.source = "github".into();
        gh_same_slower.latency_ms = 680;
        let picked = select_best_update_result(Ok(g.clone()), Ok(gh_same_slower)).unwrap();
        assert_eq!(picked.source, "gitee");

        let mut gh_newer = g.clone();
        gh_newer.source = "github".into();
        gh_newer.latest_version = "0.2.1".into();
        gh_newer.latency_ms = 900;
        let picked_newer = select_best_update_result(Ok(g.clone()), Ok(gh_newer)).unwrap();
        assert_eq!(picked_newer.source, "github");

        let fallback = select_best_update_result(Err("timeout".into()), Ok(g)).unwrap();
        assert_eq!(fallback.source, "gitee");
    }

    #[test]
    fn validates_github_release_download_urls_strictly() {
        assert!(validate_github_url(
            "https://github.com/WendellDai-TECH/ShineKy/releases/download/v0.1.0/ShineKy-v0.1.0-windows-x64.exe"
        )
        .is_ok());
        assert!(validate_github_url(
            "https://objects.githubusercontent.com/github-production-release-asset/123"
        )
        .is_ok());
        assert!(validate_github_url(
            "https://gitee.com/SmartVision/ShineKy/releases/download/v0.1.0/ShineKy-v0.1.0-windows-x64.exe"
        )
        .is_ok());
        assert!(validate_github_url("http://github.com/file.exe").is_err());
        assert!(validate_github_url("https://evil.example.com/shineky.exe").is_err());
    }

    #[test]
    fn parses_github_atom_and_expanded_assets_fallback() {
        let atom = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <id>tag:github.com,2008:Repository/1495879165/v0.2.0</id>
    <updated>2026-12-15T06:16:45Z</updated>
    <link rel="alternate" type="text/html" href="https://github.com/WendellDai-TECH/ShineKy/releases/tag/v0.2.0"/>
    <title>ShineKy v0.2.0 (Portable)</title>
    <content type="html">&lt;h2&gt;ShineKy v0.2.0&lt;/h2&gt;
&lt;p&gt;支持 &amp;amp; 无密钥回退&lt;/p&gt;
&lt;ul&gt;&lt;li&gt;修复 403 限流&lt;/li&gt;&lt;/ul&gt;</content>
  </entry>
</feed>"#;
        let mut parsed = parse_github_releases_atom(atom).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tag_name, "v0.2.0");
        assert_eq!(parsed[0].name.as_deref(), Some("ShineKy v0.2.0 (Portable)"));
        assert!(parsed[0]
            .body
            .as_deref()
            .unwrap_or("")
            .contains("## ShineKy v0.2.0"));
        assert!(parsed[0]
            .body
            .as_deref()
            .unwrap_or("")
            .contains("- 修复 403 限流"));

        let assets_html = r#"
<ul>
  <li>
    <a href="/WendellDai-TECH/ShineKy/releases/download/v0.2.0/SHA256SUMS.txt">SHA256SUMS.txt</a>
    <span>205 Bytes</span>
  </li>
  <li>
    <a href="/WendellDai-TECH/ShineKy/releases/download/v0.2.0/ShineKy-v0.2.0-windows-x64-portable.zip">zip</a>
    <span>27.9 MB</span>
  </li>
  <li>
    <a href="/WendellDai-TECH/ShineKy/releases/download/v0.2.0/ShineKy-v0.2.0-windows-x64.exe">exe</a>
    <span>35.4 MB</span>
  </li>
</ul>"#;
        parsed[0].assets = parse_github_expanded_assets(assets_html);
        let res = build_update_check_result(parsed, "github", 180).unwrap();
        assert_eq!(res.source_label, "GitHub");
        assert_eq!(res.latest_version, "0.2.0");
        assert_eq!(
            res.exe_asset.as_ref().map(|a| a.name.as_str()),
            Some("ShineKy-v0.2.0-windows-x64.exe")
        );
        assert!(res.exe_asset.as_ref().unwrap().size > 30_000_000);
        assert_eq!(
            res.sha256_url.as_deref(),
            Some("https://github.com/WendellDai-TECH/ShineKy/releases/download/v0.2.0/SHA256SUMS.txt")
        );
    }
}
