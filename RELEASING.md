# 发版流程

本文记录 ShineKy 从改动到 GitHub / Gitee 双平台发布的完整步骤。
照做即可，不要跳步——尤其是第 3 步的构建方式，跳过会发出打不开的包。

## 0. 前置：两个平台的令牌

两个平台的令牌都存在 Windows 凭据管理器里，`git push` 用的就是它们：

| 平台 | 凭据目标名 | 用途 |
|---|---|---|
| GitHub | `git:https://github.com` | `gh` CLI（注入 `GH_TOKEN`） |
| Gitee | `git:https://gitee.com` | Gitee v5 API（`Authorization: token …`） |

两者都不需要单独生成 PAT。发布时按下面的方式从凭据库读取，**不要**把令牌写进
环境变量、配置文件或提交历史。

```powershell
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class CredReader {
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern bool CredReadW(string target, uint type, uint flags, out IntPtr credential);
  [DllImport("advapi32.dll")] public static extern void CredFree(IntPtr cred);
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  public struct CREDENTIAL {
    public uint Flags; public uint Type; public string TargetName; public string Comment;
    public long LastWritten; public uint CredentialBlobSize; public IntPtr CredentialBlob;
    public uint Persist; public uint AttributeCount; public IntPtr Attributes;
    public string TargetAlias; public string UserName;
  }
}
"@
function Get-StoredToken([string]$target) {
  $p = [IntPtr]::Zero
  [void][CredReader]::CredReadW($target, 1, 0, [ref]$p)
  $c = [System.Runtime.InteropServices.Marshal]::PtrToStructure($p, [type][CredReader+CREDENTIAL])
  $b = New-Object byte[] $c.CredentialBlobSize
  [System.Runtime.InteropServices.Marshal]::Copy($c.CredentialBlob, $b, 0, $c.CredentialBlobSize)
  $s = [System.Text.Encoding]::Unicode.GetString($b)
  [CredReader]::CredFree($p)
  return $s
}
```

## 1. 改动与验证

```powershell
npx vue-tsc --noEmit          # 前端类型检查
npx vite build                # 前端生产构建
cargo test --manifest-path src-tauri/Cargo.toml   # Rust 单测
```

改到拖拽/窗口/托盘等原生行为时，还要在真实桌面上跑一遍 `pnpm tauri dev`。

## 2. 升版本号

三处必须一致：

```powershell
# package.json          "version": "0.2.1"
# src-tauri/Cargo.toml  version="0.2.1"
# src-tauri/tauri.conf.json  "version": "0.2.1"
```

然后同步 `Cargo.lock`：

```powershell
cd src-tauri
powershell -NoProfile -ExecutionPolicy Bypass -File ..\scripts\msvc-env.ps1 -Command "cargo check --no-default-features"
cd ..
```

## 3. 构建（关键）

**必须用 `pnpm desktop`，绝对不要用裸 `cargo build --release`。**

```powershell
pnpm desktop
```

原因：Tauri 只在 `tauri build` 时把 `devUrl` 换成内嵌的 `frontendDist`。
裸 `cargo build --release` 会保留 `devUrl`，exe 启动时去连
`http://127.0.0.1:1420`，用户没开 Vite 就看到「拒绝连接」。

`pnpm desktop` 已串联自动校验：

```json
"desktop": "tauri build --no-bundle && node scripts/verify-bundle.mjs src-tauri/target/release/shineky.exe"
```

校验器在二进制里找前端产物（`assets/index-`、`/assets/`）。找不到就非零退出，
坏包发不出去。手动跑：

```powershell
node scripts/verify-bundle.mjs src-tauri/target/release/shineky.exe
```

> 构建前先关掉正在运行的 ShineKy，否则 `link.exe` 会因文件占用失败（exit 1104）。

## 4. 实机验证（构建后必做）

停掉 Vite 再启动 Release 包，模拟用户环境：

```powershell
Get-Process shineky -ErrorAction SilentlyContinue | Stop-Process -Force
Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue |
  Select-Object -ExpandProperty OwningProcess | ForEach-Object { Stop-Process -Id $_ -Force }
Start-Process -FilePath "src-tauri/target/release/shineky.exe" -WindowStyle Hidden
```

用 CUA 读 AX 树确认（截图会被其他窗口遮挡，AX 树不受影响）：
`document` 的 `Value` 必须是 `http://tauri.localhost/`，**不能**是 `127.0.0.1:1420`。

## 5. 准备发布物

```powershell
New-Item -ItemType Directory -Force -Path release | Out-Null
Copy-Item "src-tauri/target/release/shineky.exe" "release/ShineKy-<版本>-windows-x64.exe" -Force
```

发布说明写到 `release/RELEASE_NOTES_<版本>.md`（`release/*.exe` 已被 gitignore，
说明文件要提交）。

