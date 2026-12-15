<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, onMounted, ref, watch } from "vue";
import {
  ArrowLeft, Download, RefreshCw, ShoppingBag, Upload, Trash2, FolderOpen,
  Check, ShieldCheck, ShieldAlert, Sparkles, Package as PackageIcon, AlertTriangle, X as XIcon,
} from "lucide-vue-next";
import { api } from "../bridge";
import { formatMessage, t, uiLanguage } from "../i18n";
import type { Catalog, CatalogEntry, InstalledPackage, InstallResult, DownloadProgress } from "../types";

const props = defineProps<{
  installed: InstalledPackage[];
  categories: string[];
  /** Set by App.vue when a dropped .skpack needs fingerprint confirmation. */
  pendingTrustPath?: string | null;
  pendingTrustFp?: string;
}>();
void props.pendingTrustFp;
const emit = defineEmits<{
  (e: "back"): void;
  (e: "changed"): void;
  (e: "launch-tool", target: string): void;
}>();

type Tab = "featured" | "installed" | "updates";
const tab = ref<Tab>("featured");
const catalog = ref<Catalog | null>(null);
const search = ref("");
const selected = ref<CatalogEntry | InstalledPackage | null>(null);
const selectedTools = ref<Set<string>>(new Set());
const placeTarget = ref<"pocket" | "grid">("pocket");
const placeCategory = ref("");
const placePocketName = ref("");
const placedCount = ref(0);
const busy = ref("");
const progress = ref<DownloadProgress | null>(null);
const error = ref("");
const notice = ref("");
const trust = ref<{ fingerprint: string; path: string; id: string; name: string } | null>(null);
const confirmUninstall = ref<InstalledPackage | null>(null);

const entries = computed(() => catalog.value?.packages ?? []);
const installedMap = computed(() => new Map(props.installed.map((p) => [p.id, p])));
const updates = computed(() => props.installed.filter((p) => p.has_update));

const featured = computed(() => {
  const q = search.value.trim().toLowerCase();
  const list = entries.value.filter((e) => {
    if (!q) return true;
    const name = localize(e.name);
    const desc = localize(e.description);
    return name.toLowerCase().includes(q) || desc.toLowerCase().includes(q) || e.id.includes(q) || (e.categories ?? []).some((c) => c.includes(q));
  });
  // Not-yet-installed first, then alphabetical.
  return list.sort((a, b) => Number(installedMap.value.has(a.id)) - Number(installedMap.value.has(b.id)) || localize(a.name).localeCompare(localize(b.name), "zh-CN"));
});

const installedFiltered = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return props.installed;
  return props.installed.filter((p) => (pkgName(p) ?? p.id).toLowerCase().includes(q) || p.id.includes(q));
});

function localize(v: Record<string, string> | undefined): string {
  if (!v) return "";
  return v[uiLanguage.value] ?? v.zh ?? Object.values(v)[0] ?? "";
}
function pkgName(p: InstalledPackage): string | null {
  return p.manifest?.name ? localize(p.manifest.name) : null;
}
function pkgDescription(p: InstalledPackage): string {
  return p.manifest?.description ? localize(p.manifest.description) : "";
}
function fmtBytes(n: number): string {
  return n > 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : formatMessage(t.value.store_bytes, { kb: Math.max(1, Math.round(n / 1024)) });
}
function fmtTime(iso: string | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString(uiLanguage.value === "zh" ? "zh-CN" : undefined, { dateStyle: "short", timeStyle: "short" });
}
function badge(p: InstalledPackage): string {
  return p.fingerprint ? p.fingerprint.slice(0, 8).toUpperCase() : "";
}

