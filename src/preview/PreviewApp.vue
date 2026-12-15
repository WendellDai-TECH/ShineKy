// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {listen} from '@tauri-apps/api/event'
import {getCurrentWindow} from '@tauri-apps/api/window'
import TextRenderer from './renderers/TextRenderer.vue'
import MarkdownRenderer from './renderers/MarkdownRenderer.vue'
import FontRenderer from './renderers/FontRenderer.vue'
import OfficeRenderer from './renderers/OfficeRenderer.vue'
import CsvRenderer from './renderers/CsvRenderer.vue'
import ArchiveRenderer from './renderers/ArchiveRenderer.vue'
import {assetUrl, formatDate, formatSize} from './types'
import type {DirListing, NaturalSize, OpenedPreview} from './types'
import {previewFormat, previewT, setPreviewLanguagePreference} from './i18n'

const t = previewT

const current = ref<OpenedPreview | null>(null)
const listing = ref<DirListing | null>(null)
const error = ref<string | null>(null)
const loading = ref(false)
const zoom = ref(1)
const dark = ref(false)
const frosted = ref(false)
const pinned = ref(false)
const pinBusy = ref(false)
const currentLabel = getCurrentWindow().label
let unlisteners: Array<() => void> = []

const metaLine = computed(() => {
  const item = current.value
  if (!item) return ''
  const parts: string[] = []
  if (item.isDir) parts.push(t.value.folder)
  else if (item.size !== null) parts.push(formatSize(item.size))
  const date = formatDate(item.modified)
  if (date) parts.push(date)
  return parts.join(' · ')
})

const kind = computed(() => current.value?.kind ?? null)
const isImage = computed(() => kind.value === 'image')
const isText = computed(() => kind.value === 'text' || kind.value === 'code')
const isCsv = computed(() => kind.value === 'csv')
const isMarkdown = computed(() => kind.value === 'markdown')
const isPdf = computed(() => kind.value === 'pdf')
const isAudio = computed(() => kind.value === 'audio')
const isVideo = computed(() => kind.value === 'video')
const isFont = computed(() => kind.value === 'font')
const isOffice = computed(() => kind.value === 'office')
const isFolder = computed(() => kind.value === 'folder')
const isArchive = computed(() => kind.value === 'archive')
const isFallback = computed(() =>
  ['binary', 'other'].includes(kind.value ?? ''),
)

const fallbackHint = computed(() => {
  switch (kind.value) {
    case 'binary':
      return t.value.binaryHint
    default:
      return t.value.unsupportedHint
  }
})

const fallbackGlyph = computed(() => {
  return kind.value === 'binary' ? '📦' : '📄'
})

let previousKind: string | null = null
let previousNatural: NaturalSize | null = null

async function openPath(path: string, source = 'explorer') {
  loading.value = true
  error.value = null
  zoom.value = 1
  listing.value = null
  try {
    const result = await invoke<OpenedPreview>('preview_open', {path, source})
    current.value = result
    if (result.kind === 'folder') {
      listing.value = await invoke<DirListing>('preview_list_dir', {path: result.path})
    }
    // Let the Rust side size the window to the content: images, PDF and
    // Office pages hug their natural size, text and folders keep the
    // user's default. Same-category walks only resize when the content
    // size actually changes, so ↑/↓ never makes the window jump.
    const resize = await invoke<boolean>('preview_should_resize', {
      previousKind,
      nextKind: result.kind,
      previousNatural: previousNatural ?? null,
      nextNatural: result.natural ?? null,
    }).catch(() => true)
    if (resize) {
      await invoke('preview_resize', {kind: result.kind, natural: result.natural ?? null}).catch(
        () => {},
      )
    }
    previousKind = result.kind
    previousNatural = result.natural ?? null
  } catch (caught) {
    error.value = String(caught)
    current.value = null
  } finally {
    loading.value = false
  }
}

function stepSibling(direction: 1 | -1) {
  const item = current.value
  if (!item || item.isDir || item.siblings.length < 2) return
  const index = item.siblings.indexOf(item.path)
  if (index < 0) return
  const next = (index + direction + item.siblings.length) % item.siblings.length
  void openPath(item.siblings[next], item.source)
}

