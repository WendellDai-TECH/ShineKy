<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only
//
// Standalone tool window: the host opens `ext.html` and stashes the target
// (`skext://pkg#tool`) for this window's label; this shell picks it up on
// mount and renders the package's tool full-bleed. The hash is only a
// fallback for direct navigation.

import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Pin, PinOff, Minus, Square, Copy, X } from "lucide-vue-next";
import { api } from "../bridge";
import { setUiLanguage, detectSystemLanguage } from "../i18n";
import ExtensionRunner from "../components/ExtensionRunner.vue";
import { t } from "../i18n";

const target = ref(decodeURIComponent(location.hash.replace(/^#/, "")));
const ready = ref(false);
const bootError = ref("");
const pinned = ref(false);
const maximized = ref(false);
const toolTitle = computed(() => {
  const match = target.value.match(/^skext:\/\/[^#/]+#(.+)$/);
  return match ? decodeURIComponent(match[1]) : "工具";
});

function togglePin() {
  pinned.value = !pinned.value;
  getCurrentWindow()
    .setAlwaysOnTop(pinned.value)
    .catch((e) => console.error(e));
}

function syncMaximized() {
  getCurrentWindow()
    .isMaximized()
    .then((v) => (maximized.value = v))
    .catch(() => {});
}
function toggleMaximize() {
  const win = getCurrentWindow();
  win.isMaximized()
    .then((v) => (v ? win.unmaximize() : win.maximize()))
    .then(() => syncMaximized())
    .catch((e) => console.error(e));
}

let unlistenResize: (() => void) | null = null;
onBeforeUnmount(() => unlistenResize?.());

onMounted(async () => {
  try {
    const pending = await api.takeToolTarget();
    if (pending) target.value = pending;
    if (!target.value) {
      throw new Error("工具窗口未关联任何工具");
    }
    const settings = await api.settingsGet();
    const lang = settings.ui_language;
    setUiLanguage(lang === "system" || !lang ? detectSystemLanguage() : (lang as never));
    applyAppearance(settings);
  } catch (e) {
    bootError.value = e instanceof Error ? e.message : String(e);
    setUiLanguage(detectSystemLanguage());
  }
  ready.value = true;

  // Keep the maximize button's icon in sync when the user maximizes with the
  // keyboard, by double-clicking the title bar, or by dragging to a screen edge.
  syncMaximized();
  getCurrentWindow()
    .onResized(() => syncMaximized())
    .then((un) => {
      unlistenResize = un;
    })
    .catch(() => {});
});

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

</script>

<template>
  <div class="ext-standalone">
    <header class="ext-titlebar" data-tauri-drag-region>
      <strong data-tauri-drag-region>{{ toolTitle }}</strong>
      <span class="push" data-tauri-drag-region />
      <button
        class="icon-button ext-pin"
        :class="{ active: pinned }"
        :title="pinned ? t.title_unpin : t.title_pin"
        :aria-pressed="pinned"
        @click="togglePin"
      >
        <PinOff v-if="pinned" />
        <Pin v-else />
      </button>
      <button class="icon-button" :title="t.title_minimize" @click="getCurrentWindow().minimize()">
        <Minus />
      </button>
      <button class="icon-button" :title="maximized ? t.title_restore : t.title_maximize" @click="toggleMaximize">
        <Copy v-if="maximized" />
        <Square v-else />
      </button>
      <button class="icon-button close-button" :title="t.title_close_window" @click="getCurrentWindow().close()">
        <X />
      </button>
    </header>
    <div v-if="ready" class="ext-standalone-body">
      <ExtensionRunner :target="target" standalone />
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
.ext-titlebar {
  flex: none;
  height: 44px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px 0 16px;
  border-bottom: 1px solid var(--line);
  user-select: none;
}
.ext-titlebar strong {
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.push {
  flex: 1;
  align-self: stretch;
}
.icon-button {
  border: 0;
  background: transparent;
  color: var(--muted);
  width: 31px;
  height: 31px;
  border-radius: 8px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex: none;
}
.icon-button svg {
  width: 16px;
  height: 16px;
}
.icon-button:hover {
  color: var(--accent);
  background: var(--tint);
}
.icon-button.active {
  color: var(--accent);
  background: var(--tint);
}
.close-button:hover {
  background: #ee626218;
  color: #d75565;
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
