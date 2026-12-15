// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import type {TextPage} from '../types'
import {previewFormat, previewT} from '../i18n'

const props = defineProps<{path: string}>()
const t = previewT

const MAX_ROWS = 2000
const MAX_COLS = 100
const MAX_TEXT_BYTES = 2 * 1024 * 1024

const rows = ref<string[][]>([])
const loading = ref(true)
const error = ref<string | null>(null)
const truncatedRows = ref(false)
const truncatedCols = ref(false)
let token = 0

async function loadText(path: string): Promise<{text: string; cut: boolean}> {
  let offset = 0
  let text = ''
  let cut = false
  while (true) {
    const page = await invoke<TextPage>('preview_read_text', {
      path,
      offset,
      maxBytes: 256 * 1024,
    })
    text += page.chunk
    if (page.nextOffset === null) break
    if (text.length >= MAX_TEXT_BYTES) {
      cut = true
      break
    }
    offset = page.nextOffset
  }
  return {text, cut}
}

function detectDelimiter(text: string): string {
  let comma = 0
  let semicolon = 0
  let tab = 0
  let inQuotes = false
  let lines = 0
  for (let index = 0; index < text.length && lines < 10; index += 1) {
    const char = text[index]
    if (char === '"') {
      inQuotes = !inQuotes
      continue
    }
    if (inQuotes) continue
    if (char === '\n') {
      lines += 1
      continue
    }
    if (char === ',') comma += 1
    else if (char === ';') semicolon += 1
    else if (char === '\t') tab += 1
  }
  if (tab > comma && tab >= semicolon) return '\t'
  if (semicolon > comma) return ';'
  return ','
}

function parseCsv(
  text: string,
  delimiter: string,
): {rows: string[][]; truncatedRows: boolean; truncatedCols: boolean} {
  const parsed: string[][] = []
  let row: string[] = []
  let field = ''
  let inQuotes = false
  let cutRows = false
  let cutCols = false
  let index = 0

  const finishField = () => {
    if (row.length < MAX_COLS) row.push(field)
    else cutCols = true
    field = ''
  }
  const finishRow = () => {
    if (row.length === 0 && field.length === 0) return
    finishField()
    if (parsed.length < MAX_ROWS) parsed.push(row)
    else cutRows = true
    row = []
  }

  while (index < text.length) {
    const char = text[index]
    if (inQuotes) {
      if (char === '"') {
        if (text[index + 1] === '"') {
          field += '"'
          index += 2
          continue
        }
        inQuotes = false
        index += 1
        continue
      }
      field += char
      index += 1
      continue
    }
    if (char === '"' && field.length === 0) {
      inQuotes = true
      index += 1
      continue
    }
    if (char === delimiter) {
      finishField()
      index += 1
      continue
    }
    if (char === '\r' || char === '\n') {
      if (char === '\r' && text[index + 1] === '\n') index += 1
      finishRow()
      index += 1
      continue
    }
    field += char
    index += 1
  }
  if (field.length > 0 || row.length > 0) {
    finishRow()
  }
  return {rows: parsed, truncatedRows: cutRows, truncatedCols: cutCols}
}

function columnName(index: number): string {
  let name = ''
  let value = index
  while (value >= 0) {
    name = String.fromCharCode(65 + (value % 26)) + name
    value = Math.floor(value / 26) - 1
  }
  return name
}

const columnCount = computed(() => {
  let max = 0
  for (const row of rows.value) {
    if (row.length > max) max = row.length
  }
  return Math.min(MAX_COLS, Math.max(1, max))
})
const columns = computed(() => Array.from({length: columnCount.value}, (_, index) => columnName(index)))
const truncated = computed(() => truncatedRows.value || truncatedCols.value)

function displayCell(value: string | undefined): string {
  return (value ?? '').replace(/\r?\n/g, ' ')
}

async function load() {
  const myToken = ++token
  loading.value = true
  error.value = null
  rows.value = []
  truncatedRows.value = false
  truncatedCols.value = false
  try {
    const {text, cut} = await loadText(props.path)
    if (myToken !== token) return
    const delimiter = detectDelimiter(text)
    const result = parseCsv(text, delimiter)
    rows.value = result.rows
    truncatedRows.value = result.truncatedRows || cut
    truncatedCols.value = result.truncatedCols
  } catch (caught) {
    if (myToken === token) error.value = String(caught)
  } finally {
    if (myToken === token) loading.value = false
  }
}

watch(() => props.path, load)
onMounted(load)
onBeforeUnmount(() => {
  token += 1
})
</script>

<template>
  <div class="csv-renderer">
    <div v-if="loading" class="csv-state">{{ t.loading }}</div>
    <div v-else-if="error" class="csv-state is-error">{{ error }}</div>
    <div v-else-if="!rows.length" class="csv-state">{{ t.csvEmpty }}</div>
    <template v-else>
      <div class="csv-scroll">
        <table class="csv-table">
          <colgroup>
            <col class="csv-col-index" />
            <col v-for="col in columns" :key="col" class="csv-col-data" />
          </colgroup>
          <thead>
            <tr>
              <th class="csv-corner"></th>
              <th v-for="col in columns" :key="col" class="csv-col-head">{{ col }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(row, rowIndex) in rows" :key="rowIndex">
              <th class="csv-row-head">{{ rowIndex + 1 }}</th>
              <td
                v-for="(_, colIndex) in columns"
                :key="colIndex"
                :title="row[colIndex] ?? ''"
              >
                {{ displayCell(row[colIndex]) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <div v-if="truncated" class="csv-note">
        {{ previewFormat(t.csvTruncated, {rows: rows.length, cols: columns.length}) }}
      </div>
    </template>
  </div>
</template>

<style scoped>
.csv-renderer {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  position: relative;
  background: var(--paper);
  color: var(--ink);
}
.csv-state {
  flex: 1;
  display: grid;
  place-items: center;
  color: var(--muted);
  font-size: 13px;
  padding: 24px;
}
.csv-state.is-error {
  color: #b42318;
}
.csv-scroll {
  flex: 1;
  min-height: 0;
  overflow: auto;
}
.csv-table {
  border-collapse: separate;
  border-spacing: 0;
  table-layout: fixed;
  width: max-content;
  font-size: 12.5px;
}
.csv-col-index {
  width: 44px;
}
.csv-col-data {
  width: 120px;
}
.csv-table th,
.csv-table td {
  height: 26px;
  box-sizing: border-box;
  padding: 0 8px;
  border-right: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
  background: var(--paper);
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  text-align: left;
  font-weight: 400;
}
.csv-col-head,
.csv-corner {
  position: sticky;
  top: 0;
  z-index: 2;
  background: var(--soft) !important;
  color: var(--muted);
  text-align: center !important;
  font-weight: 500 !important;
}
.csv-corner {
  left: 0;
  z-index: 3;
}
.csv-row-head {
  position: sticky;
  left: 0;
  z-index: 1;
  background: var(--soft) !important;
  color: var(--muted);
  text-align: center !important;
  font-weight: 500 !important;
}
.csv-note {
  flex: none;
  padding: 5px 10px;
  border-top: 1px solid var(--line);
  color: var(--muted);
  font-size: 11px;
  text-align: right;
}
</style>
