# Security & Privacy Policy

## Local-First Data Guarantees

- **Local storage only** ShineKy stores its database (`shineky.db`) and pre-restore backup snapshots locally under `%LOCALAPPDATA%\ShineKy\`. It sends no telemetry or usage analytics.
- **Non-destructive file handling** Adding, editing, reordering, or removing launcher items and local icon directories never moves, modifies, or deletes user files on disk.
- **Explicit network actions** Network requests occur only when explicitly triggered by the user (opening a web search URL, fetching a website title/Favicon in the Add/Edit dialog, or clicking proxy connectivity test).
- **Transparent command execution** Commands submitted in the Quick Search Terminal tab execute in a visible Windows console window (`CREATE_NEW_CONSOLE`) triggered explicitly by user confirmation.

## Reporting a Vulnerability

If you discover a security issue in ShineKy (for example path handling, shell invocation, IPC parsing, or backup import safety), please open a private security advisory on GitHub or report the reproduction steps clearly via [GitHub Issues](https://github.com/WendellDai-TECH/ShineKy/issues) without including sensitive local files or credentials.
