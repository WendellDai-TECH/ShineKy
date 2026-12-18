# Contributing to ShineKy

Thank you for your interest in improving ShineKy.

## Development Setup

1. Install Node.js 20+, Rust (`stable-x86_64-pc-windows-msvc`), and Visual Studio 2022 Build Tools with the Windows 10/11 SDK.
2. Run `npm install` in the repository root.
3. Launch desktop dev mode with `npm run tauri -- dev`.

## Verification Before Opening a Pull Request

Run the frontend type-check/build and Rust formatting/test checks locally before submitting changes

```powershell
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
```

If your change affects native Windows shell behavior, tray/hotkeys, or desktop packaging, also verify a portable release build

```powershell
npm run desktop
```

Never build a release with a bare `cargo build --release`: Tauri only swaps
`devUrl` for the embedded frontend during `tauri build`, so a bare cargo build
ships an executable that tries to reach the Vite dev server. `npm run desktop`
runs `scripts/verify-bundle.mjs` afterwards and fails if the frontend is
missing. The full checklist lives in [RELEASING.md](RELEASING.md).

## Guidelines

- Keep all user file operations non-destructive. Removing a launcher record or icon directory must never move or delete original files on disk.
- Preserve backwards compatibility for `%LOCALAPPDATA%\ShineKy\shineky.db` when adding SQLite columns or settings keys.
- Avoid bundling third-party icon assets without clear open-source redistribution rights.
- Describe what was verified on a real Windows desktop run and call out anything still unverified in your PR description.
