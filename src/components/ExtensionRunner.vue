<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { ChevronLeft, AlertTriangle } from "lucide-vue-next";
import { api } from "../bridge";
import { t, uiLanguage } from "../i18n";
import type { InstalledPackage } from "../types";

/**
 * Mounts a tool from an installed package.
 *
 * The package entry is an ESM module served by the `ext-asset` protocol. Its
 * bare imports (`vue`, `@shineky/tool-sdk`) were rewritten to the shared
 * runtime at build time, so all packages share one Vue instance with the host.
 * Nothing here uses eval/new Function: the host CSP has no `unsafe-eval`.
 */
const props = withDefaults(
  defineProps<{
    /** `skext://<pkgId>#<toolId>` */
    target: string;
    /** Supplied by the host window; the standalone tool window fetches it. */
    installed?: InstalledPackage[];
    /** Hide the back button (the window has its own title bar). */
    standalone?: boolean;
  }>(),
  { installed: () => [], standalone: false },
);

const fallbackInstalled = ref<InstalledPackage[]>([]);
const installedList = computed(() => (props.installed.length ? props.installed : fallbackInstalled.value));

const emit = defineEmits<{ (e: "back"): void }>();

const error = ref("");
const loading = ref(false);
const host = ref<HTMLElement | null>(null);
const pkg = shallowRef<InstalledPackage | null>(null);
const toolId = ref("");
let sdkCssLoaded = false;
let mounted: { unmount: () => void } | null = null;
let loadToken = 0;

/** The SDK's stylesheet lives next to its JS on the ext-asset scheme. */
function ensureSdkCss() {
  if (sdkCssLoaded || document.querySelector('link[data-skext-sdk-css]')) {
    sdkCssLoaded = true;
    return;
  }
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = "http://ext-asset.localhost/_shared/sdk/index.css";
  link.dataset.skextSdkCss = "";
  document.head.appendChild(link);
  sdkCssLoaded = true;
}

