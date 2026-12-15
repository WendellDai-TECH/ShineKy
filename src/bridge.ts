// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { invoke } from "@tauri-apps/api/core";
import type {
  DialogInfo,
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
  desktop: isTauri(),
};
