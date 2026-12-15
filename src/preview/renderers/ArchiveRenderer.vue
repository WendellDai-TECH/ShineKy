// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import type {ArchiveEntry, ArchiveListing} from '../types'
import {formatSize} from '../types'
import {previewFormat, previewT} from '../i18n'

const props = defineProps<{path: string; name: string}>()
const t = previewT

const listing = ref<ArchiveListing | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
let token = 0

const crumbs = computed(() => {
  const inner = listing.value?.innerPath ?? ''
  const parts = inner.split('/').filter(Boolean)
  return parts.map((name, index) => ({
    name,
    path: parts.slice(0, index + 1).join('/'),
  }))
})

const summary = computed(() => {
  const current = listing.value
  if (!current) return ''
  return previewFormat(t.value.archiveSummary, {
    count: current.totalEntries,
    size: formatSize(current.totalSize),
  })
})

function typeLabel(entry: ArchiveEntry): string {
  if (entry.isDir) return t.value.folder
  if (entry.extension) return `${entry.extension.toUpperCase()} ${t.value.fileWord}`
  return t.value.fileWord
}

function iconFor(entry: ArchiveEntry): string {
  if (entry.isDir) return '📁'
  const ext = (entry.extension ?? '').toLowerCase()
  if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'ico', 'avif'].includes(ext)) return '🖼️'
  if (['mp3', 'wav', 'flac', 'ogg', 'm4a', 'aac'].includes(ext)) return '🎵'
  if (['mp4', 'webm', 'mov', 'mkv'].includes(ext)) return '🎬'
  if (ext === 'pdf') return '📕'
  if (['zip', '7z', 'rar', 'tar', 'gz', 'tgz', 'bz2', 'xz', 'zst'].includes(ext)) return '🗜️'
  if (['js', 'ts', 'vue', 'rs', 'py', 'go', 'java', 'c', 'cpp', 'h', 'json', 'xml', 'html', 'css', 'md', 'txt', 'csv'].includes(ext)) return '📜'
  return '📄'
}

async function load(inner = '') {
  const myToken = ++token
  loading.value = true
  error.value = null
  try {
    const result = await invoke<ArchiveListing>('preview_list_archive', {
      path: props.path,
      inner: inner || null,
    })
    if (myToken !== token) return
    listing.value = result
  } catch (caught) {
    if (myToken !== token) return
    listing.value = null
    error.value = previewFormat(t.value.archiveError, {error: String(caught)})
  } finally {
    if (myToken === token) loading.value = false
  }
}

function enter(entry: ArchiveEntry) {
  if (entry.isDir) void load(entry.path)
}

function goUp() {
  if (!listing.value || listing.value.innerPath === '') return
  void load(listing.value.parent ?? '')
}

watch(
  () => props.path,
  () => {
    listing.value = null
    void load('')
  },
)

onMounted(() => {
  void load('')
})
onBeforeUnmount(() => {
  token += 1
})
</script>