function parse(target: string): { pkgId: string; tool: string } | null {
  const m = target.match(/^skext:\/\/([^#/]+)#(.+)$/);
  return m ? { pkgId: m[1], tool: m[2] } : null;
}

/** ToolContext handed to every tool; gated by the package's declared permissions. */
function makeCtx(permissions: string[]) {
  const has = (p: string) => permissions.includes(p);
  const langMap: Record<string, "zh" | "en" | "ja" | "ko" | "de" | "es" | "fr"> = {
    zh: "zh", en: "en", ja: "ja", ko: "ko", de: "de", es: "es", fr: "fr",
  };
  let toastTimer: number | undefined;
  const toastEl = ref<HTMLElement | null>(null);
  return {
    lang: langMap[uiLanguage.value] ?? "en",
    storage: {
      async get<T>(key: string): Promise<T | undefined> {
        const raw = localStorage.getItem(`skext:${pkg.value?.id}:${toolId.value}:${key}`);
        return raw ? (JSON.parse(raw) as T) : undefined;
      },
      async set(key: string, value: unknown) {
        if (!has("storage")) throw new Error("此工具未声明 storage 权限");
        localStorage.setItem(`skext:${pkg.value?.id}:${toolId.value}:${key}`, JSON.stringify(value));
      },
    },
    clipboard: {
      async readText() {
        if (!has("clipboard:read")) throw new Error("此工具未声明 clipboard:read 权限");
        return navigator.clipboard.readText();
      },
      async writeText(text: string) {
        if (!has("clipboard:write")) throw new Error("此工具未声明 clipboard:write 权限");
        await navigator.clipboard.writeText(text);
        return true;
      },
    },
    toast(message: string) {
      window.clearTimeout(toastTimer);
      const el = toastEl.value ?? document.createElement("div");
      if (!toastEl.value) {
        el.className = "skext-toast";
        document.body.appendChild(el);
        toastEl.value = el;
      }
      el.textContent = message;
      el.classList.add("show");
      toastTimer = window.setTimeout(() => el.classList.remove("show"), 2200);
    },
  };
}

async function mount() {
  const parsed = parse(props.target);
  const token = ++loadToken;
  error.value = "";
  mounted?.unmount();
  mounted = null;
  if (!parsed) {
    error.value = "无效的工具地址";
    return;
  }
  if (!props.installed.length && !fallbackInstalled.value.length) {
    try {
      fallbackInstalled.value = await api.storeInstalled();
    } catch {
      /* leave empty; the not-found message below explains */
    }
    if (token !== loadToken) return;
  }
  const found = installedList.value.find((p) => p.id === parsed.pkgId);
  pkg.value = found ?? null;
  toolId.value = parsed.tool;
  if (!found || !found.manifest || found.state !== "ok") {
    error.value = t.value.tool_missing_pkg;
    return;
  }
  loading.value = true;
  try {
    ensureSdkCss();
    const base = `http://ext-asset.localhost/${encodeURIComponent(found.id)}/${encodeURIComponent(found.version)}/`;
    const mod = (await import(/* @vite-ignore */ `${base}index.js`)) as { default?: { tools?: unknown[]; manifest?: { tools?: { id: string }[] } } };
    if (token !== loadToken) return;
    const tool = (mod.default as { tools?: { id: string; component?: () => Promise<unknown> }[] })?.tools?.find((x) => x.id === parsed.tool);
    if (!tool) {
      error.value = `工具「${parsed.tool}」不在此包中`;
      return;
    }
    const permissions = found.manifest.permissions ?? [];
    const ctx = makeCtx(permissions);
    // Transform tools ship as specs and render through the SDK's shared shell;
    // custom tools ship a Vue component. The SDK's `toolComponent` handles both.
    const sdk = (await import(/* @vite-ignore */ "http://ext-asset.localhost/_shared/sdk/index.js")) as {
      toolComponent: (spec: unknown) => unknown;
    };
    if (token !== loadToken) return;
    const vue = await import(/* @vite-ignore */ "http://ext-asset.localhost/_shared/vue/index.js");
    const component = sdk.toolComponent(tool);
    const app = vue.createApp({ render: () => vue.h(component as never, { ctx }) });
    if (!host.value) return;
    host.value.innerHTML = "";
    const inner = document.createElement("div");
    inner.className = "skext-root";
    host.value.appendChild(inner);
    const handle = app.mount(inner);
    mounted = { unmount: () => handle.unmount() };
  } catch (e) {
    if (token === loadToken) error.value = e instanceof Error ? e.message : String(e);
  } finally {
    if (token === loadToken) loading.value = false;
  }
}

onMounted(mount);
watch(() => props.target, mount);
onBeforeUnmount(() => {
  // A tool whose component tree is broken may throw from unmount(); the host
  // must still tear down its own DOM so the next tool starts clean.
  try {
    mounted?.unmount();
  } catch (e) {
    console.warn("tool unmount failed", e);
  }
  mounted = null;
  loadToken += 1;
  document.querySelectorAll(".skext-toast").forEach((n) => n.remove());
});
</script>

<template>
  <div class="skext-shell">
    <header class="skext-head">
      <button v-if="!standalone" class="icon-button" :title="t.tool_back" @click="emit('back')"><ChevronLeft /></button>
      <strong>{{ pkg?.manifest?.name?.[uiLanguage] ?? pkg?.manifest?.name?.zh ?? pkg?.id ?? target }}</strong>
      <small v-if="pkg">v{{ pkg.version }}</small>
      <span class="push" />
    </header>
    <div v-if="loading" class="skext-status">{{ t.tool_loading }}</div>
    <div v-else-if="error" class="skext-status is-error">
      <AlertTriangle />
      <span>{{ error }}</span>
      <button class="text-button" @click="emit('back')">{{ t.tool_back }}</button>
    </div>
    <div ref="host" class="skext-host" />
  </div>
</template>

<style scoped>
.skext-shell {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.skext-head {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-bottom: 1px solid var(--line);
}
.skext-head strong {
  font-size: 13px;
}
.skext-head small {
  color: var(--muted);
  font-size: 11px;
}
.skext-head .push {
  flex: 1;
}
.skext-host {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.skext-host :deep(.skext-root) {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.skext-status {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  color: var(--muted);
  font-size: 13px;
}
.skext-status.is-error {
  color: #c45524;
}
.skext-status svg {
  width: 18px;
  height: 18px;
}
</style>

<style>
/* Global: the SDK's own stylesheet is injected by the package, but the toast
   element lives at body level so it survives tool unmounts. */
.skext-toast {
  position: fixed;
  left: 50%;
  bottom: 28px;
  transform: translate(-50%, 16px);
  padding: 8px 14px;
  border-radius: 10px;
  background: var(--ink);
  color: var(--paper);
  font-size: 12px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.18s ease, transform 0.18s ease;
  z-index: 400;
}
.skext-toast.show {
  opacity: 1;
  transform: translate(-50%, 0);
}
</style>
