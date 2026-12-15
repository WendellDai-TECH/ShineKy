// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import type {TextPage} from '../types'
import {languageFor} from '../types'

const props = defineProps<{
  path: string
  name: string
  highlight: boolean
}>()

const text = ref('')
const html = ref('')
const done = ref(false)
const loading = ref(false)
const root = ref<HTMLElement | null>(null)
let pendingOffset: number | null = null
let token = 0
let highlighter: typeof import('highlight.js/lib/common').default | null = null

// `lib/common` bundles the ~40 everyday grammars and is itself split into
// its own chunk, so nothing is downloaded until a code file is opened.
async function ensureHighlighter() {
  if (!highlighter) {
    highlighter = (await import('highlight.js/lib/common')).default
  }
  return highlighter
}

async function loadFirst() {
  const myToken = ++token
  loading.value = true
  done.value = false
  text.value = ''
  html.value = ''
  try {
    const page = await invoke<TextPage>('preview_read_text', {
      path: props.path,
      offset: 0,
      maxBytes: 256 * 1024,
    })
    if (myToken !== token) return
    text.value = page.chunk
    if (page.nextOffset === null) {
      done.value = true
      pendingOffset = null
    } else {
      pendingOffset = page.nextOffset
    }
    await render()
  } catch {
    done.value = true
  } finally {
    if (myToken === token) loading.value = false
  }
}

async function render() {
  const language = props.highlight ? languageFor(props.name) : null
  if (!language) {
    html.value = ''
    return
  }
  const instance = await ensureHighlighter()
  if (!instance || !instance.getLanguage(language)) {
    html.value = ''
    return
  }
  try {
    html.value = instance.highlight(text.value, {language, ignoreIllegals: true}).value
  } catch {
    html.value = ''
  }
}

async function loadMore() {
  if (done.value || loading.value || pendingOffset === null) return
  const myToken = ++token
  loading.value = true
  try {
    const page = await invoke<TextPage>('preview_read_text', {
      path: props.path,
      offset: pendingOffset,
      maxBytes: 256 * 1024,
    })
    if (myToken !== token) return
    text.value += page.chunk
    if (page.nextOffset === null) {
      done.value = true
      pendingOffset = null
    } else {
      pendingOffset = page.nextOffset
    }
    await render()
  } finally {
    if (myToken === token) loading.value = false
  }
}

function onScroll(event: Event) {
  const element = event.target as HTMLElement
  if (element.scrollHeight - element.scrollTop - element.clientHeight < 240) {
    void loadMore()
  }
}

defineExpose({reload: loadFirst})

watch(() => props.path, loadFirst)
watch(() => props.highlight, render)
onMounted(loadFirst)
onBeforeUnmount(() => {
  token += 1
})
</script>

<template>
  <div ref="root" class="text-renderer" @scroll="onScroll">
    <pre v-if="html" class="text-code" v-html="html"></pre>
    <pre v-else class="text-plain">{{ text }}<span v-if="loading" class="text-caret">…</span></pre>
  </div>
</template>

<style scoped>
.text-renderer {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 14px 18px;
  font-family: 'Cascadia Mono', Consolas, 'SF Mono', monospace;
  font-size: 12.5px;
  line-height: 1.55;
  tab-size: 4;
  background: var(--paper);
  color: var(--ink);
}
.text-code,
.text-plain {
  margin: 0;
  white-space: pre-wrap;
  word-break: break-word;
  font: inherit;
}
.text-code :deep(.hljs-keyword) { color: #7c3aed; }
.text-code :deep(.hljs-string) { color: #0a7d33; }
.text-code :deep(.hljs-number) { color: #b45309; }
.text-code :deep(.hljs-comment) { color: #8a94a6; font-style: italic; }
.text-code :deep(.hljs-title) { color: #1d4ed8; }
.text-code :deep(.hljs-built_in) { color: #0e7490; }
.text-code :deep(.hljs-attr) { color: #9d174d; }
.text-code :deep(.hljs-tag) { color: #1d4ed8; }
.text-code :deep(.hljs-name) { color: #9d174d; }
body[data-theme='dark'] .text-code :deep(.hljs-keyword) { color: #c4b5fd; }
body[data-theme='dark'] .text-code :deep(.hljs-string) { color: #86efac; }
body[data-theme='dark'] .text-code :deep(.hljs-number) { color: #fcd34d; }
body[data-theme='dark'] .text-code :deep(.hljs-comment) { color: #6b7280; }
body[data-theme='dark'] .text-code :deep(.hljs-title) { color: #93c5fd; }
body[data-theme='dark'] .text-code :deep(.hljs-built_in) { color: #67e8f9; }
body[data-theme='dark'] .text-code :deep(.hljs-attr) { color: #f9a8d4; }
body[data-theme='dark'] .text-code :deep(.hljs-tag) { color: #93c5fd; }
body[data-theme='dark'] .text-code :deep(.hljs-name) { color: #f9a8d4; }
.text-caret { opacity: 0.5; }
</style>