## 6. 提交、打标、推送

```powershell
git add <改动文件> release/RELEASE_NOTES_<版本>.md
git commit -F <提交信息文件>     # PowerShell 不支持 heredoc，用文件
git tag -a v<版本> -m "v<版本> — <一句话>"
git push origin main
git push origin v<版本>
git push gitee main
git push gitee v<版本>
```

> Gitee 曾和 GitHub 历史分叉（同样内容、不同 hash）。若 `git push gitee main` 被拒，
先确认 Gitee 没有本地缺失的工作（`git log main..gitee/main`），确认是纯落后后再
`git push gitee main --force`。

## 7. GitHub Release

```powershell
$env:GH_TOKEN = Get-StoredToken "git:https://github.com"
gh release create v<版本> "release/ShineKy-<版本>-windows-x64.exe" `
  --title "ShineKy v<版本>" `
  --notes-file "release/RELEASE_NOTES_<版本>.md"
```

替换已有资产：`gh release upload v<版本> <文件> --clobber`。
网络不稳（EOF）时改用 REST：先 `DELETE /releases/assets/<id>`，再
`POST https://uploads.github.com/repos/WendellDai-TECH/ShineKy/releases/<release-id>/assets?name=<文件名>`。

## 8. Gitee Release

Gitee 的 API 和 GitHub 不兼容，`gh` 管不了，直接调 v5：

```powershell
$tok = Get-StoredToken "git:https://gitee.com"
$h  = @{ "Authorization" = "token $tok" }

# 建 Release（返回 id）
$body = @{ tag_name = "v<版本>"; name = "ShineKy v<版本>";
           body = Get-Content "release/RELEASE_NOTES_<版本>.md" -Raw -Encoding UTF8;
           prerelease = $false; target_commitish = "main" } | ConvertTo-Json
Invoke-WebRequest -Uri "https://gitee.com/api/v5/repos/SmartVision/ShineKy/releases" `
  -Method POST -Headers $h -ContentType "application/json;charset=UTF-8" `
  -Body ([System.Text.Encoding]::UTF8.GetBytes($body)) -UseBasicParsing

# 传资产（multipart，注意手工拼 boundary）
Invoke-WebRequest -Uri "https://gitee.com/api/v5/repos/SmartVision/ShineKy/releases/<release-id>/attach_files" `
  -Method POST -Headers $h -ContentType "multipart/form-data; boundary=$boundary" `
  -Body $bodyBytes -UseBasicParsing -TimeoutSec 600
```

替换资产：先 `DELETE …/attach_files/<attach-id>`，再重新上传。

> Gitee 的 `assets[].size` 恒为 0，是它的已知问题；以传输响应里的 `size` 为准。

## 9. 发完核对

| 检查 | 期望 |
|---|---|
| `git log --oneline -1` 两个远端 | 同一个 commit |
| `git tag` 两个远端 | 都有新 tag |
| GitHub Release 资产 | 字节数与本地一致 |
| Gitee Release 资产 | 字节数与本地一致 |
| 下载后启动 | `tauri.localhost`，不是 `127.0.0.1:1420` |
| 两个官网 | 都已是新版本内容（见 9.1「核对官网」） |

## 9.1 官网部署（GitHub Pages + Cloudflare Pages）

官网是纯静态站，源码在仓库 `site/`（`index.html` + `logo.png` + `.nojekyll`），
同一份产物部署到两个平台，**互相独立、各自缓存**：

| 部署 | 地址 | 更新方式 |
|---|---|---|
| GitHub Pages | `https://wendelldai-tech.github.io/ShineKy/` | `.github/workflows/pages.yml` 的 `deploy` job |
| Cloudflare Pages | `https://shineky.pages.dev/` | 同一 workflow 的 `deploy-cloudflare` job（项目 `shineky`，生产分支 `main`） |

### 触发条件

```yaml
on:
  push:
    branches: [main]
    paths: ["site/**", ".github/workflows/pages.yml"]
  workflow_dispatch:
```

只改 Rust / Vue 代码**不会**触发官网部署，也不需要——官网内容只和 `site/` 有关。
发版时如果同时改了官网（版本号、下载链接、更新说明），把 `site/` 一起提交即可，
推送后自动跑；想单独刷新官网，用 `gh workflow run pages.yml --ref main`。

### 自动部署（日常走这条）

推送 `site/**` 到 `main` 后，`pages.yml` 两个 job 并行跑：

```powershell
gh run list --workflow pages.yml --limit 3
gh run view <run-id> --json jobs
```

两个 job 都应 `success`。重点看 `deploy-cloudflare` 的步骤：
`Check Cloudflare Pages secrets` → `Checkout` → `Deploy to Cloudflare Pages` 三步
必须都是 `success`；如果后两步是 `skipped`，说明 secret 没配上（见下）。

