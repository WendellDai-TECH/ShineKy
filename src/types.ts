export type LauncherKind = "文件" | "文件夹" | "网址" | "文本" | "多项目";
export interface LauncherItem {
  id: number;
  name: string;
  target: string;
  category: string;
  kind: LauncherKind;
  icon?: string;
  custom_icon?: string;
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
