<div align="center">

<p><strong>English</strong> | <a href="README.zh-CN.md">简体中文</a></p>

<img src="src/assets/logo.png" alt="ShineKy Logo" width="88" height="88" />

<h1>ShineKy (闪启)</h1>

<p><strong>A lightweight, local-first Windows quick launcher built with Tauri 2, Rust, and Vue 3</strong></p>

<p>Press <code>Alt+Space</code> to search apps, files, folders, URLs, Everything index, web engines, and terminal commands, or manage categorized visual boards from a single portable Windows executable. Select a file in Explorer or on the desktop and tap <code>Space</code> twice to open an instant preview window for images, documents, spreadsheets, archives and media.

<p>The interface ships in <strong>简体中文, English, 日本語, 한국어, Deutsch, Español and Français</strong>. It follows the OS language by default and can be pinned in Settings → General; personal data such as item names, categories and paths is never translated.</p></p>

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
  <a href="https://wendelldai-tech.github.io/ShineKy/">Website</a> ·
  <a href="https://shineky.pages.dev/">Cloudflare Pages</a> ·
  <a href="https://gitee.com/SmartVision/ShineKy">Gitee</a> ·
  <a href="#why-shineky">Why ShineKy</a> ·
  <a href="#highlights">Highlights</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#getting-started">Getting Started</a> ·
  <a href="#build-from-source">Build from Source</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

## Why ShineKy

