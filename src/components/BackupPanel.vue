<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, onMounted, ref } from "vue";
import SpringSwitch from "./SpringSwitch.vue";
import { Cloud, CloudUpload, Download, HardDrive, Lock, RefreshCw, Trash2, Upload } from "lucide-vue-next";
import { api } from "../bridge";
import { formatMessage, t, uiLanguage } from "../i18n";

const props = defineProps<{ dataDirPath: string }>();
const emit = defineEmits<{
  (e: "restored"): void;
  (e: "open-data-dir"): void;
}>();

// ---- Local backup ----
const encrypt = ref(false);
const password = ref("");
const includePackages = ref(true);
const busy = ref("");
const error = ref("");
const notice = ref("");

async function exportFile() {
  busy.value = "export";
  error.value = "";
  try {
    const result = await api.backupExportEncrypted(encrypt.value ? password.value : null, includePackages.value);
    if (result) {
      notice.value = result.encrypted
        ? formatMessage(t.value.backup_saved, { path: result.path }) + ` · ${formatMessage(t.value.store_bytes, { kb: Math.round(result.bytes / 1024) })}`
        : formatMessage(t.value.backup_saved, { path: result.path });
    }
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
    password.value = "";
  }
}

async function importFile() {
  busy.value = "import";
  error.value = "";
  try {
    // Rust probes the file; if it is encrypted the command fails with a clear
    // message and we re-run with the password the user enters here.
    const path = await pickRestorePath();
    if (!path) return;
    const summary = await api.backupRestoreFrom(path);
    if (summary) {
      emit("restored");
      const s = summary as { restored_items: number; skipped_items: number; restored_packages?: number; missing_packages?: string[] };
      notice.value =
        formatMessage(t.value.restore_done, { restored: s.restored_items, skipped: s.skipped_items }) +
        (s.restored_packages ? ` · ${s.restored_packages} 工具包` : "") +
        (s.missing_packages?.length ? ` · 待下载: ${s.missing_packages.join(", ")}` : "");
    }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    if (!msg.includes("__NEEDS_PASSWORD__")) error.value = msg;
  } finally {
    busy.value = "";
  }
}

// Password prompt for encrypted restores: a minimal inline flow.
const restorePassword = ref("");
const restorePath = ref<string | null>(null);
const needsRestorePassword = ref(false);
async function pickRestorePath(): Promise<string | null> {
  // The Rust command opens its own picker when path is undefined; we need the
  // path first to probe. Use the probe-capable path: pick, then probe.
  const path = await pickFileForRestore();
  if (!path) return null;
  const probe = await api.backupProbe(path);
  if (!probe.is_backup) throw new Error(probe.message ?? "不是有效的备份文件");
  if (probe.needs_password) {
    restorePath.value = path;
    restorePassword.value = "";
    needsRestorePassword.value = true;
    throw new Error("__NEEDS_PASSWORD__");
  }
  return path;
}
async function pickFileForRestore(): Promise<string | null> {
  // Reuse the skpack picker's underlying dialog via a tiny bridge helper.
  return api.pickBackupFile();
}
async function confirmRestoreWithPassword() {
  if (!restorePath.value) return;
  busy.value = "import";
  needsRestorePassword.value = false;
  try {
    const summary = await api.backupRestoreFrom(restorePath.value, restorePassword.value);
    if (summary) {
      emit("restored");
      const s = summary as { restored_items: number; skipped_items: number; restored_packages?: number; missing_packages?: string[] };
      notice.value = formatMessage(t.value.restore_done, { restored: s.restored_items, skipped: s.skipped_items });
    }
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
    restorePassword.value = "";
    restorePath.value = null;
  }
}

// ---- WebDAV ----
const davUrl = ref("");
const davUser = ref("");
const davPass = ref("");
const davFolder = ref("");
const davHasPassword = ref(false);
const davConfigured = ref(false);
const davTestResult = ref("");
const davRemote = ref<{ name: string; is_dir: boolean; size: number; modified: string }[]>([]);

async function loadDav() {
  try {
    const st = await api.webdavStatus();
    davConfigured.value = st.configured;
    if (st.settings) {
      davUrl.value = st.settings.url;
      davUser.value = st.settings.username;
      davFolder.value = st.settings.folder;
      davHasPassword.value = st.settings.has_password;
    }
  } catch {
    davConfigured.value = false;
  }
}