function onWheel(event: WheelEvent) {
  if (!isImage.value) return
  event.preventDefault()
  const factor = event.deltaY < 0 ? 1.1 : 0.9
  zoom.value = Math.min(12, Math.max(0.05, zoom.value * factor))
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' || event.key === ' ' || event.code === 'Space') {
    event.preventDefault()
    void closeWindow()
    return
  }
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    stepSibling(1)
    return
  }
  if (event.key === 'ArrowUp') {
    event.preventDefault()
    stepSibling(-1)
    return
  }
  if ((event.key === '+' || event.key === '=') && isImage.value) {
    event.preventDefault()
    zoom.value = Math.min(12, zoom.value * 1.2)
    return
  }
  if (event.key === '-' && isImage.value) {
    event.preventDefault()
    zoom.value = Math.max(0.05, zoom.value / 1.2)
    return
  }
  if (event.key === '0' && isImage.value) {
    event.preventDefault()
    zoom.value = 1
    return
  }
  if (event.key === 'Enter') {
    event.preventDefault()
    void openWithDefault()
  }
}

async function closeWindow() {
  try {
    await invoke('preview_close')
  } catch {
    try {
      await getCurrentWindow().hide()
    } catch {
      // the window may already be gone
    }
  }
}

async function togglePin() {
  if (pinBusy.value) return
  pinBusy.value = true
  const next = !pinned.value
  try {
    pinned.value = await invoke<boolean>('preview_set_pinned', {pinned: next})
  } catch {
    pinned.value = !next
  } finally {
    pinBusy.value = false
  }
}

async function openWithDefault() {
  const item = current.value
  if (!item) return
  try {
    await invoke('open_local_path', {path: item.path})
    await closeWindow()
  } catch (caught) {
    error.value = String(caught)
  }
}

async function copyPath() {
  const item = current.value
  if (!item) return
  try {
    await navigator.clipboard.writeText(item.path)
  } catch {
    // clipboard may be unavailable
  }
}

async function applyTheme() {
  try {
    const settings = await invoke<Record<string, string>>('settings_get')
    setPreviewLanguagePreference(settings.ui_language)
    const theme = settings.theme ?? 'system'
    const isDark =
      theme === 'dark' ||
      (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches)
    dark.value = isDark
    frosted.value = settings.frost === 'true'
    document.body.dataset.theme = isDark ? 'dark' : 'light'
    document.body.dataset.skin = settings.skin || '极光蓝'
    document.body.classList.toggle('frosted', frosted.value)
    const opacity = Math.min(100, Math.max(35, Number(settings.opacity ?? '100') || 100))
    document.documentElement.style.setProperty('--win-alpha', `${opacity}%`)
    const corner = Math.min(100, Math.max(0, Number(settings.corner ?? '65') || 65))
    document.documentElement.style.setProperty('--corner', `${corner * 0.28}px`)
  } catch {
    // defaults are fine when settings are unavailable
  }
}

onMounted(async () => {
  await applyTheme()
  unlisteners.push(
    await listen<{path: string; source: string}>(
      'preview-target',
      async (event) => {
        await applyTheme()
        void openPath(event.payload.path, event.payload.source)
      },
      {target: currentLabel},
    ),
  )
  unlisteners.push(
    await listen(
      'preview-hidden',
      () => {
        document.querySelectorAll<HTMLMediaElement>('audio, video').forEach((media) => media.pause())
        current.value = null
        listing.value = null
        error.value = null
        loading.value = false
        zoom.value = 1
        pinned.value = false
        previousKind = null
        previousNatural = null
      },
      {target: currentLabel},
    ),
  )
  window.addEventListener('keydown', onKeydown)
  // A `--preview` launch stores the target before this webview is ready;
  // pick it up now that the listener is attached.
  try {
    const pending = await invoke<{path: string; source: string} | null>('preview_take_pending')
    if (pending) void openPath(pending.path, pending.source)
  } catch {
    // nothing pending
  }
})

onBeforeUnmount(() => {
  for (const unlisten of unlisteners) unlisten()
  unlisteners = []
  window.removeEventListener('keydown', onKeydown)
})

watch(isImage, (value) => {
  if (!value) zoom.value = 1
})
</script>

