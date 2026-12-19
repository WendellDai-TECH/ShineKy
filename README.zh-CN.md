<div align="center">

<p><a href="README.md">English</a> | <strong>简体中文</strong></p>

<img src="src/assets/logo.png" alt="ShineKy 闪启 Logo" width="88" height="88" />

<h1>ShineKy 闪启</h1>

<p><strong>轻量、本地优先的 Windows 快速启动器，基于 Tauri 2 + Rust + Vue 3 构建</strong></p>

<p>按下 <code>Alt+Space</code> 随时检索启动项、Everything 本地文件、网络搜索与终端命令，或通过左侧分类面板高效管理常用软件、文件夹与网址；在资源管理器或桌面选中文件后连按两次 <code>Space</code>，即可像 macOS 的 Quick Look 一样秒开独立预览窗——<strong>无需打开文件、无需关联程序</strong>，覆盖 <strong>112 种文件格式</strong>（图片、代码、Markdown、PDF、Office 全家桶、压缩包、字体、音视频等 12 大类），单文件免安装运行。

<p>界面内置 <strong>简体中文、English、日本語、한국어、Deutsch、Español、Français</strong> 7 种语言，默认跟随系统语言，也可在「设置 → 常规」中手动固定；项目名称、分类与路径等个人数据始终保持原样。</p></p>

<p>
  <a href="https://github.com/WendellDai-TECH/ShineKy/releases"><img src="https://img.shields.io/github/v/release/WendellDai-TECH/ShineKy?label=release" alt="Release" /></a>
  <a href="https://github.com/WendellDai-TECH/ShineKy/releases"><img src="https://img.shields.io/github/downloads/WendellDai-TECH/ShineKy/total" alt="Downloads" /></a>
  <a href="https://github.com/WendellDai-TECH/ShineKy/actions/workflows/ci.yml"><img src="https://github.com/WendellDai-TECH/ShineKy/actions/workflows/ci.yml/badge.svg?branch=main" alt="Windows CI" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows" alt="Windows 10 | 11" />
  <img src="https://img.shields.io/badge/Tauri-2.x-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust-2021-DEA584?logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Vue-3%20%2B%20TypeScript-42B883?logo=vuedotjs&logoColor=white" alt="Vue 3 + TypeScript" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0" /></a>
</p>

<p>
  <a href="https://wendelldai-tech.github.io/ShineKy/">项目官网</a> ·
  <a href="https://shineky.pages.dev/">Cloudflare Pages</a> ·
  <a href="https://gitee.com/SmartVision/ShineKy">Gitee</a> ·
  <a href="#为什么选择-shineky">特性亮点</a> ·
  <a href="#核心功能一览">核心功能</a> ·
  <a href="#常用快捷键">快捷键</a> ·
  <a href="#快速上手">快速上手</a> ·
  <a href="#源码构建">源码构建</a> ·
  <a href="CHANGELOG.md">更新日志</a>
</p>

</div>

## 为什么选择 ShineKy

