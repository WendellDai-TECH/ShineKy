// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

export type FileKind =
  | 'image'
  | 'text'
  | 'csv'
  | 'code'
  | 'markdown'
  | 'pdf'
  | 'audio'
  | 'video'
  | 'font'
  | 'archive'
  | 'office'
  | 'folder'
  | 'binary'
  | 'other'

export interface OpenedPreview {
  path: string
  name: string
  folder: string
  isDir: boolean
  kind: FileKind
  size: number | null
  modified: number | null
  siblings: string[]
  source: string
  hasShellHandler: boolean
  natural: NaturalSize | null
}

export interface NaturalSize {
  width: number
  height: number
}

export interface DirEntry {
  name: string
  path: string
  isDir: boolean
  size: number | null
  modified: number | null
  icon: string | null
}

export interface DirListing {
  path: string
  parent: string | null
  entries: DirEntry[]
  total: number
  truncated: boolean
}

export interface ArchiveEntry {
  name: string
  path: string
  isDir: boolean
  size: number | null
  compressedSize: number | null
  modified: string | null
  extension: string | null
}

export interface ArchiveListing {
  path: string
  innerPath: string
  parent: string | null
  entries: ArchiveEntry[]
  totalEntries: number
  totalSize: number
  format: string
  truncated: boolean
}

export interface TextPage {
  encoding: string
  chunk: string
  offset: number
  nextOffset: number | null
  totalBytes: number
  truncated: boolean
}

export const ASSET_ORIGIN = 'http://preview-asset.localhost/'
export const assetUrl = (path: string) => ASSET_ORIGIN + encodeURIComponent(path)

export function formatSize(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined) return ''
  if (bytes < 1024) return `${bytes} B`
  const units = ['KB', 'MB', 'GB', 'TB']
  let value = bytes
  let unit = -1
  do {
    value /= 1024
    unit += 1
  } while (value >= 1024 && unit < units.length - 1)
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`
}

export function formatDate(millis: number | null | undefined): string {
  if (!millis) return ''
  try {
    return new Date(millis).toLocaleString()
  } catch {
    return ''
  }
}

/** Map a file name to a highlight.js language id, or null for plain text. */
export function languageFor(name: string): string | null {
  const ext = (name.split('.').pop() || '').toLowerCase()
  const table: Record<string, string> = {
    js: 'javascript', mjs: 'javascript', cjs: 'javascript', jsx: 'javascript',
    ts: 'typescript', tsx: 'typescript',
    vue: 'xml', html: 'xml', htm: 'xml', xml: 'xml', svg: 'xml',
    css: 'css', scss: 'scss', less: 'less',
    json: 'json', jsonc: 'json',
    md: 'markdown', markdown: 'markdown',
    py: 'python', rb: 'ruby', rs: 'rust', go: 'go', java: 'java', kt: 'kotlin',
    c: 'c', h: 'c', cpp: 'cpp', hpp: 'cpp', cs: 'csharp',
    sh: 'bash', bash: 'bash', zsh: 'bash', ps1: 'powershell', bat: 'dos', cmd: 'dos',
    sql: 'sql', php: 'php', swift: 'swift', m: 'objectivec', dart: 'dart',
    lua: 'lua', r: 'r', scala: 'scala', yaml: 'yaml', yml: 'yaml', toml: 'ini',
    ini: 'ini', cfg: 'ini', gradle: 'groovy', cmake: 'cmake', proto: 'protobuf',
    diff: 'diff', patch: 'diff', makefile: 'makefile',
  }
  return table[ext] ?? null
}
