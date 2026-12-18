#!/usr/bin/env node
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

/**
 * Fails the build when the produced executable still points at the Vite dev
 * server.
 *
 * `tauri build` swaps `devUrl` for the embedded `frontendDist`, but a bare
 * `cargo build --release` keeps `devUrl`, so the app opens
 * `http://127.0.0.1:1420` and shows "connection refused" for anyone who is not
 * running Vite. That is exactly the kind of mistake that should never reach a
 * release, so this check runs after every release build.
 *
 * Usage: node scripts/verify-bundle.mjs <path-to-exe>
 * Exit code 0 = bundled, 1 = still pointing at the dev server.
 */

import { readFileSync, existsSync } from "node:fs";

const target = process.argv[2];
if (!target) {
  console.error("usage: node scripts/verify-bundle.mjs <path-to-exe>");
  process.exit(2);
}

if (!existsSync(target)) {
  console.error(`verify-bundle: ${target} does not exist.`);
  process.exit(2);
}

const bytes = readFileSync(target);
const text = bytes.toString("latin1");

// `tauri build` embeds the built `dist/` into the binary: the app shell's
// mount point and the hashed asset names are both present as plain bytes.
// A bare `cargo build --release` skips that step entirely, so neither string
// exists — and at runtime the app opens the dev server instead.
//
// `tauri.localhost` is deliberately NOT used as the probe: it is the custom
// protocol handler's own name and is present in every Tauri binary either way.
const PROBES = ["assets/index-", "/assets/"];

const missing = PROBES.filter((probe) => !text.includes(probe));
if (missing.length > 0) {
  console.error(
    `verify-bundle: ${target} does not look like a bundled build.`,
  );
  console.error(
    `verify-bundle: missing ${JSON.stringify(missing)} — the frontend was not embedded.`,
  );
  console.error(
    "verify-bundle: build with `pnpm desktop` (tauri build), not a bare `cargo build --release`.",
  );
  process.exit(1);
}

console.log(
  `verify-bundle: OK — ${target} embeds the frontend.`,
);
