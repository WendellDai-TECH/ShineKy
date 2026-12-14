# Changelog

All notable changes to ShineKy are documented in this file.

## [0.1.1] - 2026-12-14

### Added

- **7 Interface Languages / 7 种界面语言** Full localization of every built-in label, tooltip, placeholder, toast, dialog and tray menu in **Chinese (简体中文), English, Japanese (日本語), Korean (한국어), German (Deutsch), Spanish (Español) and French (Français)**. New `src/i18n/` module with a reactive message table, compile-time key completeness check across all languages, `{name}` interpolation, and automatic fallback to the source language for any missing key. Adding a new language only requires a locale file and one registration line. / 内置标签、提示、占位符、弹窗与托盘菜单全面支持中、英、日、韩、德、西、法 7 种语言，`src/i18n/` 模块提供响应式语言表、编译期键完整性校验、`{name}` 插值与缺失键自动回退，扩展新语言只需增加语言文件并注册一行。
- **Follow System Language, Override on Choice / 默认跟随系统，手动选择优先** The UI language defaults to `system`, matching the OS language automatically on first launch. Once the user picks a language in **Settings → General → Language**, that choice is always used and persisted in SQLite (`settings.ui_language`). Unknown system locales fall back to English. / 界面语言默认跟随系统，首次启动自动匹配操作系统语言；用户在「设置 → 常规 → 语言」手动选择后始终使用所选语言并持久化，未识别的系统语言回退英语。
- **User Data Is Never Translated / 用户数据不翻译** Item names, paths, user-created categories, search engine names and environment variable values are always displayed exactly as typed. The six built-in categories and "Recent" keep their stable Chinese identifiers in storage and are only localized at display time, so existing databases and backups stay fully compatible. / 项目名称、路径、用户自建分类、搜索引擎名称与环境变量值一律原样显示。内置分类与「最近使用」在存储层保留稳定标识，仅显示层本地化，旧数据库与备份完全兼容。
- **Localized System Tray / 托盘菜单本地化** Tray menu items (`Open ShineKy`, `Settings`, `Quit`) and tooltip now follow the effective UI language, including system-language detection via `GetUserDefaultLocaleName`, and are rebuilt immediately when the language changes. / 托盘菜单与提示跟随当前界面语言，支持系统语言自动检测，切换语言后即时重建。
- **Long-Text Adaptive Layout / 长文本自适应布局** Settings rows, mode buttons, sidebar navigation, switches, context menus, Quick Search tabs and dialogs now wrap and resize gracefully for longer German, French and Spanish strings; narrow layouts move labels onto their own line. / 设置行、模式按钮、侧栏导航、开关、右键菜单、快速搜索标签与弹窗在德语、法语、西班牙语等长文本下自动换行与伸缩，窄屏下标签独占一行。
- **Multilingual Project Website / 多语言项目官网** The website now offers a 7-language selector with browser-language auto-detection and `localStorage` memory, plus complete Japanese, Korean, German, Spanish and French dictionaries for every section. / 项目官网新增 7 语言下拉选择，自动检测浏览器语言并记忆，新增日、韩、德、西、法五套完整文案。
- **Dual Download Channels on the Website / 官网双下载通道** The hero section gained a `Gitee / GitHub` channel switch that retargets the portable ZIP, standalone EXE and source links, and the download card lists both Releases pages side by side. Release metadata is fetched from both providers so either one can serve as a fallback. / 官网首屏新增 `Gitee / GitHub` 通道切换，联动更新压缩包、单文件 EXE 与源码链接；下载卡片并列双 Releases 入口，并并发拉取双源发布信息互为补充。
- **Cloudflare Pages Deployment / Cloudflare Pages 部署** The site is published at `https://shineky.pages.dev/` with an optional GitHub Actions job that mirrors `site/` to Cloudflare when secrets are configured. / 官网已部署至 `https://shineky.pages.dev/`，并提供可选的 GitHub Actions 自动同步作业。

### Fixed