async function refreshCatalog(force = false) {
  busy.value = "catalog";
  error.value = "";
  try {
    catalog.value = await api.storeFetchCatalog(force);
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

function openEntry(e: CatalogEntry) {
  selected.value = e;
  selectedTools.value = new Set();
  initPlace(e.name);
}
function openInstalled(p: InstalledPackage) {
  selected.value = p;
  initPlace(p.manifest?.name);
  // Default: every not-yet-placed tool of the package is selected.
  selectedTools.value = new Set(
    (p.manifest?.tools ?? []).map((tool) => tool.id).filter((id) => !p.placed_tools.includes(id)),
  );
  placedCount.value = p.placed_tools.length;
}
function initPlace(name?: Record<string, string>) {
  placeTarget.value = "pocket";
  placeCategory.value = props.categories[0] ?? "";
  placePocketName.value = name ? localize(name) : "";
  selectedTools.value = new Set();
}

function toggleTool(id: string) {
  const s = new Set(selectedTools.value);
  if (s.has(id)) s.delete(id);
  else s.add(id);
  selectedTools.value = s;
}

async function installFromPath(path: string, source: string, trusted?: string) {
  busy.value = "install";
  error.value = "";
  try {
    const result: InstallResult = await api.storeInstall(path, source, trusted ?? null);
    if (result.needs_trust) {
      trust.value = { fingerprint: result.fingerprint ?? "", path, id: result.package.id, name: localize(result.package.manifest?.name) };
      return;
    }
    trust.value = null;
    notice.value = `已安装 ${localize(result.package.manifest?.name) ?? result.package.id} v${result.package.version}`;
    emit("changed");
    selected.value = null;
    tab.value = "installed";
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function download(e: CatalogEntry) {
  if (!e.url) return;
  busy.value = `dl:${e.id}`;
  progress.value = null;
  error.value = "";
  try {
    const un = await listenProgress(e.id);
    try {
      const path = await api.storeDownload({ id: e.id, version: e.version, url: e.url, sha256: e.sha256 ?? null, size: e.size ?? null });
      await installFromPath(path, "store");
    } finally {
      un();
    }
  } catch (err) {
    error.value = formatMessage(t.value.store_download_failed, { error: err instanceof Error ? err.message : String(err) });
  } finally {
    busy.value = "";
    progress.value = null;
  }
}

async function listenProgress(pkgId: string): Promise<() => void> {
  if (!("__TAURI_INTERNALS__" in window)) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<DownloadProgress>("store-progress", (ev) => {
    if (ev.payload.package === pkgId) progress.value = ev.payload;
  });
}

async function confirmTrust() {
  if (!trust.value) return;
  await installFromPath(trust.value.path, "import", trust.value.fingerprint);
}

async function place() {
  if (!selected.value) return;
  const pkgId = selected.value.id;
  const ids = Array.from(selectedTools.value);
  if (!ids.length) return;
  busy.value = "place";
  error.value = "";
  try {
    await api.storePlaceTools({
      packageId: pkgId,
      toolIds: ids,
      category: placeCategory.value || null,
      pocketName: placeTarget.value === "pocket" ? placePocketName.value : null,
    });
    notice.value =
      placeTarget.value === "pocket"
        ? formatMessage(t.value.store_placed_pocket, { count: ids.length, name: placePocketName.value || pkgId })
        : formatMessage(t.value.store_tools_count, { count: ids.length });
    emit("changed");
    selectedTools.value = new Set();
    placedCount.value += ids.length;
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function uninstall(p: InstalledPackage) {
  busy.value = "uninstall";
  try {
    await api.storeUninstall(p.id);
    confirmUninstall.value = null;
    emit("changed");
    if (selected.value?.id === p.id) selected.value = null;
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function importSkpack() {
  const picked = await api.pickSkpack();
  if (picked) await installFromPath(picked, "import");
}

async function updateAll() {
  for (const p of updates.value) {
    const entry = entries.value.find((e) => e.id === p.id);
    if (entry) await download(entry);
  }
}

const toolsOfSelected = computed(() => {
  const s = selected.value;
  if (!s) return [];
  if ("manifest" in s && s.manifest) {
    return s.manifest.tools.map((tool) => ({ id: tool.id, name: localize(tool.name), description: localize(tool.description), placed: s.placed_tools.includes(tool.id) }));
  }
  if ("tools" in s && s.tools?.length) {
    return s.tools.map((tool) => ({ id: tool.id, name: localize(tool.name), description: localize(tool.description), placed: installedMap.value.get(s.id)?.placed_tools.includes(tool.id) ?? false }));
  }
  const installed = installedMap.value.get(s.id);
  return (installed?.manifest?.tools ?? []).map((tool) => ({ id: tool.id, name: localize(tool.name), description: localize(tool.description), placed: installed?.placed_tools.includes(tool.id) ?? false }));
});

function toolCount(p: InstalledPackage): number {
  return p.manifest?.tools.length ?? entries.value.find((e) => e.id === p.id)?.tools?.length ?? 0;
}

const isInstalledSelected = computed(() => !!selected.value && installedMap.value.has(selected.value.id));

watch(tab, () => (selected.value = null));
watch(
  () => props.pendingTrustPath,
  async (path) => {
    if (!path) return;
    trust.value = { fingerprint: props.pendingTrustFp ?? "", path, id: "", name: "" };
  },
  { immediate: true },
);

onMounted(async () => {
  await refreshCatalog(false);
});
</script>

<template>
  <div class="store-shell">
    <header class="store-head">
      <button class="icon-button" :title="t.back" @click="emit('back')"><ArrowLeft /></button>
      <ShoppingBag /><strong>{{ t.store_title }}</strong>
      <div class="store-search">
        <input v-model="search" :placeholder="t.store_search" spellcheck="false" />
      </div>
      <button class="icon-button" :title="t.store_refresh" :disabled="busy === 'catalog'" @click="refreshCatalog(true)"><RefreshCw :class="{ spin: busy === 'catalog' }" /></button>
      <button class="text-button" @click="importSkpack"><Upload />{{ t.store_import }}</button>
    </header>

    <nav class="store-tabs">
      <button :class="{ active: tab === 'featured' }" @click="tab = 'featured'"><Sparkles />{{ t.store_featured }}</button>
      <button :class="{ active: tab === 'installed' }" @click="tab = 'installed'"><PackageIcon />{{ t.store_installed_tab }}<em v-if="installed.length">{{ installed.length }}</em></button>
      <button :class="{ active: tab === 'updates' }" @click="tab = 'updates'"><Download />{{ t.store_updates_tab }}<em v-if="updates.length" class="accent">{{ updates.length }}</em></button>
    </nav>

    <div v-if="error" class="store-banner is-error"><AlertTriangle />{{ error }}</div>
    <div v-else-if="notice" class="store-banner is-ok"><Check />{{ notice }}<button class="text-button" @click="notice = ''"><XIcon /></button></div>
    <div v-if="progress" class="store-progress">
      <div class="bar"><span :style="{ width: progress.percent + '%' }" /></div>
      <small>{{ progress.stage }} · {{ Math.round(progress.percent) }}%</small>
    </div>

    <!-- List -->
    <section v-if="!selected" class="store-body">
      <template v-if="tab === 'featured'">
        <article v-for="e in featured" :key="e.id" class="store-card" @click="openEntry(e)">
          <div class="store-card-icon"><PackageIcon /></div>
          <div class="store-card-main">
            <strong>{{ localize(e.name) }}</strong>
            <span>{{ localize(e.description) }}</span>
            <small>{{ t.store_version.replace("{version}", e.version) }} · {{ e.license === "paid" ? t.store_paid : t.store_free }}<template v-if="e.size"> · {{ fmtBytes(e.size) }}</template></small>
          </div>
          <button class="primary-button" :disabled="busy === `dl:${e.id}`" @click.stop="download(e)">
            <Download />{{ installedMap.has(e.id) ? t.store_update : t.store_download }}
          </button>
        </article>
        <div v-if="!featured.length && !busy" class="store-empty">{{ t.store_empty_installed_body }}</div>
      </template>

      <template v-else-if="tab === 'installed'">
        <article v-for="p in installedFiltered" :key="p.id" class="store-card" @click="openInstalled(p)">
          <div class="store-card-icon" :class="{ broken: p.state === 'pending-download' }">
            <ShieldCheck v-if="p.state === 'ok'" /><ShieldAlert v-else />
          </div>
          <div class="store-card-main">
            <strong>{{ pkgName(p) ?? p.id }}</strong>
            <span>{{ pkgDescription(p) }}</span>
            <small>v{{ p.version }} · {{ p.source === "store" ? t.store_source_store : t.store_source_import }} · {{ fmtBytes(p.bytes) }} · {{ formatMessage(t.store_tools_count, { count: toolCount(p) }) }}</small>
          </div>
          <button class="text-button" @click.stop="emit('launch-tool', `skext://${p.id}#${p.placed_tools[0]}`)" :disabled="!p.placed_tools.length">{{ t.store_open }}</button>
          <button class="icon-button danger" :title="t.store_uninstall" @click.stop="confirmUninstall = p"><Trash2 /></button>
        </article>
        <div v-if="!installedFiltered.length" class="store-empty">
          <strong>{{ t.store_empty_installed }}</strong><span>{{ t.store_empty_installed_body }}</span>
        </div>
      </template>

      <template v-else>
        <article v-for="p in updates" :key="p.id" class="store-card">
          <div class="store-card-icon"><Download /></div>
          <div class="store-card-main">
            <strong>{{ pkgName(p) ?? p.id }}</strong>
            <span>{{ formatMessage(t.store_update_available, { version: p.latest_version ?? "" }) }}</span>
            <small>{{ p.release_notes?.zh }}</small>
          </div>
          <button class="primary-button" :disabled="busy === `dl:${p.id}`" @click="download(entries.find((e) => e.id === p.id)!)"><RefreshCw />{{ t.store_update }}</button>
        </article>
        <div v-if="!updates.length" class="store-empty">{{ t.store_no_updates }}</div>
        <button v-else class="text-button store-update-all" @click="updateAll">{{ t.store_update_all }}</button>
      </template>
    </section>

    <!-- Detail -->
    <section v-else class="store-detail">
      <aside class="store-detail-side">
        <button class="text-button" @click="selected = null"><ArrowLeft />{{ t.back }}</button>
        <div class="store-detail-icon"><PackageIcon /></div>
        <h2>{{ "manifest" in selected && selected.manifest ? localize(selected.manifest.name) : localize((selected as CatalogEntry).name) }}</h2>
        <small>v{{ selected.version }} · {{ "license" in selected && selected.license === "paid" ? t.store_paid : t.store_free }}</small>
        <p>{{ "manifest" in selected && selected.manifest ? localize(selected.manifest.description) : localize((selected as CatalogEntry).description) }}</p>
        <template v-if="isInstalledSelected">
          <button class="primary-button" :disabled="!selectedTools.size || busy === 'place'" @click="place"><Check />{{ t.store_place_tools }}</button>
          <div class="store-place">
            <label class="store-place-row">
              <input v-model="placeTarget" type="radio" value="pocket" /> {{ t.store_place_pocket }}
              <input v-model="placePocketName" class="place-name" :placeholder="t.store_pocket_name" maxlength="60" :disabled="placeTarget !== 'pocket'" @click="placeTarget = 'pocket'" />
            </label>
            <label class="store-place-row">
              <input v-model="placeTarget" type="radio" value="grid" /> {{ t.store_place_grid }}
            </label>
            <label class="store-place-row">
              <span>{{ t.store_place_category }}</span>
              <select v-model="placeCategory">
                <option v-for="c in categories" :key="c" :value="c">{{ c }}</option>
              </select>
            </label>
          </div>
          <button class="text-button" @click="api.storeOpenDir(selected.id, selected.version)"><FolderOpen />{{ t.store_open_dir }}</button>
        </template>
        <button v-else-if="'url' in selected && selected.url" class="primary-button" :disabled="busy === `dl:${selected.id}`" @click="download(selected as CatalogEntry)">
          <Download />{{ t.store_download }}
        </button>
      </aside>

      <div class="store-detail-main">
        <h3>{{ t.store_tools }} <small>{{ toolsOfSelected.length }}</small></h3>
        <label v-for="tool in toolsOfSelected" :key="tool.id" class="store-tool" :class="{ placed: tool.placed }">
          <input v-if="isInstalledSelected" type="checkbox" :checked="selectedTools.has(tool.id)" @change="toggleTool(tool.id)" />
          <div>
            <strong>{{ tool.name }}</strong>
            <span>{{ tool.description }}</span>
          </div>
          <em v-if="tool.placed">{{ t.store_placed }}</em>
        </label>
        <template v-if="'manifest' in selected && selected.manifest?.permissions?.length">
          <h3>{{ t.store_permissions }}</h3>
          <div class="store-perms"><span v-for="p in selected.manifest.permissions" :key="p">{{ p }}</span></div>
        </template>
        <template v-if="'manifest' in selected && selected.manifest?.releaseNotes?.zh">
          <h3>{{ t.store_release_notes }}</h3>
          <pre class="store-notes">{{ selected.manifest.releaseNotes.zh }}</pre>
        </template>
      </div>
    </section>

    <!-- Trust dialog -->
    <Teleport to="body">
      <div v-if="trust" class="sheet store-trust" @pointerdown.self="trust = null">
        <div class="sheet-head"><ShieldAlert /><strong>{{ t.store_trust_title }}</strong></div>
        <div class="sheet-body">
          <p>{{ trust.name }}</p>
          <p>{{ t.store_trust_body }}</p>
          <code class="store-fp">{{ trust.fingerprint }}</code>
          <small>{{ t.store_trust_fingerprint }}</small>
        </div>
        <div class="actions">
          <button class="text-button" @click="trust = null">{{ t.store_trust_cancel }}</button>
          <button class="primary-button" :disabled="busy === 'install'" @click="confirmTrust"><ShieldCheck />{{ t.store_trust_confirm }}</button>
        </div>
      </div>
      <div v-if="confirmUninstall" class="sheet store-trust" @pointerdown.self="confirmUninstall = null">
        <div class="sheet-head"><Trash2 /><strong>{{ t.store_uninstall }}</strong></div>
        <div class="sheet-body">
          <p>{{ formatMessage(t.store_uninstall_confirm, { name: pkgName(confirmUninstall) ?? confirmUninstall.id }) }}</p>
        </div>
        <div class="actions">
          <button class="text-button" @click="confirmUninstall = null">{{ t.cancel }}</button>
          <button class="primary-button danger" @click="uninstall(confirmUninstall)">{{ t.store_uninstall }}</button>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.store-shell {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.store-head {
  flex: none;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--line);
}
.store-head svg {
  width: 18px;
  height: 18px;
}
.store-head strong {
  font-size: 14px;
}
.store-search {
  flex: 1;
  max-width: 420px;
  display: flex;
  align-items: center;
  height: 30px;
  padding: 0 10px;
  border-radius: calc(var(--corner) * 0.5);
  border: 1px solid var(--line);
  background: var(--soft);
}
.store-search input {
  flex: 1;
  border: 0;
  background: transparent;
  outline: none;
  color: var(--ink);
  font: inherit;
  font-size: 12.5px;
}
.store-tabs {
  flex: none;
  display: flex;
  gap: 4px;
  padding: 8px 14px 0;
}
.store-tabs button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: 1px solid transparent;
  border-radius: calc(var(--corner) * 0.5);
  background: transparent;
  color: var(--muted);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}
.store-tabs button svg {
  width: 14px;
  height: 14px;
}
.store-tabs button.active {
  background: var(--tint);
  color: var(--accent);
  border-color: color-mix(in srgb, var(--accent) 30%, transparent);
}
.store-tabs em {
  font-style: normal;
  font-size: 10px;
  padding: 1px 6px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--ink) 10%, transparent);
}
.store-tabs em.accent {
  background: var(--accent);
  color: #fff;
}
.store-banner {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 14px 0;
  padding: 8px 10px;
  border-radius: calc(var(--corner) * 0.45);
  font-size: 12px;
}
.store-banner svg {
  width: 14px;
  height: 14px;
}
.store-banner.is-error {
  background: color-mix(in srgb, #e5484d 10%, var(--paper));
  color: #c45524;
}
.store-banner.is-ok {
  background: color-mix(in srgb, #008977 10%, var(--paper));
  color: #047857;
}
.store-progress {
  flex: none;
  margin: 8px 14px 0;
  display: grid;
  gap: 4px;
}
.store-progress .bar {
  height: 4px;
  border-radius: 2px;
  background: var(--line);
  overflow: hidden;
}
.store-progress .bar span {
  display: block;
  height: 100%;
  background: var(--accent);
  transition: width 0.15s ease;
}
.store-progress small {
  color: var(--muted);
  font-size: 11px;
}
.store-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 10px 14px 14px;
  display: grid;
  gap: 8px;
  align-content: start;
}
.store-card {
  display: grid;
  grid-template-columns: 44px 1fr auto auto;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.55);
  background: var(--card-bg);
  cursor: pointer;
  transition: background-color 0.12s ease, border-color 0.12s ease;
}
.store-card:hover {
  background: var(--card-hover-bg);
}
.store-card-icon {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  border-radius: 12px;
  background: var(--tint);
  color: var(--accent);
}
.store-card-icon.broken {
  color: #c45524;
}
.store-card-icon svg {
  width: 20px;
  height: 20px;
}
.store-card-main {
  min-width: 0;
  display: grid;
  gap: 2px;
}
.store-card-main strong {
  font-size: 13px;
}
.store-card-main span {
  font-size: 11.5px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.store-card-main small {
  font-size: 10.5px;
  color: var(--muted);
}
.store-card .icon-button.danger {
  color: #c45524;
}
.store-empty {
  display: grid;
  gap: 4px;
  padding: 30px;
  text-align: center;
  color: var(--muted);
  font-size: 12px;
}
.store-empty strong {
  color: var(--ink);
  font-size: 13px;
}
.store-update-all {
  justify-self: start;
}
.store-detail {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 280px 1fr;
}
.store-detail-side {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px 16px;
  border-right: 1px solid var(--line);
  overflow: auto;
}
.store-detail-side .text-button {
  align-self: flex-start;
}
.store-detail-icon {
  display: grid;
  place-items: center;
  width: 72px;
  height: 72px;
  border-radius: 18px;
  background: var(--tint);
  color: var(--accent);
  align-self: center;
}
.store-detail-icon svg {
  width: 32px;
  height: 32px;
}
.store-detail-side h2 {
  margin: 0;
  text-align: center;
  font-size: 16px;
}
.store-detail-side small {
  text-align: center;
  color: var(--muted);
  font-size: 11px;
}
.store-detail-side p {
  margin: 0;
  font-size: 12px;
  color: var(--muted);
  line-height: 1.5;
}
.store-place {
  display: grid;
  gap: 6px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.5);
  font-size: 12px;
}
.store-place label {
  display: flex;
  gap: 6px;
  align-items: center;
}
.store-place .store-place-row {
  min-height: 28px;
}
.store-place .store-place-row > span {
  color: var(--muted);
  white-space: nowrap;
}
.store-place .store-place-row input[type="text"],
.store-place .store-place-row input:not([type]) {
  flex: 1;
  min-width: 0;
  height: 26px;
  padding: 0 8px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--card-bg);
  color: var(--ink);
  font: inherit;
  font-size: 12px;
}
.store-place .place-name:disabled {
  opacity: 0.45;
}
.store-place .store-place-row select {
  flex: 1;
  min-width: 0;
}
.store-place select {
  height: 26px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--card-bg);
  color: var(--ink);
  font: inherit;
  font-size: 12px;
}
.store-detail-main {
  overflow: auto;
  padding: 12px 16px;
  display: grid;
  gap: 8px;
  align-content: start;
}
.store-detail-main h3 {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.06em;
}
.store-detail-main h3 small {
  margin-left: 4px;
  color: var(--accent);
}
.store-tool {
  display: grid;
  grid-template-columns: auto 1fr auto;
  gap: 10px;
  align-items: center;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.45);
  cursor: pointer;
}
.store-tool.placed {
  background: color-mix(in srgb, #008977 5%, transparent);
}
.store-tool div {
  display: grid;
  gap: 1px;
}
.store-tool strong {
  font-size: 12.5px;
}
.store-tool span {
  font-size: 11px;
  color: var(--muted);
}
.store-tool em {
  font-style: normal;
  font-size: 10px;
  color: #047857;
}
.store-perms {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}
.store-perms span {
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--tint);
  color: var(--accent);
  font-size: 11px;
}
.store-notes {
  margin: 0;
  padding: 10px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.45);
  font: 11.5px/1.5 inherit;
  white-space: pre-wrap;
}
.store-trust .sheet-body p {
  margin: 0 0 8px;
  font-size: 12.5px;
}
.store-fp {
  display: block;
  padding: 10px 12px;
  border-radius: calc(var(--corner) * 0.45);
  background: var(--soft);
  border: 1px dashed var(--line);
  font: 600 16px/1 "Cascadia Code", Consolas, monospace;
  letter-spacing: 0.08em;
  text-align: center;
}
.store-trust .sheet-body small {
  display: block;
  margin-top: 6px;
  text-align: center;
  color: var(--muted);
}
.spin {
  animation: spin 0.9s linear infinite;
}
@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
@media (max-width: 760px) {
  .store-detail {
    grid-template-columns: 1fr;
  }
  .store-detail-side {
    border-right: 0;
    border-bottom: 1px solid var(--line);
  }
}
</style>
