// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, defineAsyncComponent, ref, watch} from 'vue'
import {previewT} from '../i18n'
import {assetUrl} from '../types'

const props = defineProps<{path: string; name: string}>()
const t = previewT

// Each viewer is a separate chunk; only the one matching the file's
// extension is downloaded.
const DocxViewer = defineAsyncComponent(() => import('@vue-office/docx'))
const ExcelViewer = defineAsyncComponent(() => import('@vue-office/excel'))
const PptxViewer = defineAsyncComponent(() => import('@vue-office/pptx'))

const kind = computed(() => {
  const ext = (props.name.split('.').pop() || '').toLowerCase()
  if (ext === 'docx' || ext === 'docm') return 'docx'
  if (ext === 'xlsx' || ext === 'xls' || ext === 'xlsm' || ext === 'xlsb') return 'excel'
  if (ext === 'pptx' || ext === 'pptm' || ext === 'ppsx') return 'pptx'
  return 'docx'
})

const loading = ref(true)
const error = ref<string | null>(null)

const src = computed(() => assetUrl(props.path))
const isLegacyXls = computed(() => /\.xls$/i.test(props.name))
const excelOptions = computed(() => ({
  minColLength: 0,
  minRowLength: 0,
  xls: isLegacyXls.value,
}))

function onRendered() {
  loading.value = false
  error.value = null
}

function onError(event: unknown) {
  loading.value = false
  if (event) console.warn('Office preview failed', event)
  error.value = t.value.officeFailed
}

watch(() => props.path, () => {
  loading.value = true
  error.value = null
})
</script>

<template>
  <div class="office-renderer">
    <div v-if="error" class="office-error">
      <p>{{ error }}</p>
    </div>
    <template v-else>
      <div v-if="loading" class="office-hint office-overlay">{{ t.officeLoading }}</div>
      <DocxViewer
        v-if="kind === 'docx'"
        :src="src"
        class="office-viewer"
        @rendered="onRendered"
        @error="onError"
      />
      <ExcelViewer
        v-else-if="kind === 'excel'"
        :src="src"
        class="office-viewer"
        :options="excelOptions"
        @rendered="onRendered"
        @error="onError"
      />
      <PptxViewer
        v-else
        :src="src"
        class="office-viewer"
        @rendered="onRendered"
        @error="onError"
      />
    </template>
  </div>
</template>

<style scoped>
.office-renderer {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: var(--paper);
  color: var(--ink);
}
.office-viewer {
  flex: 1;
  min-height: 0;
  overflow: auto;
}
.office-hint,
.office-error {
  flex: 1;
  display: grid;
  place-items: center;
  color: var(--muted);
  font-size: 13px;
  padding: 24px;
  text-align: center;
}
.office-error {
  color: #b42318;
}
.office-overlay {
  position: absolute;
  inset: 0;
  background: var(--paper);
}
</style>