<template>
  <div class="archive-renderer">
    <div v-if="loading && !listing" class="archive-state">{{ t.loading }}</div>
    <div v-else-if="error" class="archive-state is-error">{{ error }}</div>
    <template v-else-if="listing">
      <div class="archive-bar">
        <button
          v-if="listing.innerPath"
          class="archive-nav-btn"
          :title="t.parentFolder"
          @click="goUp"
        >
          ↰
        </button>
        <div class="archive-crumbs">
          <button class="archive-crumb" :title="name" @click="load('')">{{ name }}</button>
          <template v-for="crumb in crumbs" :key="crumb.path">
            <span class="archive-sep">›</span>
            <button class="archive-crumb" :title="crumb.name" @click="load(crumb.path)">
              {{ crumb.name }}
            </button>
          </template>
        </div>
        <span class="archive-summary">{{ summary }}</span>
      </div>

      <div class="archive-table-wrap">
        <div class="archive-grid archive-head">
          <span class="arc-icon"></span>
          <span>{{ t.colName }}</span>
          <span>{{ t.colModified }}</span>
          <span>{{ t.colType }}</span>
          <span class="arc-size">{{ t.colSize }}</span>
        </div>
        <div v-if="!listing.entries.length" class="archive-state">{{ t.archiveEmpty }}</div>
        <template v-else>
          <div
            v-for="entry in listing.entries"
            :key="entry.path"
            class="archive-grid archive-row"
            :class="{'is-dir': entry.isDir}"
            :title="entry.path"
            :tabindex="entry.isDir ? 0 : undefined"
            @click="enter(entry)"
            @keydown.enter="enter(entry)"
          >
            <span class="arc-icon">{{ iconFor(entry) }}</span>
            <span class="arc-name">{{ entry.name }}</span>
            <span class="arc-date">{{ entry.modified || '' }}</span>
            <span class="arc-type">{{ typeLabel(entry) }}</span>
            <span class="arc-size">{{ entry.isDir ? '' : formatSize(entry.size) }}</span>
          </div>
        </template>
        <div v-if="listing.truncated" class="archive-more">
          {{ previewFormat(t.truncated, {count: listing.entries.length}) }}
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.archive-renderer {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--paper);
  color: var(--ink);
}
.archive-state {
  flex: 1;
  display: grid;
  place-items: center;
  color: var(--muted);
  font-size: 13px;
  padding: 24px;
  text-align: center;
}
.archive-state.is-error {
  color: #b42318;
}
.archive-bar {
  flex: none;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border-bottom: 1px solid var(--line);
  min-height: 32px;
  box-sizing: border-box;
}
.archive-nav-btn {
  border: 1px solid var(--line);
  background: var(--soft);
  color: var(--ink);
  border-radius: 6px;
  height: 24px;
  padding: 0 7px;
  cursor: pointer;
  font-size: 13px;
  line-height: 1;
}
.archive-nav-btn:hover {
  background: var(--paper);
}
.archive-crumbs {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 2px;
  overflow: hidden;
  white-space: nowrap;
}
.archive-crumb {
  border: 0;
  background: transparent;
  color: var(--ink);
  font: inherit;
  font-size: 12px;
  padding: 3px 5px;
  border-radius: 5px;
  cursor: pointer;
  max-width: 160px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.archive-crumb:hover {
  background: var(--soft);
}
.archive-crumb:first-child {
  color: var(--muted);
}
.archive-sep {
  color: var(--muted);
  font-size: 11px;
}
.archive-summary {
  flex: none;
  color: var(--muted);
  font-size: 11px;
}
.archive-table-wrap {
  flex: 1;
  min-height: 0;
  overflow: auto;
}
.archive-grid {
  display: grid;
  grid-template-columns: 30px minmax(170px, 1fr) 150px 140px 92px;
  align-items: center;
  gap: 8px;
  min-width: 620px;
  padding: 0 10px;
}
.archive-head {
  position: sticky;
  top: 0;
  z-index: 1;
  height: 30px;
  box-sizing: border-box;
  background: var(--soft);
  border-bottom: 1px solid var(--line);
  color: var(--muted);
  font-size: 11.5px;
  font-weight: 500;
}
.archive-row {
  height: 30px;
  box-sizing: border-box;
  border-bottom: 1px solid color-mix(in srgb, var(--line) 65%, transparent);
  font-size: 12.5px;
  outline: none;
}
.archive-row:hover,
.archive-row:focus-visible {
  background: var(--soft);
}
.archive-row.is-dir {
  cursor: pointer;
}
.arc-icon {
  display: grid;
  place-items: center;
  font-size: 16px;
  line-height: 1;
}
.arc-name,
.arc-date,
.arc-type {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.arc-date,
.arc-type {
  color: var(--muted);
  font-size: 12px;
}
.arc-size {
  text-align: right;
  font-variant-numeric: tabular-nums;
  color: var(--muted);
  font-size: 12px;
}
.archive-more {
  padding: 10px;
  text-align: center;
  color: var(--muted);
  font-size: 12px;
}
</style>