### 一次性配置 Cloudflare Secret

两个 secret 已于 2026-12-19 配置到 GitHub 仓库，**正常情况下不需要再做**。

1. Cloudflare 控制台 → My Profile → **API Tokens** → Create Token，
   模板选 **Edit Cloudflare Workers**（它包含 Pages 读写权限），Account Resources
   选中目标账号 → Create → 复制 token（`cfat_` 开头，只显示一次）。
2. Account ID 在 Cloudflare 控制台首页右侧，或任意域名的 Overview 页右下角。
   本项目的是 `34c08f9d44806247f722b4bb7f624e3a`。
3. 写入 GitHub 仓库 Secrets（`gh secret set` 从 stdin 读值，不经过命令行参数，
   不会留在 PowerShell 历史里）：

```powershell
$env:GH_TOKEN = Get-StoredToken "git:https://github.com"
$repo = "WendellDai-TECH/ShineKy"
"<cfat_...>"    | gh secret set CLOUDFLARE_API_TOKEN --repo $repo
"<account-id>"  | gh secret set CLOUDFLARE_ACCOUNT_ID --repo $repo
gh secret list --repo $repo      # 应列出这两个名字
```

4. 手动触发一次验证：`gh workflow run pages.yml --repo $repo --ref main`。

> **不要用 `CLOUDFLARE_API_TOKEN=xxx` 这种命令行前缀方式传 token**，
> 它会进入 shell 历史。也不要把 token 写进任何文件或提交。

### 手动部署（CI 不可用时）

本机没登录 wrangler 也能部署，用环境变量注入（只对当前 PowerShell 进程有效）：

```powershell
$env:CLOUDFLARE_ACCOUNT_ID = "34c08f9d44806247f722b4bb7f624e3a"
$env:CLOUDFLARE_API_TOKEN  = "<cfat_...>"
$env:WRANGLER_HIDE_BANNER  = "true"      # 只接受 "true"/"false"，写 1 会报错
npx --yes wrangler pages deploy site --project-name=shineky --branch=main --commit-dirty=true
```

输出末尾会给出本次部署的预览地址（`https://<hash>.shineky.pages.dev`），
生产域名 `shineky.pages.dev` 同时生效。

**验证 token 时注意**：`/user/tokens/verify` 对只有 Pages 权限的 token 会返回
`Invalid API Token`（code 1000），这是**误报**——它需要 User → API Tokens → Read
权限。真正该测的是项目接口：

```powershell
curl.exe -sS -H "Authorization: Bearer $env:CLOUDFLARE_API_TOKEN" `
  "https://api.cloudflare.com/client/v4/accounts/$env:CLOUDFLARE_ACCOUNT_ID/pages/projects/shineky"
```

返回 `"success": true` 且 `name: shineky` 即正常。

### 核对官网

```powershell
$gh = (curl.exe -sS --max-time 30 -H "Cache-Control: no-cache" 'https://wendelldai-tech.github.io/ShineKy/') -join "`n"
# pages.dev 国内直连常超时，走本机代理 7897
$cf = (curl.exe -sS --max-time 30 -x http://127.0.0.1:7897 -H "Cache-Control: no-cache" 'https://shineky.pages.dev/') -join "`n"
"GH  len=$($gh.Length)  v025=" + ([regex]::Matches($gh, '0\.2\.5')).Count
"CF  len=$($cf.Length)  v025=" + ([regex]::Matches($cf, '0\.2\.5')).Count
```

两边长度应一致（差几十字节以内属正常），版本号出现次数应相同。
若 Cloudflare 明显偏小或没有新版本号 → 它没有同步，
去 `gh run list --workflow pages.yml` 看 `deploy-cloudflare` 是否被跳过。

### 历史：为什么曾经不同步

2026-12-14 官网首次上线时 Cloudflare 是本机手动部署的，当时 GitHub Secrets
**没有**配 Cloudflare 凭据，workflow 里的检查步骤会输出 `configured=false` 并跳过。
之后多次推送 `site/` 只更新了 GitHub Pages，`shineky.pages.dev` 一直停留在旧版本，
直到 2026-12-19 配好 secret 才打通。现在两份部署都由同一次推送驱动。

## 附：运行时兜底

即使包发错了，`src-tauri/src/main.rs` 的 `setup` 里还有一道防线：
Release 构建启动后轮询主窗口 URL（250ms × 40 次，共 10 秒），
若始终不是 `tauri://` / `tauri.localhost`，就用绝对地址重定向到
`http://tauri.localhost/index.html`。
所以最坏情况是白等几秒，不会停在「拒绝连接」页面。
