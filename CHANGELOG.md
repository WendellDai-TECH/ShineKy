# Changelog

All notable changes to ShineKy are documented in this file.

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
