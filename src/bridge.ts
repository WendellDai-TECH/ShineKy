import { invoke } from "@tauri-apps/api/core";
import type {
  BackupRestoreSummary,
  DetectedBrowser,
  DropImportResult,
  EverythingSearchResponse,
  LauncherItem,
  LauncherKind,
  TerminalShell,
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
export const api = {
  async listItems(): Promise<LauncherItem[]> {
    return isTauri() ? invoke<LauncherItem[]>("list_items") : loadDemo();
  },
  async addItem(
    name: string,
    target: string,
    kind: LauncherKind,
    category = "常用收藏",
  ): Promise<LauncherItem> {
    if (isTauri())
      return invoke<LauncherItem>("add_item", { name, target, kind, category });
    const items = loadDemo();
    const row = {
      id: Date.now(),
      name,
      target,
      category,
      kind,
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
  ): Promise<LauncherItem> {
    if (isTauri())
      return invoke<LauncherItem>("update_item", {
        id,
        name,
        target,
        kind,
        category,
      });
    const items = loadDemo();
    const idx = items.findIndex((x) => x.id === id);
    if (idx < 0) throw new Error("项目已不存在");
    const updated = { ...items[idx], name, target, kind, category };
    items[idx] = updated;
    localStorage.setItem(demoKey, JSON.stringify(items));
    return updated;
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
    const s = await this.settingsGet();
    s[key] = value;
    localStorage.setItem("shineky.settings.v1", JSON.stringify(s));
  },
  desktop: isTauri(),
};
