// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {assetUrl} from '../types'
import {previewFormat, previewT} from '../i18n'

const props = defineProps<{path: string; name: string}>()
const t = previewT

const loaded = ref(false)
const error = ref<string | null>(null)
const sample = ref('The quick brown fox jumps over the lazy dog.\n敏捷的棕色狐狸跳过懒狗。')
const fontSize = ref(36)
let fontFace: FontFace | null = null

const cssFamily = computed(() => `"ShineKyPreviewFont-${hash(props.path)}"`)

function hash(value: string): string {
  let result = 0
  for (let index = 0; index < value.length; index += 1) {
    result = (result * 31 + value.charCodeAt(index)) | 0
  }
  return Math.abs(result).toString(36)
}

async function load() {
  error.value = null
  loaded.value = false
  if (fontFace) {
    document.fonts.delete(fontFace)
    fontFace = null
  }
  try {
    const response = await fetch(assetUrl(props.path))
    if (!response.ok) throw new Error(`HTTP ${response.status}`)
    const data = await response.arrayBuffer()
    fontFace = new FontFace(cssFamily.value, data)
    await fontFace.load()
    document.fonts.add(fontFace)
    loaded.value = true
  } catch (caught) {
    error.value = previewFormat(t.value.fontLoadError, {error: String(caught)})
  }
}

watch(() => props.path, load)
onMounted(load)
onBeforeUnmount(() => {
  if (fontFace) document.fonts.delete(fontFace)
})
</script>

<template>
  <div class="font-renderer">
    <div v-if="error" class="font-error">{{ error }}</div>
    <template v-else>
      <div class="font-toolbar">
        <label>{{ t.fontSize }} <input v-model.number="fontSize" type="range" min="12" max="96" /></label>
        <span>{{ fontSize }}px</span>
      </div>
      <div class="font-stage" :style="{fontFamily: loaded ? cssFamily : 'inherit', fontSize: fontSize + 'px'}">
        <div class="font-alphabet">
          ABCDEFGHIJKLM<br />
          NOPQRSTUVWXYZ<br />
          abcdefghijklm<br />
          nopqrstuvwxyz<br />
          0123456789
        </div>
        <pre class="font-sample">{{ sample }}</pre>
        <textarea
          v-model="sample"
          class="font-input"
          rows="3"
          spellcheck="false"
          :placeholder="t.fontPlaceholder"
        ></textarea>
      </div>
    </template>
  </div>
</template>

<style scoped>
.font-renderer {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: auto;
  padding: 18px 26px;
  background: var(--paper);
  color: var(--ink);
}
.font-error {
  color: #b42318;
  padding: 24px;
}
.font-toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--line);
  margin-bottom: 16px;
  font-size: 12px;
  color: var(--muted);
}
.font-toolbar input {
  vertical-align: middle;
  margin-left: 6px;
}
.font-stage {
  line-height: 1.25;
  word-break: break-word;
}
.font-alphabet {
  letter-spacing: 0.02em;
}
.font-sample {
  margin: 18px 0;
  white-space: pre-wrap;
  font: inherit;
}
.font-input {
  width: 100%;
  box-sizing: border-box;
  font: inherit;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--soft);
  color: var(--ink);
  resize: vertical;
}
</style>
