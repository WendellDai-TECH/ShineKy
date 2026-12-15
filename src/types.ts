// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

export type LauncherKind = "文件" | "文件夹" | "网址" | "文本" | "多项目" | "工具" | "收纳格";
export interface LauncherItem {
  id: number;
  name: string;
  target: string;
  category: string;
  kind: LauncherKind;
  icon?: string;
  custom_icon?: string;
  cover_image?: string;
  run_as_admin?: boolean;
  created_at: number;
  last_launched: number | null;
}
export interface IconCandidate {
  id: string;
  label: string;
  group: string;
  data_url: string;
}
export interface WebsiteMeta {
  title: string | null;
  favicons: IconCandidate[];
  error: string | null;
}
export type UiTheme = "system" | "light" | "dark";
export interface DropImportResult {
  added: LauncherItem[];
  skipped_duplicates: number;
  failed: string[];
}
export interface WebSearchEngine {
  keyword: string;
  name: string;
  urlTemplate: string;
}
export interface NetworkProxyConfig {
  mode: "system" | "direct" | "manual";
  host: string;
  port: number;
  username: string;
}
export interface DetectedBrowser {
  name: string;
  path: string;
}
export interface EnvVarEntry {
  key: string;
  value: string;
}
export interface BackupRestoreSummary {
  restored_items: number;
  skipped_items: number;
  restored_settings: number;
  safety_backup_path: string;
}
export interface EverythingItem {
  name: string;
  path: string;
  full_path: string;
  is_folder: boolean;
}
export interface EverythingSearchResponse {
  available: boolean;
  total: number;
  items: EverythingItem[];
  message: string | null;
}
export type TerminalShell = "cmd" | "powershell";
export interface LobeIconEntry {
  id: string;
  name: string;
  color: boolean;
  svg: string;
  q?: string;
}
export interface LocalIconItem {
  path: string;
  name: string;
  file_name: string;
  source_dir: string;
  rel_path: string;
  data_url: string;
}
export interface LocalIconPage {
  total: number;
  matched: number;
  offset: number;
  has_more: boolean;
  items: LocalIconItem[];
  missing_dirs: string[];
  sources: string[];
}
export interface WithIconsStyleInfo {
  name: string;
  title: string;
  label_zh: string;
  group: string;
  palette: boolean;
}
export interface WithIconsCategoryInfo {
  id: string;
  label_zh: string;
  count: number;
}
export interface WithIconsCatalogInfo {
  version: string;
  total_icons: number;
  total_styles: number;
  total_variants: number;
  styles: WithIconsStyleInfo[];
  categories: WithIconsCategoryInfo[];
}
export interface WithIconsItem {
  name: string;
  category: string;
  category_zh: string;
  style: string;
  palette: boolean;
  svg: string;
}
export interface WithIconsPage {
  total: number;
  matched: number;
  offset: number;
  has_more: boolean;
  style: string;
  style_palette: boolean;
  items: WithIconsItem[];
}
export interface ReleaseAssetInfo {
  name: string;
  size: number;
  download_url: string;
}
export interface ReleaseNoteEntry {
  tag_name: string;
  version: string;
  name: string;
  published_at: string;
  body: string;
  html_url: string;
  prerelease: boolean;
  is_current: boolean;
}
export interface UpdateCheckResult {
  source: "gitee" | "github";
  source_label: string;
  latency_ms: number;
  current_version: string;
  latest_version: string;
  has_update: boolean;
  tag_name: string;
  release_name: string;
  published_at: string;
  body: string;
  html_url: string;
  exe_asset: ReleaseAssetInfo | null;
  zip_asset: ReleaseAssetInfo | null;
  sha256_url: string | null;
  releases: ReleaseNoteEntry[];
}
export type UpdateSource = "auto" | "gitee" | "github";
export interface UpdateProgressEvent {
  stage: string;
  downloaded: number;
  total: number;
  percent: number;
  message: string;
}

export interface DialogControlInfo {
  kind: string;
  text: string;
  className: string;
}
export interface DialogInfo {
  found: boolean;
  strategy: string;
  windowTitle: string;
  className: string;
  elevated: boolean;
  controls: DialogControlInfo[];
}
export interface DialogJumpResult {
  ok: boolean;
  message: string;
  strategy: string;
  windowTitle: string;
  appliedPath: string;
  requiresConfirmation: boolean;
}

// ---- 应用商店 / 扩展 ----
export interface ManifestTool {
  id: string;
  name: Record<string, string>;
  description: Record<string, string>;
  keywords?: string[];
}
export interface InstalledPackage {
  id: string;
  version: string;
  source: string;
  state: string;
  fingerprint: string | null;
  manifest: {
    name?: Record<string, string>;
    description?: Record<string, string>;
    tools: ManifestTool[];
    permissions?: string[];
    releaseNotes?: Record<string, string>;
    builtAt?: string;
  } | null;
  installed_at: number;
  placed_tools: string[];
  /** Categories the package's pocket is shown in (owner first). */
  pocket_categories?: string[];
  directory: string;
  bytes: number;
  has_update: boolean;
  latest_version: string | null;
  release_notes: Record<string, string> | null;
}
export interface CatalogEntry {
  id: string;
  version: string;
  name: Record<string, string>;
  description: Record<string, string>;
  license?: string;
  price?: number;
  size?: number;
  url?: string;
  sha256?: string;
  categories?: string[];
  tools?: ManifestTool[];
}
export interface Catalog {
  version: number;
  updated_at?: string;
  packages: CatalogEntry[];
}
export interface InstallResult {
  package: InstalledPackage;
  needs_trust: boolean;
  fingerprint: string | null;
}
export interface PlaceResult {
  pocket: number;
  placed: number;
  categories: string[];
}
export interface DownloadProgress {
  package: string;
  stage: string;
  downloaded: number;
  total: number;
  percent: number;
}
// ---- 收纳格 ----
export interface Pocket {
  id: number;
  name: string;
  category: string;
  icon?: string | null;
  entries: LauncherItem[];
  /** Other categories this pocket is also shown in. */
  also_in?: string[];
}