<template>
  <div class="preview-root" :class="{'is-dark': dark, 'is-frosted': frosted}">
    <header class="preview-titlebar" data-tauri-drag-region>
      <div class="preview-title">
        <strong data-tauri-drag-region>{{ current?.name || t.windowTitle }}</strong>
        <small v-if="metaLine" data-tauri-drag-region>{{ metaLine }}</small>
      </div>
      <div class="preview-actions">
        <button class="preview-btn" :title="t.copyPathTitle" @click="copyPath">⧉</button>
        <button
          class="preview-btn preview-pin"
          :class="{'is-active': pinned}"
          :title="pinned ? t.unpinTitle : t.pinTitle"
          :aria-label="pinned ? t.unpinTitle : t.pinTitle"
          :aria-pressed="pinned"
          @click="togglePin"
        >
          <svg
            viewBox="0 0 24 24"
            width="14"
            height="14"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M12 17v5" />
            <path
              d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"
            />
          </svg>
        </button>
        <button class="preview-btn" :title="t.openDefaultTitle" @click="openWithDefault">↗</button>
        <button class="preview-btn preview-close" :title="t.closeTitle" @click="closeWindow">✕</button>
      </div>
    </header>

    <div class="preview-body" @wheel="onWheel" :class="{'is-loading': loading}">
      <div v-if="loading" class="preview-state">{{ t.loading }}</div>
      <div v-else-if="error" class="preview-state is-error">
        <p>{{ error }}</p>
        <button class="preview-btn" @click="closeWindow">{{ t.close }}</button>
      </div>
      <div v-else-if="!current" class="preview-state">
        <p>{{ t.emptyHint }}</p>
      </div>

      <div v-else-if="isFolder" class="preview-folder">
        <div
          v-if="listing?.parent"
          class="folder-up"
          @click="openPath(listing.parent, current.source)"
        >
          {{ t.parentFolder }}
        </div>
        <div class="folder-grid">
          <button
            v-for="entry in listing?.entries ?? []"
            :key="entry.path"
            class="folder-entry"
            :title="entry.path"
            @click="openPath(entry.path, current.source)"
          >
            <img v-if="entry.icon" :src="entry.icon" alt="" class="folder-icon" />
            <span v-else class="folder-icon folder-icon-dir">📁</span>
            <span class="folder-name">{{ entry.name }}</span>
            <span class="folder-meta">{{ entry.isDir ? t.folder : formatSize(entry.size) }}</span>
          </button>
        </div>
        <div v-if="listing?.truncated" class="folder-more">
          {{ previewFormat(t.truncated, {count: listing.entries.length}) }}
        </div>
      </div>

      <div v-else-if="isImage" class="preview-image-wrap">
        <img
          :src="assetUrl(current.path)"
          :alt="current.name"
          class="preview-image"
          :style="{transform: `scale(${zoom})`}"
          draggable="false"
        />
      </div>

      <TextRenderer v-else-if="isText" :path="current.path" :name="current.name" :highlight="kind === 'code'" />
      <CsvRenderer v-else-if="isCsv" :path="current.path" />
      <MarkdownRenderer v-else-if="isMarkdown" :path="current.path" />
      <FontRenderer v-else-if="isFont" :path="current.path" :name="current.name" />
      <OfficeRenderer v-else-if="isOffice" :path="current.path" :name="current.name" />
      <ArchiveRenderer v-else-if="isArchive" :path="current.path" :name="current.name" />

      <div v-else-if="isPdf" class="preview-frame-wrap">
        <iframe class="preview-frame" :src="assetUrl(current.path)" title="PDF" />
      </div>

      <div v-else-if="isAudio" class="preview-media">
        <div class="media-glyph">♫</div>
        <audio :src="assetUrl(current.path)" controls autoplay />
      </div>

      <div v-else-if="isVideo" class="preview-media">
        <video :src="assetUrl(current.path)" controls autoplay />
      </div>

      <div v-else-if="isFallback" class="preview-fallback">
        <div class="fallback-glyph">{{ fallbackGlyph }}</div>
        <p>{{ fallbackHint }}</p>
        <button class="preview-btn" @click="openWithDefault">{{ t.openDefault }}</button>
      </div>
    </div>

    <footer v-if="current" class="preview-footer">
      <span class="footer-path" :title="current.path">{{ current.path }}</span>
      <span v-if="current.siblings.length > 1" class="footer-hint">
        {{
          previewFormat(t.switching, {
            current: current.siblings.indexOf(current.path) + 1,
            total: current.siblings.length,
          })
        }}
      </span>
      <span v-else-if="isImage" class="footer-hint">{{ t.zoomHint }}</span>
      <span v-else-if="isMarkdown" class="footer-hint">{{ t.markdownHint }}</span>
      <span v-else-if="isFont" class="footer-hint">{{ t.fontHint }}</span>
      <span v-else-if="isOffice" class="footer-hint">{{ t.officeHint }}</span>
      <span v-else-if="isCsv" class="footer-hint">{{ t.csvHint }}</span>
      <span v-else-if="isArchive" class="footer-hint">{{ t.archiveLabel }}</span>
    </footer>
  </div>
</template>