- **GitHub Update Check 403 / GitHub 更新检查 403** When `api.github.com` returns anonymous rate-limit `403` (common on shared proxy egress IPs), the updater now falls back to the public `releases.atom` feed and `expanded_assets` page, which are not subject to the 60 requests/hour API limit, and still returns full release notes and asset lists. No API key is embedded in the client or repository. / 当 `api.github.com` 因共享代理出口触发匿名限流 403 时，更新器自动回退到不受 60 次/小时限制的公开 `releases.atom` 与 `expanded_assets` 页面，仍可获取完整更新说明与附件列表；客户端与代码库均不嵌入任何 API Key。
- **Footer Skin Name Not Localized / 底栏主题名未本地化** The main window footer rendered the raw stored skin identifier; it now uses the same localized label as the Appearance settings page. / 主窗口底栏此前直接显示皮肤存储值，现与外观设置页使用同一本地化名称。
- **Source Labels Simplified / 更新源文案精简** Update source and repository labels now read `Gitee` and `GitHub` without redundant qualifiers. / 更新源与仓库按钮统一显示为 `Gitee` 与 `GitHub`。
- **Editor Icon Header Layout / 编辑弹窗图标区布局** Icon library actions moved to their own row and the editor sheet widened, resolving the cramped header when an SSL VPN file item is edited. / 图标库操作按钮独立成行并加宽弹窗，修复编辑 SSL VPN 文件项目时头部拥挤的问题。

### Changed

- **Version Source of Truth / 版本号单一来源** The version displayed in About, Settings, Diagnostics and the Update dialog is now read from `package.json` at build time instead of being hardcoded in seven locale files. / 关于、设置、诊断与更新弹窗中的版本号改为构建时从 `package.json` 读取，不再在 7 个语言文件中硬编码。
- **Bundled portable build** is now produced from the `0.1.1` source with the new localization strings. / 免安装版基于 `0.1.1` 源码与新增本地化文案重新构建。

## [0.1.0] - 2026-12-14

### Added

- **Core Desktop Launcher** Tauri 2 + Rust + WebView2 container with Vue 3 + TypeScript frontend and local SQLite WAL persistence (`%LOCALAPPDATA%\ShineKy\shineky.db`) with automatic schema migrations.
- **Dual-Window Architecture** Full categorized launcher board (collapsible left sidebar, Grid / List / Cover layouts, `Ctrl + Wheel` icon scaling) and floating Quick Search bar with mutual exclusion and system tray integration (`Open ShineKy`, `Settings`, `Exit`).
- **Global Hotkeys** Low-level Windows keyboard hook (`WH_KEYBOARD_LL`) supporting customizable toggle hotkeys for Quick Search (`Alt+Space`), Main Window (`Alt+Shift+Space`, optional double-tap `Ctrl`/`Alt`), and direct Quick Search tab activation (`Alt+1`–`Alt+4`).
- **Everything Local File Search** Native `WM_COPYDATA` IPC integration with running Everything services supporting `/all`, `/f`, `/fo` filters, `F3` expansion, direct launch, and Explorer reveal.
- **Web Search & Visible Terminal** Prefix-triggered web search engines (Google, Bing, Baidu, GitHub, custom), browser auto-detection (Edge / Chrome), proxy configuration & testing, and visible CMD / PowerShell execution (`CREATE_NEW_CONSOLE`) with command history.
- **Windows Shell & Drag-and-Drop** Drag-and-drop import for files, folders, `.lnk`, and `.url`; pointer-based item reordering and cross-category moving; category reordering in both sidebar and settings; full right-click context menu (Run as Admin, Open With, Open Location, native Explorer `IContextMenu`, Copy Path, Create Desktop Shortcut, Sort, Edit, Change Icon, lossless Remove).
- **Icon Customization & Offline Libraries** Multi-icon EXE/DLL extraction, `.lnk` icon source resolution, folder EXE & `shell32.dll` system icons, `WinHTTP` website title (UTF-8/GB18030) and Favicon fetching, custom text badge generator, 360 offline Lobe Icons, 40,800 offline WithIcons (1,200 icons × 34 styles with on-demand Brotli decompression), and read-only recursive Local Icon Library Directories with automatic PNG downscaling.
- **Appearance, Environment Variables & Backups** Five skins, Light / Dark / System modes, corner radius, window opacity, Windows Acrylic blur, responsive titlebar overflow menu, About & Shortcuts dialogs, custom `%VAR%` path expansion, and safe JSON backup export/restore with pre-restore snapshots.
