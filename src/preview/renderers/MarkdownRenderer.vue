// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import type {TextPage} from '../types'
import {previewT} from '../i18n'

const props = defineProps<{path: string}>()
const t = previewT

const html = ref('')
const loading = ref(false)
const failed = ref(false)
const renderer = ref<HTMLElement | null>(null)
let token = 0
let markdownIt: typeof import('markdown-it').default | null = null

async function load() {
  const myToken = ++token
  loading.value = true
  failed.value = false
  try {
    if (!markdownIt) {
      markdownIt = (await import('markdown-it')).default
    }
    const page = await invoke<TextPage>('preview_read_text', {
      path: props.path,
      offset: 0,
      maxBytes: 1024 * 1024,
    })
    if (myToken !== token) return
    // `html: false` disables raw HTML in the source; links get a safe
    // target and never navigate the preview window itself.
    const instance = new markdownIt({html: false, linkify: true, typographer: false})
    html.value = instance.render(page.chunk)
  } catch {
    if (myToken === token) failed.value = true
  } finally {
    if (myToken === token) loading.value = false
  }
}

function onClick(event: MouseEvent) {
  const anchor = (event.target as HTMLElement).closest('a')
  if (!anchor) return
  event.preventDefault()
  const href = anchor.getAttribute('href') || ''
  if (/^https?:\/\//i.test(href)) {
    void invoke('open_web_url', {url: href})
  }
}

watch(() => props.path, load)
onMounted(load)
onBeforeUnmount(() => {
  token += 1
})
</script>

<template>
  <div class="markdown-renderer">
    <div v-if="loading" class="markdown-hint">{{ t.mdLoading }}</div>
    <div v-else-if="failed" class="markdown-hint">{{ t.mdFailed }}</div>
    <article
      v-else
      ref="renderer"
      class="markdown-body"
      @click="onClick"
      v-html="html"
    ></article>
  </div>
</template>

<style scoped>
.markdown-renderer {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 20px 28px 32px;
  background: var(--paper);
  color: var(--ink);
}
.markdown-hint {
  color: var(--muted);
  font-size: 13px;
}
.markdown-body {
  max-width: 760px;
  font-size: 14px;
  line-height: 1.7;
  word-break: break-word;
}
.markdown-body :deep(h1),
.markdown-body :deep(h2),
.markdown-body :deep(h3),
.markdown-body :deep(h4) {
  margin: 1.2em 0 0.5em;
  font-weight: 600;
  line-height: 1.3;
}
.markdown-body :deep(h1) { font-size: 1.7em; }
.markdown-body :deep(h2) { font-size: 1.4em; }
.markdown-body :deep(h3) { font-size: 1.15em; }
.markdown-body :deep(p) { margin: 0.6em 0; }
.markdown-body :deep(ul),
.markdown-body :deep(ol) { padding-left: 1.6em; }
.markdown-body :deep(li) { margin: 0.2em 0; }
.markdown-body :deep(a) { color: var(--accent); text-decoration: none; }
.markdown-body :deep(a:hover) { text-decoration: underline; }
.markdown-body :deep(code) {
  font-family: 'Cascadia Mono', Consolas, monospace;
  font-size: 0.9em;
  padding: 0.1em 0.35em;
  border-radius: 4px;
  background: var(--soft);
}
.markdown-body :deep(pre) {
  padding: 12px 14px;
  border-radius: 8px;
  background: var(--soft);
  overflow: auto;
}
.markdown-body :deep(pre code) { padding: 0; background: transparent; }
.markdown-body :deep(blockquote) {
  margin: 0.8em 0;
  padding: 2px 14px;
  border-left: 3px solid var(--line);
  color: var(--muted);
}
.markdown-body :deep(table) {
  border-collapse: collapse;
  margin: 0.8em 0;
  font-size: 0.95em;
}
.markdown-body :deep(th),
.markdown-body :deep(td) {
  border: 1px solid var(--line);
  padding: 4px 10px;
}
.markdown-body :deep(th) { background: var(--soft); font-weight: 600; }
.markdown-body :deep(img) { max-width: 100%; height: auto; border-radius: 6px; }
.markdown-body :deep(hr) { border: 0; border-top: 1px solid var(--line); margin: 1.4em 0; }
</style>
