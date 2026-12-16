<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only
//
// Standalone tool window: the host opens `ext.html?target=skext://pkg#tool`
// and this shell renders the package's tool full-bleed.

import { onBeforeUnmount, onMounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api } from "../bridge";
import { setUiLanguage, detectSystemLanguage } from "../i18n";
import ExtensionRunner from "../components/ExtensionRunner.vue";

const target = ref(decodeURIComponent(location.hash.replace(/^#/, "")));
const ready = ref(false);
const bootError = ref("");
let unlisten: (() => void) | null = null;

onMounted(async () => {
  if ("__TAURI_INTERNALS__" in window) {
    const { listen } = await import("@tauri-apps/api/event");
    listen<string>("ext-target", ({ payload }) => (target.value = payload))
      .then((un) => (unlisten = un))
      .catch(() => {});
  }
  try {
    const settings = await api.settingsGet();
    const lang = settings.ui_language;
    setUiLanguage(lang === "system" || !lang ? detectSystemLanguage() : (lang as never));
    applyAppearance(settings);
  } catch (e) {
    bootError.value = e instanceof Error ? e.message : String(e);
    setUiLanguage(detectSystemLanguage());
  }
  ready.value = true;
});
onBeforeUnmount(() => unlisten?.());

/** Mirror the host's theme / skin / corner so tools match the launcher. */
function applyAppearance(settings: Record<string, string>) {
  const theme = settings.theme ?? "system";
  const dark =
    theme === "dark" ||
    (theme === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.body.dataset.theme = dark ? "dark" : "light";
  const skin = settings.skin;
  if (skin) document.body.dataset.skin = skin;
  const corner = Number(settings.corner);
  if (Number.isFinite(corner)) {
    document.documentElement.style.setProperty("--corner", `${corner * 0.28}px`);
  }
}

function close() {
  if ("__TAURI_INTERNALS__" in window) getCurrentWindow().close();
  else window.close();
}
</script>

<template>
  <div class="ext-standalone">
    <div v-if="ready" class="ext-standalone-body">
      <ExtensionRunner :target="target" @back="close" />
    </div>
    <div v-else class="ext-standalone-boot">…</div>
    <pre v-if="bootError" class="ext-standalone-error">{{ bootError }}</pre>
  </div>
</template>

<style scoped>
.ext-standalone {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  background: var(--paper);
  color: var(--ink);
}
.ext-standalone-body {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.ext-standalone-boot {
  flex: 1;
  display: grid;
  place-items: center;
  color: var(--muted);
}
.ext-standalone-error {
  position: fixed;
  left: 12px;
  right: 12px;
  bottom: 12px;
  margin: 0;
  padding: 8px 10px;
  border-radius: 8px;
  background: color-mix(in srgb, #e5484d 12%, transparent);
  color: #c45524;
  font-size: 12px;
  white-space: pre-wrap;
}
</style>