- **本地优先、隐私透明** 所有启动项、分类顺序、自定义图标与偏好设置全部保存在本机 `%LOCALAPPDATA%\ShineKy\shineky.db`（SQLite WAL 模式），支持旧表自动无损迁移，无账号体系、无遥测上报。
- **无损管理与安全备份** 移除启动项或本地图标目录仅解除软件内记录，绝不移动或删除硬盘上的原文件。导入备份恢复前会自动写入带时间戳的安全快照。
- **双窗口互斥协同** 完整主面板与独立悬浮快速搜索窗互斥切换，既支持可视化分类整理，也满足键盘流毫秒唤起。
- **全局极速文件预览（类 macOS Quick Look）** 在资源管理器或桌面选中文件/文件夹后默认双击 `Space`（可在设置中自由录制为任意组合键或双击键），弹出独立预览窗；**支持 112 种格式**——图片（10 种）、代码（40 种，含语法高亮）、文本（16 种）、Markdown、PDF、Office（12 种：docx/xlsx/pptx 及宏/模板/二进制变体）、CSV 类 Excel 表格、压缩包（9 种，列表明细）、字体（5 种，字形预览）、音频（8 种）、视频（5 种）、文件夹与二进制文件信息。支持滚轮缩放、内容自适应窗口、图钉固定置顶与多窗隔离。
- **零依赖 Everything 本地搜索** 直接通过 Windows 原生 `WM_COPYDATA` 协议与本机运行中的 [Everything](https://www.voidtools.com/) 服务通信，无需额外安装 `ES.exe`，支持 `/all`、`/f`、`/fo` 过滤语法。
- **原生 Windows 壳层能力** 自动提取 `.exe`、`.dll`、`.lnk` 及文档关联默认应用的高清无箭头图标，完整集成管理员运行、打开方式、原生资源管理器右键菜单与创建桌面快捷方式。
- **全场景自定义图标体系** 支持提取程序内嵌多图标、文件夹系统图标、网页标题与 Favicon 抓取、文字矢量徽章生成，并内置 360 个离线 Lobe Icons、40,800 个离线 WithIcons（1,200 图标 × 34 种风格按需 Brotli 解压）以及本机自定义图标目录扫描。
- **免安装单文件形态** 复用系统原生 WebView2，直接输出单个免安装 `shineky.exe`。

## 核心功能一览

| 模块 | 功能说明 |
| --- | --- |
| **左侧可折叠分类栏与独立布局** | A 方案左侧分类导航，支持收起为仅图标、点击或悬停切换、长按拖动排序。右侧支持平铺、列表、封面三种独立布局，悬停面板按住 `Ctrl + 滚轮` 可等比例缩放平铺图标。 |
| **快速搜索中心（`Alt+Space`）** | 内置「启动项 / Everything / 网络 / 命令行」四个选项卡，支持独立快捷键直达（`Alt+1`–`Alt+4`）、失焦自动隐藏开关以及与完整窗口的一键互切。 |
| **全局快捷文件预览（类 macOS Quick Look，默认双击 `Space`）** | 在资源管理器或桌面选中文件/文件夹后触发可自定义全局快捷键。**112 种格式 / 12 大类**：图片 10、代码 40（语法高亮）、文本 16、Markdown、PDF、Office 12（docx/xlsx/pptx 及宏/模板/二进制变体）、CSV 类 Excel 表格、压缩包 9（zip 原生解析；7z/rar/tar/gz 通过本机 7-Zip 列目录）、字体 5（字形预览）、音频 8、视频 5、文件夹、二进制文件信息。窗口按内容自适应并限制在屏幕工作区 92% 内；图钉可固定置顶，固定后继续预览其它文件自动新建窗口；失焦自动隐藏可配置，每个预览窗拥有独立的安全访问白名单。 |
| **Everything 本地文件检索** | 本机启动 Everything 后即时可用，支持 `F3` 展开最多 100 条结果、回车直接打开、右键在资源管理器中定位所在目录。 |
| **网络搜索与浏览器选择** | 预置 Google、必应、百度、GitHub 搜索引擎并支持前缀触发（如 `bd 关键词`、`g 关键词`、`gh 关键词`），支持自定义引擎、代理测试与自动检测 Chrome / Edge。 |
| **独立可见终端命令执行** | 通过 `CREATE_NEW_CONSOLE` 拉起可见的 CMD 或 PowerShell 窗口执行命令，支持切换「执行后保留窗口 / 自动关闭」并持久化命令历史。 |
| **完整右键菜单与字母快捷键** | 支持管理员身份运行（`A`）、打开方式（`W`）、打开文件所在位置（`F`）、原生资源管理器菜单（`X`）、复制完整路径（`C`）、创建桌面快捷方式（`S`）、新建（`N`）、按名称排序（`R`）、编辑（`E`）、更换图标与移除。 |
| **全方位拖放体验** | 外部拖入文件、文件夹、`.lnk`、`.url` 自动识别并去重导入。面板内指针拖动可调整启动项顺序，拖到左侧分类即可修改归属。 |
| **五套皮肤与亚克力磨砂外观** | 提供极光蓝、翠雾绿、落日珊瑚、暮紫星河、墨韵青石五套皮肤，支持浅色 / 深色 / 跟随系统、圆角滑块、透明度滑块与 Windows 亚克力磨砂玻璃。 |
| **多来源图标选择器** | 文件多图标提取、文件夹内程序与 `shell32.dll` 系统图标、网址标题（UTF-8/GB18030）与 Favicon 抓取、自定义颜色文字徽章、离线 360 品牌 Lobe Icons、离线 40,800 个 WithIcons（34 种风格）以及只读递归扫描本机图标目录（大尺寸 PNG 自动缩图）。 |
| **自定义环境变量与 JSON 备份** | 支持自定义 `%变量名%`，数据库保留原始路径、仅在启动与提取图标时动态展开。支持完整导出与去重合并恢复 JSON 备份。 |

### 预览支持的文件格式（112 种 / 12 大类）

像 macOS 的 Quick Look：选中文件按 `Space` × 2 即开，不启动关联程序、不改文件。

| 类别 | 数量 | 格式 |
|---|---|---|
| 图片 | 10 | `png` `jpg` `jpeg` `gif` `webp` `bmp` `ico` `svg` `avif` `jfif` |
| 代码 | 40 | `js` `mjs` `cjs` `ts` `tsx` `jsx` `vue` `rs` `py` `go` `java` `kt` `c` `h` `cpp` `hpp` `cs` `css` `scss` `less` `sql` `sh` `bat` `ps1` `json` `xml` `yaml` `yml` `toml` `php` `rb` `swift` `m` `dart` `lua` `r` `scala` `gradle` `cmake` `proto`，含语法高亮 |
| 文本 | 16 | `txt` `log` `csv` `tsv` `ini` `cfg` `conf` `env` `gitignore` `editorconfig` `srt` `vtt` `ass` `ssa` `nfo` `me` |
| 网页 / Markdown | 3 | `html` `htm`（按源码高亮）、`md` `markdown`（渲染，禁用原始 HTML） |
| PDF | 1 | `pdf`（内置 WebView2 查看器） |
| Office | 12 | `docx` `docm` `dotx` `xlsx` `xlsm` `xltx` `xlsb` `xls` `pptx` `pptm` `potx` `ppsx` |
| 表格 | 1 | `csv`（类 Excel 网格，公式结果与列类型识别） |
| 压缩包 | 9 | `zip`（Rust 原生解析）`7z` `rar` `tar` `gz` `tgz` `bz2` `xz` `zst`（通过本机 7-Zip 只读列目录） |
| 字体 | 5 | `ttf` `otf` `woff` `woff2` `ttc`（字形 specimen 渲染） |
| 音频 | 8 | `mp3` `wav` `flac` `ogg` `m4a` `aac` `opus` `wma` |
| 视频 | 5 | `mp4` `webm` `mov` `mkv` `m4v` |
| 其他 | — | 文件夹（列表浏览）、二进制（`exe` `dll` `so` `dylib` 等文件信息）、无扩展名文件（内容嗅探按文本/二进制处理） |

> 压缩包仅列出目录内容，不向磁盘解压；`7z` / `rar` / `tar` 系列需本机已安装 7-Zip。

## 常用快捷键
## 常用快捷键

所有主要全局与窗内快捷键均可在 **设置 → 常规 / 快速搜索** 中自由录制，并可随时通过顶部「快捷键说明」弹窗查看当前生效键位。

| 操作 | 默认快捷键 |
| --- | --- |
| 显示 / 隐藏快速搜索窗口 | `Alt+Space` |
| 显示 / 隐藏完整主窗口 | `Alt+Shift+Space`（可在设置中开启双击 `Ctrl` 或双击 `Alt`） |
| 预览资源管理器 / 桌面选中项 | `Space` × 2（默认，可录制为任意组合键或双击键） |
| 关闭预览窗 / 释放固定窗口 | `Esc`（或 `Space`） |
| 预览窗切换同目录同类型文件 | `↑` / `↓` |
| 直达快速搜索「启动项 / Everything / 网络 / 命令行」 | `Alt+1` / `Alt+2` / `Alt+3` / `Alt+4` |
| 切换快速搜索来源 | `Tab` / `Shift+Tab` |
| 展开快速搜索结果 | `F3` |
| 等比例缩放平铺图标（鼠标悬停分类面板） | `Ctrl + 滚轮` |
| 关闭快速搜索或当前弹窗 | `Esc` |

## 快速上手

当前采用免安装单文件发布形态，适用于 Windows 10 / 11（需已安装系统自带的 Microsoft Edge WebView2）。

1. 前往 [GitHub Releases](https://github.com/WendellDai-TECH/ShineKy/releases) 下载最新免安装版（解压 `ShineKy-*-windows-x64-portable.zip` 或直接将单文件 `ShineKy-*-windows-x64.exe` 放入任意文件夹双击运行）。
2. 程序常驻右下角系统托盘（双击打开主窗口，右键菜单包含「打开闪启」「设置」「退出」）。
3. 将桌面快捷方式、程序、文件夹或 `.url` 直接拖进窗口即可添加，也可以点击顶部「添加」手动创建。
4. 随时按 `Alt+Space` 呼出快速搜索，输入关键词回车启动。
5. 在资源管理器选中文件后 400 ms 内连按两次 `Space` 即可预览；`Esc` 关闭，`↑`/`↓` 切换同类文件，标题栏图钉可固定并置顶窗口。

## 源码构建

### 环境要求

- Windows 10 / 11（x64）
- [Node.js](https://nodejs.org/)（v20 及以上）
- [Rust](https://www.rust-lang.org/) 工具链（`stable-x86_64-pc-windows-msvc`）
- Visual Studio 2022 Build Tools（使用 C++ 的桌面开发 + Windows 10/11 SDK）
- Microsoft Edge WebView2 Runtime

### 常用命令

```powershell
# 安装前端依赖
npm install

# 前端类型检查与生产构建
npm run build

# Rust 代码格式校验与单元测试
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml

# 启动桌面开发模式
npm run tauri -- dev

# 构建免安装单文件可执行程序（输出至 src-tauri/target/release/shineky.exe）
npm run desktop
```

## 参与贡献与安全说明

- 欢迎提交 Issue 反馈问题或建议，贡献代码前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。
- 本地数据保护原则与安全问题反馈方式请参阅 [SECURITY.md](SECURITY.md)。

## 开源协议与致谢

ShineKy 基于 [GNU General Public License v3.0（GPL-3.0）](LICENSE) 开源，版权归属 **© 2026 Wendell Dai**。

你可在 GNU GPL v3.0 条款下自由使用、学习、修改与再分发本软件；衍生版本须保留版权声明并沿用 GPL-3.0 协议开源。本软件按“现状”提供，不附带任何担保。第三方开源组件各自保留其兼容的原始开源协议。

本项目使用并感谢以下开源组件

- [Tauri 2](https://tauri.app/)（MIT / Apache-2.0）
- [Vue 3](https://vuejs.org/) 与 [Vite](https://vite.dev/)（MIT）
- [Lucide Icons](https://lucide.dev/)（ISC）
- [@lobehub/icons-static-svg](https://github.com/lobehub/lobe-icons)（MIT）
- [with icons](https://github.com/withevergrow/withicons)（MIT）
- [rusqlite](https://github.com/rusqlite/rusqlite) / SQLite（MIT / Public Domain）
- [windows-sys](https://github.com/microsoft/windows-rs)、[serde](https://serde.rs/)、[png](https://github.com/image-rs/image-png)（MIT / Apache-2.0）
- [rfd](https://github.com/PolyMeilex/rfd)（MIT）与 [brotli-decompressor](https://github.com/dropbox/rust-brotli-decompressor)（BSD-3-Clause / MIT）
- [@vue-office/docx](https://github.com/501351981/vue-office) / [@vue-office/excel](https://github.com/501351981/vue-office) / [@vue-office/pptx](https://github.com/501351981/vue-office) 与 [vue-demi](https://github.com/vueuse/vue-demi)（MIT）
- [markdown-it](https://github.com/markdown-it/markdown-it)（MIT）、[highlight.js](https://github.com/highlightjs/highlight.js)（BSD-3-Clause）与 [zip](https://crates.io/crates/zip)（MIT）
- [7-Zip](https://www.7-zip.org/)（可选外部程序，仅在查看 `.7z` / `.rar` / `.tar` 等压缩包目录时调用本机已安装版本，不随本软件分发）
