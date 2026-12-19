// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { invoke } from "@tauri-apps/api/core";
import type {
  Catalog,
  CatalogEntry,
  DialogInfo,
  DownloadProgress,
  InstallResult,
  InstalledPackage,
  PlaceResult,
  Pocket,
  DialogJumpResult,
  BackupRestoreSummary,
  DetectedBrowser,
  DropImportResult,
  EverythingSearchResponse,
  IconCandidate,
  LauncherItem,
  LauncherKind,
  LocalIconPage,
  TerminalShell,
  UpdateCheckResult,
  UpdateSource,
  WebsiteMeta,
  WithIconsCatalogInfo,
  WithIconsPage,
} from "./types";
const isTauri = () => "__TAURI_INTERNALS__" in window;
const demoKey = "shineky.preview.v1";
const loadDemo = (): LauncherItem[] => {
  try {
    return JSON.parse(localStorage.getItem(demoKey) || "[]") as LauncherItem[];
  } catch {
    return [];
  }
};
let settingsWriteChain: Promise<void> = Promise.resolve();
export const api = {
  async listItems(): Promise<LauncherItem[]> {
    return isTauri() ? invoke<LauncherItem[]>("list_items") : loadDemo();
  },
  async addItem(
    name: string,
    target: string,
    kind: LauncherKind,
    category = "常用收藏",
    customIcon?: string | null,
    coverImage?: string | null,
    runAsAdmin?: boolean,
  ): Promise<LauncherItem> {
    if (isTauri())
      return invoke<LauncherItem>("add_item", {
        name,
        target,
        kind,
        category,
        customIcon: customIcon ?? null,
        coverImage: coverImage ?? null,
        runAsAdmin: runAsAdmin ?? false,
      });
    const items = loadDemo();
    const row = {
      id: Date.now(),
      name,
      target,
      category,
      kind,
      icon: customIcon || undefined,
      custom_icon: customIcon || undefined,
      cover_image: coverImage || undefined,
      run_as_admin: runAsAdmin ?? false,
      created_at: Date.now(),
      last_launched: null,
    };
    items.unshift(row);
    localStorage.setItem(demoKey, JSON.stringify(items));
    return row;
  },
  async updateItem(
    id: number,
    name: string,
    target: string,
    kind: LauncherKind,
    category: string,
    customIcon?: string | null,
    coverImage?: string | null,
    clearCover = false,
    runAsAdmin?: boolean,
  ): Promise<LauncherItem> {
    if (isTauri())
      return invoke<LauncherItem>("update_item", {
        id,
        name,
        target,
        kind,
        category,
        customIcon: customIcon === undefined ? null : customIcon,
        coverImage: coverImage === undefined ? null : coverImage,
        clearCover,
        runAsAdmin: runAsAdmin ?? false,
      });
    const items = loadDemo();
    const idx = items.findIndex((x) => x.id === id);
    if (idx < 0) throw new Error("项目已不存在");
    const nextIcon =
      customIcon === undefined
        ? items[idx].custom_icon
        : customIcon || undefined;
    const nextCover = clearCover
 ? undefined
 : coverImage === undefined
   ? items[idx].cover_image
   : coverImage || undefined;
    const updated = {
      ...items[idx],
      name,
      target,
      kind,
      category,
      icon: nextIcon,
      custom_icon: nextIcon,
      cover_image: nextCover,
      run_as_admin: runAsAdmin ?? items[idx].run_as_admin ?? false,
    };
    items[idx] = updated;
    localStorage.setItem(demoKey, JSON.stringify(items));
    return updated;
  },
  async listIconCandidates(
    kind: string,
    target: string,
  ): Promise<IconCandidate[]> {
    if (!isTauri()) return [];
    return invoke<IconCandidate[]>("list_icon_candidates", { kind, target });
  },
  async pickCustomIcon(): Promise<IconCandidate[]> {
    if (!isTauri())
      throw new Error("自选本地图标文件需要在 ShineKy 桌面客户端中使用");
    return invoke<IconCandidate[]>("pick_custom_icon");
  },
  async pickCoverImage(): Promise<string | null> {
    if (!isTauri()) return null;
    return invoke<string | null>("pick_cover_image");
  },
  async fetchWebsiteMeta(url: string): Promise<WebsiteMeta> {
    if (!isTauri()) {
      return {
        title: null,
        favicons: [],
        error: "网页预览暂不支持自动抓取网页标题与 Favicon",
      };
    }
    return invoke<WebsiteMeta>("fetch_website_meta", { url });
  },
  async scanLocalIconDirs(
    dirs: string[],
    options?: {
      query?: string;
      sourceFilter?: string;
      offset?: number;
      limit?: number;
      forceRefresh?: boolean;
    },
  ): Promise<LocalIconPage> {
    if (!isTauri()) {
      return {
        total: 0,
        matched: 0,
        offset: 0,
        has_more: false,
        items: [],
        missing_dirs: [],
        sources: [],
      };
    }
    return invoke<LocalIconPage>("scan_local_icon_dirs", {
      dirs,
      query: options?.query ?? null,
      sourceFilter: options?.sourceFilter ?? null,
      offset: options?.offset ?? 0,
      limit: options?.limit ?? 48,
      forceRefresh: options?.forceRefresh ?? false,
    });
  },
  async loadLocalIconData(path: string): Promise<string> {
    if (!isTauri()) {
      throw new Error("读取本机图标文件需要在 ShineKy 桌面客户端中使用");
    }
    return invoke<string>("load_local_icon_data", { path });
  },
  async withiconsMeta(): Promise<WithIconsCatalogInfo> {
    if (!isTauri()) {
      return {
        version: "0.7.2",
        total_icons: 0,
        total_styles: 0,
        total_variants: 0,
        styles: [],
        categories: [],
      };
    }
    return invoke<WithIconsCatalogInfo>("withicons_meta");
  },
  async queryWithicons(
    style: string,
    options?: {
      query?: string;
      category?: string;
      offset?: number;
      limit?: number;
    },
  ): Promise<WithIconsPage> {
    if (!isTauri()) {
      return {
        total: 0,
        matched: 0,
        offset: 0,
        has_more: false,
        style,
        style_palette: true,
        items: [],
      };
    }
    return invoke<WithIconsPage>("query_withicons", {
      style,
      query: options?.query ?? null,
      category: options?.category ?? null,
      offset: options?.offset ?? 0,
      limit: options?.limit ?? 48,
    });
  },
  async checkForUpdates(source: UpdateSource = "auto"): Promise<UpdateCheckResult> {
    if (!isTauri()) {
      throw new Error("在线检查更新需要在 ShineKy Windows 桌面客户端中使用");
    }
    return invoke<UpdateCheckResult>("check_for_updates", { source });
  },
  async downloadAndApplyUpdate(params: {
    downloadUrl: string;
    expectedName: string;
    expectedSize: number;
    sha256Url?: string | null;
  }): Promise<string> {
    if (!isTauri()) {
      throw new Error("在线下载更新需要在 ShineKy Windows 桌面客户端中使用");
    }
    return invoke<string>("download_and_apply_update", {
      downloadUrl: params.downloadUrl,
      expectedName: params.expectedName,
      expectedSize: params.expectedSize,
      sha256Url: params.sha256Url ?? null,
    });
  },
  async addDroppedPaths(
    paths: string[],
    category = "常用收藏",
  ): Promise<DropImportResult> {
    if (!isTauri())
      throw new Error("拖入本机文件或文件夹需要在 ShineKy 桌面客户端中使用");
    return invoke<DropImportResult>("add_dropped_paths", { paths, category });
  },
  async revealInExplorer(target: string) {
    if (!isTauri())
      throw new Error("网页预览不支持打开本地文件位置");
    return invoke<void>("reveal_in_explorer", { target });
  },
  async getDataDir(): Promise<string> {
    if (!isTauri()) return "浏览器本地预览存储（非桌面 SQLite）";
    return invoke<string>("get_data_dir");
  },
  async openDataDir() {
    if (!isTauri()) throw new Error("网页预览无本机数据目录");
    return invoke<void>("open_data_dir");
  },
  async renameCategory(oldName: string, newName: string): Promise<number> {
    if (isTauri())
      return invoke<number>("rename_category", {
        oldName,
        newName,
      });
    const items = loadDemo();
    let moved = 0;
    for (const item of items) {
      if (item.category === oldName) {
        item.category = newName;
        moved += 1;
      }
    }
    localStorage.setItem(demoKey, JSON.stringify(items));
    return moved;
  },
  async reassignCategory(
    fromCategory: string,
    toCategory: string,
  ): Promise<number> {
    if (isTauri())
      return invoke<number>("reassign_category", {
        fromCategory,
        toCategory,
      });
    return this.renameCategory(fromCategory, toCategory);
  },
  async reorderItems(ids: number[]): Promise<void> {
    if (isTauri()) return invoke<void>("reorder_items", { ids });
    const items = loadDemo();
    const byId = new Map(items.map((item) => [item.id, item]));
    const ordered: LauncherItem[] = [];
    const seen = new Set<number>();
    for (const id of ids) {
      const found = byId.get(id);
      if (found) {
        ordered.push(found);
        seen.add(id);
      }
    }
    for (const item of items) {
      if (!seen.has(item.id)) ordered.push(item);
    }
    localStorage.setItem(demoKey, JSON.stringify(ordered));
  },
  async checkInvalidItems(): Promise<LauncherItem[]> {
    if (!isTauri()) return [];
    return invoke<LauncherItem[]>("check_invalid_items");
  },
  async backupExport(): Promise<string | null> {
    if (!isTauri()) throw new Error("网页预览不支持导出本地备份文件");
    return invoke<string | null>("backup_export");
  },
  async backupRestore(): Promise<BackupRestoreSummary | null> {
    if (!isTauri()) throw new Error("网页预览不支持导入本地备份文件");
    return invoke<BackupRestoreSummary | null>("backup_restore");
  },
  async detectBrowsers(): Promise<DetectedBrowser[]> {
    if (!isTauri()) return [];
    return invoke<DetectedBrowser[]>("detect_browsers");
  },
  async openWebUrl(url: string) {
    if (isTauri()) return invoke<void>("open_web_url", { url });
    window.open(url, "_blank", "noopener");
  },
  async searchEverything(
    query: string,
    maxResults = 100,
  ): Promise<EverythingSearchResponse> {
    if (!isTauri()) {
      return {
        available: false,
        total: 0,
        items: [],
        message: "Everything 本地搜索需要在 ShineKy 桌面客户端中使用。",
      };
    }
    return invoke<EverythingSearchResponse>("search_everything", {
      query,
      maxResults,
    });
  },
  async openLocalPath(path: string) {
    if (!isTauri()) {
      throw new Error("网页预览不能打开本机文件；请在 ShineKy 桌面客户端中使用");
    }
    return invoke<void>("open_local_path", { path });
  },
  async runTerminalCommand(
    command: string,
    shell: TerminalShell = "cmd",
    keepOpen = true,
  ) {
    if (!isTauri()) {
      throw new Error("网页预览不能执行系统命令；请在 ShineKy 桌面客户端中使用");
    }
    return invoke<void>("run_terminal_command", {
      command,
      shell,
      keepOpen,
    });
  },
  async runAsAdmin(target: string) {
    if (!isTauri())
      throw new Error("管理员身份运行需要在 ShineKy 桌面客户端中使用");
    return invoke<void>("run_as_admin", { target });
  },
  async openWithDialog(target: string) {
    if (!isTauri())
      throw new Error("「打开方式」对话框需要在 ShineKy 桌面客户端中使用");
    return invoke<void>("open_with_dialog", { target });
  },
  async showExplorerContextMenu(target: string) {
    if (!isTauri())
      throw new Error("资源管理器菜单需要在 ShineKy 桌面客户端中使用");
    return invoke<void>("show_explorer_context_menu", { target });
  },
  async createDesktopShortcut(name: string, target: string, kind: string) {
    if (!isTauri())
      throw new Error("创建桌面快捷方式需要在 ShineKy 桌面客户端中使用");
    return invoke<string>("create_desktop_shortcut", { name, target, kind });
  },
  async exitApp() {
    if (isTauri()) return invoke<void>("exit_app");
  },
  async testProxyConnection(
    mode: string,
    host: string,
    port: number,
  ): Promise<string> {
    if (!isTauri()) return "网页预览无法测试本机代理端口";
    return invoke<string>("test_proxy_connection", { mode, host, port });
  },
  async getAutostart(): Promise<boolean> {
    if (!isTauri()) return false;
    return invoke<boolean>("get_autostart");
  },
  async setAutostart(enabled: boolean): Promise<boolean> {
    if (!isTauri()) throw new Error("仅 Windows 桌面客户端支持开机启动");
    return invoke<boolean>("set_autostart", { enabled });
  },
  async removeItem(id: number) {
    if (isTauri()) return invoke<void>("remove_item", { id });
    localStorage.setItem(
      demoKey,
      JSON.stringify(loadDemo().filter((x) => x.id !== id)),
    );
  },
  async launchItem(id: number) {
    if (isTauri()) return invoke("launch_item", { id });
    const items = loadDemo();
    const x = items.find((y) => y.id === id);
    if (!x) throw new Error("项目已不存在");
    if (/^https?:/i.test(x.target)) window.open(x.target, "_blank", "noopener");
    else
      throw new Error(
        "网页预览不能启动本机程序；请在 ShineKy 桌面客户端中运行",
      );
  },
  async chooseTarget(kind: string): Promise<string | null> {
    if (!isTauri()) return null;
    return invoke<string | null>("choose_target", { kind });
  },
  async chooseFolder(): Promise<string | null> {
    if (!isTauri()) return null;
    return invoke<string | null>("choose_folder");
  },
  async getDialogInfo(): Promise<DialogInfo | null> {
    if (!isTauri()) return null;
    return invoke<DialogInfo>("get_dialog_info");
  },
  async listDialogQuickFolders(): Promise<string[]> {
    if (!isTauri()) return [];
    return invoke<string[]>("list_dialog_quick_folders");
  },
  /** Whole-disk folder search for the dialog-jump panel, backed by Everything. */
  async searchDialogFolders(query: string, maxResults = 30): Promise<string[]> {
    if (!isTauri()) return [];
    return invoke<string[]>("search_dialog_folders", { query, maxResults });
  },
  async jumpDialogToFolder(
    path: string,
    elevatedAllowed = false,
  ): Promise<DialogJumpResult> {
    if (!isTauri())
      return {
        ok: false,
        message: "对话框跳转仅支持 Windows 桌面端",
        strategy: "unknown",
        windowTitle: "",
        appliedPath: "",
        requiresConfirmation: false,
      };
    return invoke<DialogJumpResult>("jump_dialog_to_folder", {
      path,
      elevatedAllowed,
    });
  },
  async refocusDialogWindow(): Promise<void> {
    if (isTauri()) await invoke("refocus_dialog_window");
  },
  async closeDialogPanel(): Promise<void> {
    if (isTauri()) await invoke("close_dialog_panel");
  },
  async settingsGet(): Promise<Record<string, string>> {
    if (isTauri()) return invoke<Record<string, string>>("settings_get");
    try {
      return JSON.parse(localStorage.getItem("shineky.settings.v1") || "{}");
    } catch {
      return {};
    }
  },
  async settingsSet(key: string, value: string) {
    if (isTauri()) return invoke("settings_set", { key, value });
    // Serialize preview writes: concurrent settingsSet calls previously
    // read the same snapshot and overwrote each other's keys.
    settingsWriteChain = settingsWriteChain.then(() => {
      const s = JSON.parse(localStorage.getItem("shineky.settings.v1") || "{}");
      s[key] = value;
      localStorage.setItem("shineky.settings.v1", JSON.stringify(s));
    });
    await settingsWriteChain;
  },
  // ---- 应用商店 ----
  async storeInstalled(): Promise<InstalledPackage[]> {
    return isTauri() ? invoke<InstalledPackage[]>("store_installed") : [];
  },
  async storeFetchCatalog(force = false): Promise<Catalog> {
    if (!isTauri()) throw new Error("应用商店需要在 ShineKy 桌面客户端中使用");
    return invoke<Catalog>("store_fetch_catalog", { force });
  },
  async storeDownload(params: { id: string; version: string; url: string; sha256?: string | null; size?: number | null }): Promise<string> {
    if (!isTauri()) throw new Error("下载扩展需要在 ShineKy 桌面客户端中使用");
    return invoke<string>("store_download", params);
  },
  async storeInstall(path: string, source: string, trustedFingerprint?: string | null): Promise<InstallResult> {
    if (!isTauri()) throw new Error("安装扩展需要在 ShineKy 桌面客户端中使用");
    return invoke<InstallResult>("store_install", { path, source, trustedFingerprint });
  },
  async storeUninstall(id: string): Promise<number> {
    return isTauri() ? invoke<number>("store_uninstall", { id }) : 0;
  },
  async storePlaceTools(req: { packageId: string; toolIds: string[]; categories: string[] }): Promise<PlaceResult> {
    return isTauri() ? invoke<PlaceResult>("store_place_tools", { req }) : { pocket: 0, placed: 0, categories: [] };
  },
  async storeVerifyAll(): Promise<string[]> {
    return isTauri() ? invoke<string[]>("store_verify_all") : [];
  },
  async storeOpenDir(id: string, version: string): Promise<void> {
    if (isTauri()) await invoke("store_open_dir", { id, version });
  },
  async pickSkpack(): Promise<string | null> {
    return isTauri() ? invoke<string | null>("pick_skpack") : null;
  },
  async openToolWindow(target: string): Promise<void> {
    if (isTauri()) await invoke("open_tool_window", { target });
  },
  async takeToolTarget(): Promise<string | null> {
    return isTauri() ? invoke<string | null>("take_tool_target") : null;
  },
  // ---- 收纳格 ----
  async pocketList(): Promise<Pocket[]> {
    return isTauri() ? invoke<Pocket[]>("pocket_list") : [];
  },
  async pocketCreate(name: string, category: string, itemIds: number[]): Promise<Pocket> {
    return isTauri() ? invoke<Pocket>("pocket_create", { name, category, itemIds }) : { id: 0, name, category, entries: [] };
  },
  /** Create a pocket that takes `anchor`'s sort slot (drop-onto-icon). */
  async pocketCreateAt(
    name: string,
    category: string,
    itemIds: number[],
    anchor: number | null,
  ): Promise<Pocket> {
    return isTauri()
      ? invoke<Pocket>("pocket_create_at", { name, category, itemIds, anchor })
      : { id: 0, name, category, entries: [] };
  },
  async pocketAdd(pocketId: number, itemId: number, position?: number | null): Promise<LauncherItem[]> {
    return isTauri() ? invoke<LauncherItem[]>("pocket_add", { pocketId, itemId, position }) : [];
  },
  async pocketRemove(pocketId: number, itemId: number): Promise<LauncherItem[]> {
    return isTauri() ? invoke<LauncherItem[]>("pocket_remove", { pocketId, itemId }) : [];
  },
  async pocketReorder(pocketId: number, itemIds: number[]): Promise<void> {
    if (isTauri()) await invoke("pocket_reorder", { pocketId, itemIds });
  },
  async pocketDissolve(pocketId: number, mode: "keep" | "delete"): Promise<number> {
    return isTauri() ? invoke<number>("pocket_dissolve", { pocketId, mode }) : 0;
  },
  async pocketMoveOut(pocketId: number, itemId: number, category: string): Promise<void> {
    if (isTauri()) await invoke("pocket_move_out", { pocketId, itemId, category });
  },
  async pocketMemberIds(): Promise<number[]> {
    return isTauri() ? invoke<number[]>("pocket_member_ids") : [];
  },
  // ---- 备份（加密 / WebDAV）----
  async backupExportEncrypted(password?: string | null, includePackages = true): Promise<{ path: string; encrypted: boolean; bytes: number; packages: number } | null> {
    if (!isTauri()) return null;
    return invoke("backup_export", { password: password ?? null, includePackages });
  },
  async pickBackupFile(): Promise<string | null> {
    return isTauri() ? invoke<string | null>("pick_backup_file") : null;
  },
  async backupProbe(path: string): Promise<{ is_backup: boolean; encrypted: boolean; needs_password: boolean; created_at: number | null; app_version: string | null; packages: number | null; message: string | null }> {
    return isTauri() ? invoke("backup_probe", { path }) : { is_backup: false, encrypted: false, needs_password: false, created_at: null, app_version: null, packages: null, message: null };
  },
  async backupRestoreFrom(path: string, password?: string | null): Promise<unknown | null> {
    return isTauri() ? invoke("backup_restore", { path, password: password ?? null }) : null;
  },
  async webdavStatus(): Promise<{ configured: boolean; settings: { url: string; username: string; folder: string; has_password: boolean } | null }> {
    return isTauri() ? invoke("webdav_status") : { configured: false, settings: null };
  },
  async webdavSave(params: { url: string; username: string; password?: string | null; folder: string; clearPassword?: boolean; test?: boolean }): Promise<string> {
    if (!isTauri()) throw new Error("WebDAV 需要在 ShineKy 桌面客户端中使用");
    return invoke<string>("webdav_save", { url: params.url, username: params.username, password: params.password ?? null, folder: params.folder, clearPassword: params.clearPassword ?? false, test: params.test ?? true });
  },
  async webdavTest(): Promise<string> {
    return isTauri() ? invoke<string>("webdav_test") : "";
  },
  async webdavList(): Promise<{ name: string; is_dir: boolean; size: number; modified: string }[]> {
    return isTauri() ? invoke("webdav_list") : [];
  },
  async webdavUploadBackup(password?: string | null): Promise<{ url: string; bytes: number; sha256: string }> {
    if (!isTauri()) throw new Error("WebDAV 需要在 ShineKy 桌面客户端中使用");
    return invoke("webdav_upload_backup", { password: password ?? null });
  },
  async webdavDownloadRestore(file: string, password?: string | null): Promise<unknown | null> {
    if (!isTauri()) throw new Error("WebDAV 需要在 ShineKy 桌面客户端中使用");
    return invoke("webdav_download_restore", { file, password: password ?? null });
  },
  async webdavDelete(file: string): Promise<void> {
    if (isTauri()) await invoke("webdav_delete", { file });
  },
  desktop: isTauri(),
};