- **Local-first and private** All launcher entries, category orders, custom icons, and preferences stay in `%LOCALAPPDATA%\ShineKy\shineky.db` (SQLite WAL mode) with automatic schema migration and zero telemetry.
- **Safe non-destructive management** Removing an item deletes only the launcher entry inside ShineKy while keeping the original file or folder untouched on disk. Restoring a backup automatically saves a pre-restore safety snapshot first.
- **Dual-window workflow** Switch smoothly between the full categorized launcher board and the floating Quick Search bar. Both windows stay mutually exclusive and toggle cleanly via global hotkeys or system tray.
- **Instant file preview** Select a file or folder in Explorer or on the desktop and double-tap `Space` (fully customizable to any chord or double-tap key). The standalone preview window supports images, highlighted text/code, Markdown, PDF, Office (`docx`/`xlsx`/`pptx`), Excel-style CSV grids, archive detail lists, fonts, audio/video and folders, with content-aware sizing, a pin-to-top mode and isolated multi-window previews.
- **Millisecond Everything IPC search** Connects directly to a running [Everything](https://www.voidtools.com/) service over the native `WM_COPYDATA` IPC protocol with zero external CLI dependencies, supporting `/all`, `/f`, and `/fo` filters.
- **Deep Windows shell integration** Extracts clean 48×48 icons (without shortcut arrow overlays) from `.exe`, `.dll`, `.lnk`, and associated document apps, plus Run as Administrator, Open With, native Explorer context menus, and desktop shortcut creation.
- **Rich offline icon customization** Choose from embedded executable icons, system folder icons, website title & Favicon fetching, custom text badges, 360 offline Lobe Icons, 40,800 offline WithIcons (1,200 icons × 34 styles with on-demand Brotli decompression), or your own local icon folders.
- **Portable single-file build** Builds directly as a standalone portable `shineky.exe` backed by the native Windows WebView2 runtime.

## Highlights

| Feature | Details |
| --- | --- |
| **Collapsible Left Sidebar & Layouts** | Categorized navigation with click or hover switching, long-press drag reordering, plus independent Grid, List, and Cover layouts. Hold `Ctrl + Mouse Wheel` over the item board to resize grid icons smoothly. |
| **Quick Search Hub (`Alt+Space`)** | Four dedicated tabs (`Launcher`, `Everything`, `Web`, `Terminal`) with customizable direct-open shortcuts (`Alt+1`–`Alt+4`), optional auto-hide on blur, and instant toggle between Quick Search and the full window. |
| **Global Instant File Preview (default `Space` × 2)** | Trigger a customizable global hotkey with a file or folder selected in Explorer or on the desktop. The standalone preview window renders images, highlighted text/code, Markdown, PDF, Office (`docx`/`xlsx`/`pptx`), Excel-style CSV tables, archive details (native ZIP; 7z/RAR/TAR via a locally installed 7-Zip), fonts, audio/video and folders. Windows hug content size within 92% of the monitor work area; the pin button keeps a window always on top while further previews open in new windows; optional hide-on-blur and per-window asset allow-lists keep previews isolated and safe. |
| **Everything Local Search** | Queries local disks directly through Everything's native IPC when Everything is running, supports `F3` expansion up to 100 results, Enter to open, and right-click to reveal in Explorer. |
| **Web Search & Custom Browsers** | Built-in Google, Bing, Baidu, and GitHub engines with prefix triggers (such as `bd keyword`, `g keyword`, `gh keyword`), custom engine management, and automatic Chrome / Edge detection. |
| **Visible Terminal Execution** | Launches commands in a visible CMD or PowerShell window (`CREATE_NEW_CONSOLE`), with configurable keep-open toggle and persistent command history. |
| **Full Context Menu & Shortcuts** | Run as Admin (`A`), Open With (`W`), Open File Location (`F`), Native Explorer Menu (`X`), Copy Path (`C`), Create Desktop Shortcut (`S`), New Item (`N`), Sort by Name (`R`), Edit (`E`), Change Icon, and Remove. |
| **Drag-and-Drop Everywhere** | Drop local files, folders, `.lnk`, or `.url` files onto the window to import automatically. Drag launcher items to reorder within a category or move across sidebar categories. |
| **Themes & Acrylic Frosted Glass** | Five color skins (Aurora Blue, Emerald Mist, Sunset Coral, Violet Dusk, Ink Slate), Light / Dark / System modes, adjustable corner radius, window opacity, and Windows Acrylic blur. |
| **Icon Picker & Built-in Libraries** | Supports multi-icon EXE/DLL extraction, website Favicon/title fetching, text badge generator, 360 offline Lobe Icons, 40,800 offline WithIcons (34 styles), and read-only recursive Local Icon Library Directories with automatic PNG downscaling. |
| **Environment Variables & Backups** | Define custom `%VAR%` placeholders expanded only at launch/inspection time while keeping raw paths in SQLite. Export and merge-restore JSON backups with automatic pre-restore snapshots. |

## Shortcuts

All primary hotkeys can be customized in **Settings → General / Quick Search** and inspected anytime via the in-app **Shortcuts Guide** dialog.

| Action | Default Shortcut |
| --- | --- |
| Toggle Quick Search window | `Alt+Space` |
| Toggle Main window | `Alt+Shift+Space` (optional double-tap `Ctrl` or `Alt`) |
| Preview selected Explorer / desktop item | `Space` × 2 (default; record any chord or double-tap key) |
| Close preview / release pinned window | `Esc` (or `Space`) |
| Switch to previous / next same-type preview | `↑` / `↓` |
| Open Quick Search directly to Launcher / Everything / Web / Terminal | `Alt+1` / `Alt+2` / `Alt+3` / `Alt+4` |
| Cycle Quick Search sources | `Tab` / `Shift+Tab` |
| Expand Quick Search results | `F3` |
| Resize grid icons (hover over item board) | `Ctrl + Mouse Wheel` |
| Close Quick Search / active dialog | `Esc` |

## Getting Started

ShineKy currently ships as a portable Windows executable (`shineky.exe`) requiring Windows 10 or Windows 11 with Microsoft Edge WebView2 (pre-installed on modern Windows).

1. Download the latest portable package from [GitHub Releases](https://github.com/WendellDai-TECH/ShineKy/releases) (unzip `ShineKy-*-windows-x64-portable.zip` or run `ShineKy-*-windows-x64.exe` directly in any folder).
2. Launch `shineky.exe`. The icon appears in the Windows system tray (double-click to open, right-click for **Open ShineKy**, **Settings**, and **Exit**).
3. Drag files, folders, `.lnk`, or `.url` shortcuts onto the board, or click **Add** to register apps, folders, and websites.
4. Press `Alt+Space` anytime to search and launch.
5. Select a file in Explorer and double-tap `Space` within 400 ms to preview it; `Esc` closes, `↑`/`↓` walks sibling files, and the titlebar pin keeps the window on top.

## Build from Source

### Prerequisites

- Windows 10 / 11 (x64)
- [Node.js](https://nodejs.org/) (v20+)
- [Rust](https://www.rust-lang.org/) toolchain (`stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools (Desktop development with C++ + Windows 10/11 SDK)
- Microsoft Edge WebView2 Runtime

### Commands

```powershell
# Install frontend dependencies
npm install

# Frontend type-check and production build
npm run build

# Rust formatting check and unit tests
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml

# Run desktop development mode
npm run tauri -- dev

# Build standalone portable executable (src-tauri/target/release/shineky.exe)
npm run desktop
```

## Project Structure

```text
ShineKy/
├── src/                        # Vue 3 + TypeScript frontend
│   ├── App.vue                 # Main window, Quick Search, Settings, Icon Picker, Dialogs
│   ├── preview/                # Standalone preview window: renderers for image/text/CSV/Office/archive/font
│   ├── bridge.ts               # Tauri IPC bridge & browser preview fallback
│   ├── types.ts                # Shared TypeScript interfaces
│   ├── style.css               # Skins, light/dark themes, acrylic glass, responsive layout
│   └── assets/lobe-icons.json  # Lazy-loaded offline Lobe Icons bundle (360 brands, MIT)
├── src-tauri/                  # Tauri 2 + Rust backend
│   ├── src/main.rs             # Window lifecycle, tray, global keyboard hook, Tauri commands
│   ├── src/preview/            # Explorer selection COM, asset protocol, archive listing, size fitting
│   ├── src/store.rs            # SQLite WAL storage, migrations, backup export/restore
│   ├── src/icon.rs             # Win32 icon extraction, WinHTTP Favicon fetcher, local icon dirs
│   ├── src/everything.rs       # Zero-dependency Everything WM_COPYDATA IPC client
│   ├── src/shell_actions.rs    # Run as Admin, Open With, native IContextMenu, shortcuts
│   ├── src/withicons.rs        # On-demand Brotli decompressor for 40,800 WithIcons SVGs
│   └── assets/withicons/       # Pre-compressed Brotli icon packs (34 styles × 1,200 icons)
├── scripts/                    # Reproducible asset packaging scripts
└── site/                       # Project homepage deployed to GitHub Pages
```

## Contributing & Security

- Bug reports, feature ideas, and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a PR.
- Local data safety guarantees and vulnerability reporting details are documented in [SECURITY.md](SECURITY.md).

## License and Credits

ShineKy is free and open-source software licensed under the [GNU General Public License v3.0 (GPL-3.0)](LICENSE), Copyright © 2026 **Wendell Dai**.

You may use, study, modify, and redistribute this software under the terms of the GNU GPL v3.0. This program is distributed in the hope that it will be useful, WITHOUT ANY WARRANTY. Third-party open-source dependencies retain their respective GPL-3.0-compatible licenses listed below.

Built with and grateful to these open-source projects

- [Tauri 2](https://tauri.app/) (MIT / Apache-2.0)
- [Vue 3](https://vuejs.org/) & [Vite](https://vite.dev/) (MIT)
- [Lucide Icons](https://lucide.dev/) (ISC)
- [@lobehub/icons-static-svg](https://github.com/lobehub/lobe-icons) (MIT)
- [with icons](https://github.com/withevergrow/withicons) (MIT)
- [rusqlite](https://github.com/rusqlite/rusqlite) / SQLite (MIT / Public Domain)
- [windows-sys](https://github.com/microsoft/windows-rs), [serde](https://serde.rs/), [png](https://github.com/image-rs/image-png) (MIT / Apache-2.0)
- [rfd](https://github.com/PolyMeilex/rfd) (MIT) & [brotli-decompressor](https://github.com/dropbox/rust-brotli-decompressor) (BSD-3-Clause / MIT)
- [@vue-office/docx](https://github.com/501351981/vue-office) / [@vue-office/excel](https://github.com/501351981/vue-office) / [@vue-office/pptx](https://github.com/501351981/vue-office) & [vue-demi](https://github.com/vueuse/vue-demi) (MIT)
- [markdown-it](https://github.com/markdown-it/markdown-it) (MIT), [highlight.js](https://github.com/highlightjs/highlight.js) (BSD-3-Clause) & [zip](https://crates.io/crates/zip) (MIT)
- [7-Zip](https://www.7-zip.org/) (optional external tool; only invoked read-only when listing `.7z` / `.rar` / `.tar` archives and not bundled with ShineKy)