async function saveDav(test: boolean) {
  busy.value = "dav-save";
  error.value = "";
  davTestResult.value = "";
  try {
    const msg = await api.webdavSave({
      url: davUrl.value,
      username: davUser.value,
      password: davPass.value || null,
      folder: davFolder.value,
      test,
    });
    davTestResult.value = msg;
    davPass.value = "";
    await loadDav();
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function listRemote() {
  busy.value = "dav-list";
  error.value = "";
  try {
    davRemote.value = await api.webdavList();
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function uploadDav() {
  busy.value = "dav-upload";
  error.value = "";
  try {
    const r = await api.webdavUploadBackup(encrypt.value ? password.value : null);
    notice.value = formatMessage(t.value.webdav_upload_ok, { url: r.url });
    await listRemote();
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
    password.value = "";
  }
}

async function restoreDav(file: string) {
  const pw = window.prompt(t.value.backup_restore_password, "");
  busy.value = "dav-restore";
  error.value = "";
  try {
    const summary = await api.webdavDownloadRestore(file, pw || null);
    if (summary) {
      emit("restored");
      const s = summary as { restored_items: number; skipped_items: number };
      notice.value = formatMessage(t.value.restore_done, { restored: s.restored_items, skipped: s.skipped_items });
    }
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = "";
  }
}

async function deleteDav(file: string) {
  if (!window.confirm(`${t.value.webdav_delete}: ${file}`)) return;
  try {
    await api.webdavDelete(file);
    await listRemote();
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  }
}

function fmtSize(n: number) {
  return n > 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`;
}
function fmtTime(s: string) {
  const d = new Date(s);
  return Number.isNaN(d.getTime()) ? s : d.toLocaleString(uiLanguage.value === "zh" ? "zh-CN" : undefined, { dateStyle: "short", timeStyle: "short" });
}
const canEncrypt = computed(() => !encrypt.value || password.value.length > 0);

onMounted(loadDav);
</script>

<template>
  <div class="backup-panel">
    <div v-if="error" class="backup-banner is-error">{{ error }}</div>
    <div v-else-if="notice" class="backup-banner is-ok">{{ notice }}</div>

    <!-- Local -->
    <div class="setting-card">
      <div class="setting-row">
        <span class="stack-cell"><strong>{{ t.data_dir }}</strong><small>{{ dataDirPath || t.default_data_dir }}</small></span>
        <button class="shortcut-button" @click="emit('open-data-dir')">{{ t.open_dir }}</button>
      </div>
      <div class="setting-row">
        <span class="stack-cell">{{ t.backup_include_packages }}</span>
        <SpringSwitch :checked="includePackages" @toggle="(v) => (includePackages = v)" />
      </div>
      <div class="setting-row">
        <span class="stack-cell">{{ t.backup_encrypt }}<small>{{ t.backup_password_hint }}</small></span>
        <SpringSwitch :checked="encrypt" @toggle="(v) => (encrypt = v)" />
      </div>
      <div v-if="encrypt" class="setting-row">
        <span>{{ t.backup_password }}</span>
        <input v-model="password" type="password" class="backup-input" :placeholder="t.backup_password_placeholder" autocomplete="off" />
      </div>
      <div class="setting-row backup-actions">
        <button class="primary-button" :disabled="!canEncrypt || busy === 'export'" @click="exportFile">
          <Download />{{ t.export_btn }}
        </button>
        <button class="shortcut-button" :disabled="busy === 'import'" @click="importFile">
          <Upload />{{ t.import_btn }}
        </button>
      </div>
    </div>
    <p class="note">{{ t.backup_tip }}</p>

    <!-- WebDAV -->
    <div class="setting-card">
      <div class="setting-row">
        <span class="stack-cell"><strong>{{ t.webdav_title }}</strong><small>{{ t.webdav_tip }}</small></span>
        <Cloud />
      </div>
      <div class="setting-row"><span>{{ t.webdav_url }}</span><input v-model="davUrl" class="backup-input wide" :placeholder="t.webdav_url_placeholder" spellcheck="false" /></div>
      <div class="setting-row"><span>{{ t.webdav_user }}</span><input v-model="davUser" class="backup-input" autocomplete="off" spellcheck="false" /></div>
      <div class="setting-row">
        <span>{{ t.webdav_pass }}</span>
        <input v-model="davPass" type="password" class="backup-input" :placeholder="davHasPassword ? '••••••••' : ''" autocomplete="new-password" />
      </div>
      <div class="setting-row"><span>{{ t.webdav_folder }}</span><input v-model="davFolder" class="backup-input" placeholder="ShineKy" spellcheck="false" /></div>
      <div class="setting-row backup-actions">
        <button class="shortcut-button" :disabled="busy === 'dav-save'" @click="saveDav(true)"><RefreshCw />{{ t.webdav_test }}</button>
        <button class="primary-button" :disabled="busy === 'dav-save'" @click="saveDav(false)">{{ t.webdav_save }}</button>
        <button class="shortcut-button" :disabled="!davConfigured || busy === 'dav-upload'" @click="uploadDav"><CloudUpload />{{ t.webdav_upload }}</button>
        <button class="shortcut-button" :disabled="!davConfigured || busy === 'dav-list'" @click="listRemote"><RefreshCw />{{ t.webdav_remote }}</button>
      </div>
      <div v-if="davTestResult" class="backup-banner is-ok">{{ davTestResult }}</div>
      <div v-if="davRemote.length" class="dav-list">
        <div v-for="f in davRemote.filter((x) => x.name.endsWith('.skbackup'))" :key="f.name" class="dav-row">
          <HardDrive /><span class="dav-name">{{ f.name }}</span><small>{{ fmtSize(f.size) }} · {{ fmtTime(f.modified) }}</small>
          <button class="text-button" @click="restoreDav(f.name)">{{ t.webdav_restore }}</button>
          <button class="icon-button danger" @click="deleteDav(f.name)"><Trash2 /></button>
        </div>
      </div>
    </div>

    <!-- Password prompt for encrypted restore -->
    <Teleport to="body">
      <div v-if="needsRestorePassword" class="sheet backup-pass" @pointerdown.self="needsRestorePassword = false">
        <div class="sheet-head"><Lock /><strong>{{ t.backup_restore_encrypted }}</strong></div>
        <div class="sheet-body">
          <input v-model="restorePassword" type="password" class="backup-input wide" :placeholder="t.backup_restore_password" autofocus @keydown.enter="confirmRestoreWithPassword" />
        </div>
        <div class="actions">
          <button class="text-button" @click="needsRestorePassword = false">{{ t.cancel }}</button>
          <button class="primary-button" :disabled="!restorePassword" @click="confirmRestoreWithPassword">{{ t.import_btn }}</button>
        </div>
      </div>
    </Teleport>
  </div>
</template>



<style scoped>
.backup-panel {
  display: grid;
  gap: 10px;
}
.backup-panel .setting-card {
  display: grid;
  gap: 0;
}
.backup-input {
  height: 28px;
  padding: 0 8px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.45);
  background: var(--card-bg);
  color: var(--ink);
  font: inherit;
  font-size: 12px;
  outline: none;
  width: 180px;
}
.backup-input:focus {
  border-color: var(--accent);
}
.backup-input.wide {
  flex: 1;
  max-width: 320px;
}
.backup-actions {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
  flex-wrap: wrap;
}
.backup-actions button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.backup-actions svg {
  width: 14px;
  height: 14px;
}
.backup-banner {
  padding: 8px 10px;
  border-radius: calc(var(--corner) * 0.45);
  font-size: 12px;
}
.backup-banner.is-error {
  background: color-mix(in srgb, #e5484d 10%, var(--paper));
  color: #c45524;
}
.backup-banner.is-ok {
  background: color-mix(in srgb, #008977 10%, var(--paper));
  color: #047857;
}
.dav-list {
  display: grid;
  gap: 4px;
  padding: 8px 0;
}
.dav-row {
  display: grid;
  grid-template-columns: auto 1fr auto auto auto;
  gap: 8px;
  align-items: center;
  padding: 6px 8px;
  border: 1px solid var(--line);
  border-radius: calc(var(--corner) * 0.45);
  font-size: 12px;
}
.dav-row svg {
  width: 14px;
  height: 14px;
  color: var(--muted);
}
.dav-name {
  font-family: "Cascadia Code", Consolas, monospace;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.dav-row small {
  color: var(--muted);
  white-space: nowrap;
}
.icon-button.danger {
  color: #c45524;
}
.backup-pass .sheet-body {
  padding: 14px 18px;
}
</style>
