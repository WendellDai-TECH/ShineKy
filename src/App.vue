<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow, Window } from "@tauri-apps/api/window";
import { emitTo, listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  Plus,
  Search,
  Settings,
  MoreHorizontal,
  X,
  ChevronLeft,
  ChevronDown,
  LayoutGrid,
  List,
  PanelsTopLeft,
  Folder,
  Files,
  Globe,
  NotebookPen,
  Layers,
  Star,
  Clock3,
  CodeXml,
  PenTool,
  Music2,
  Pin,
  Sun,
  Moon,
  Monitor,
  HelpCircle,
  Minimize2,
  FolderOpen,
  Trash2,
  Command,
  AppWindow,
  Check,
  PanelLeft,
  ArrowUpRight,
  Info,
  Keyboard,
  Shield,
  ExternalLink,
  Copy,
  FileText,
  Package,
  Power,
  ArrowDownAZ,
  Link2,
  Download,
  RefreshCw,
} from "lucide-vue-next";
import { api } from "./bridge";
import type {
  DetectedBrowser,
  EnvVarEntry,
  EverythingItem,
  IconCandidate,
  LauncherItem,
  LobeIconEntry,
  LocalIconItem,
  NetworkProxyConfig,
  TerminalShell,
  UiTheme,
  UpdateCheckResult,
  UpdateProgressEvent,
  UpdateSource,
  WebSearchEngine,
  WithIconsCatalogInfo,
  WithIconsItem,
} from "./types";
import logo from "./assets/logo.png";
const defaultUserCategories = [
  "常用收藏",
  "常用办公",
  "开发工具",
  "设计创作",
  "影音娱乐",
  "文件目录",
];
const defaultWebEngines: WebSearchEngine[] = [
  {
    keyword: "g",
    name: "Google",
    urlTemplate: "https://www.google.com/search?q={query}",
  },
  {
    keyword: "b",
    name: "必应",
    urlTemplate: "https://www.bing.com/search?q={query}",
  },
  {
    keyword: "bd",
    name: "百度",
    urlTemplate: "https://www.baidu.com/s?wd={query}",
  },
  {
    keyword: "gh",
    name: "GitHub",
    urlTemplate: "https://github.com/search?q={query}",
  },
];
const userCategories = ref<string[]>([...defaultUserCategories]);
const categories = computed(() => [...userCategories.value, "最近使用"]);
function iconForCategory(name: string) {
  if (name === "常用收藏") return Star;
  if (name === "常用办公") return AppWindow;
  if (name === "开发工具") return CodeXml;
  if (name === "设计创作") return PenTool;
  if (name === "影音娱乐") return Music2;
  if (name === "文件目录") return Folder;
  if (name === "最近使用") return Clock3;
  return Layers;
}
const desktop = isTauri();
const currentWindow = getCurrentWindow();
const isQuickWindow = desktop && currentWindow.label === "quick_search";
const quickWindow = () => Window.getByLabel("quick_search");
const defaultShortcuts = {
  mainWindow: "Alt+Shift+Space",
  quickSearch: "Alt+Space",
  sources: ["Alt+1", "Alt+2", "Alt+3", "Alt+4"],
  sourceNext: "Ctrl+Tab",
  sourcePrevious: "Ctrl+Shift+Tab",
  expandResults: "F3",
  closeQuick: "Escape",
  openSelected: "Enter",
  moveSelectionUp: "ArrowUp",
  moveSelectionDown: "ArrowDown",
};
type ShortcutAction = Exclude<keyof typeof defaultShortcuts, "sources">;
const items = ref<LauncherItem[]>([]),
  selected = ref(0),
  quickIndex = ref(0),
  search = ref(""),
  panelSearch = ref(""),
  quickSource = ref(0),
  quickExpanded = ref(false),
  screen = ref<"home" | "settings" | "quick">(
    desktop && getCurrentWindow().label === "quick_search" ? "quick" : "home",
  ),
  settingsTab = ref(0),
  sort = ref<"manual" | "name">("manual"),
  collapsed = ref(false),
  layout = ref<"grid" | "list" | "cover">("grid"),
  sidebarSwitchMode = ref<"click" | "hover">("click"),
  openMode = ref<"dblclick" | "click">("dblclick"),
  selectedItemId = ref<number | null>(null),
  launchingItemId = ref<number | null>(null),
  dragOverActive = ref(false),
  dragTargetCategoryIndex = ref<number | null>(null),
  floatingSearch = ref(false),
  closeQuickOnBlur = ref(false),
  quickVisible = ref(false),
  quickShownAt = ref(0),
  shortcuts = ref({ ...defaultShortcuts }),
  shortcutRecording = ref<ShortcutAction | number | null>(null),
  message = ref(""),
  pinned = ref(false),
  catsVisible = ref(true),
  autostart = ref(false),
  startHidden = ref(false),
  doubleCtrl = ref(false),
  doubleAlt = ref(false),
  rememberLastCategory = ref(false),
  hideMainOnLaunch = ref(false),
  dataDirPath = ref(""),
  invalidItems = ref<LauncherItem[] | null>(null),
  newCategoryName = ref(""),
  renamingCategory = ref<string | null>(null),
  renameCategoryInput = ref(""),
  webEngines = ref<WebSearchEngine[]>([...defaultWebEngines]),
  defaultWebEngine = ref("g"),
  newEngineKeyword = ref(""),
  newEngineName = ref(""),
  newEngineUrl = ref(""),
  everythingItems = ref<EverythingItem[]>([]),
  everythingTotal = ref(0),
  everythingAvailable = ref(true),
  everythingLoading = ref(false),
  everythingMessage = ref<string | null>(null),
  terminalShell = ref<TerminalShell>("cmd"),
  terminalKeepOpen = ref(true),
  terminalHistory = ref<string[]>([]),
  proxyConfig = ref<NetworkProxyConfig>({
    mode: "system",
    host: "127.0.0.1",
    port: 7890,
    username: "",
  }),
  proxyTestStatus = ref(""),
  detectedBrowsers = ref<DetectedBrowser[]>([]),
  defaultBrowser = ref("system"),
  envVars = ref<EnvVarEntry[]>([]),
  newEnvKey = ref(""),
  newEnvValue = ref(""),
  contextMenu = ref<{ item: LauncherItem; x: number; y: number } | null>(null);
const removingItem = ref<LauncherItem | null>(null);
const deletingCategory = ref<string | null>(null);
const aboutDialogOpen = ref(false);
const aboutLicenseExpanded = ref(false);
const aboutThirdPartyExpanded = ref(false);
const shortcutsHelpOpen = ref(false);
const shortcutsHelpSections = ref({
  quick: false,
  drag: false,
  menu: false,
});
const moreMenuOpen = ref(false);
const windowWidth = ref(typeof window !== "undefined" ? window.innerWidth : 948);
const showSettingsInTitlebar = computed(() => windowWidth.value > 980);
const showShortcutsInTitlebar = computed(() => windowWidth.value > 1080);
const showAboutInTitlebar = computed(() => windowWidth.value > 1180);
const hasTitlebarOverflow = computed(
  () =>
    !showSettingsInTitlebar.value ||
    !showShortcutsInTitlebar.value ||
    !showAboutInTitlebar.value,
);
function onWindowResize() {
  windowWidth.value = window.innerWidth;
  if (!hasTitlebarOverflow.value) moreMenuOpen.value = false;
}
function openSettingsFromTitlebar() {
  moreMenuOpen.value = false;
  screen.value = "settings";
  settingsTab.value = 0;
}
function openShortcutsHelp() {
  moreMenuOpen.value = false;
  shortcutsHelpOpen.value = true;
}
function openAboutDialog() {
  moreMenuOpen.value = false;
  aboutDialogOpen.value = true;
}
const autoCheckUpdates = ref(true),
  updateSource = ref<UpdateSource>("auto"),
  updateChecking = ref(false),
  updateInfo = ref<UpdateCheckResult | null>(null),
  updateError = ref<string | null>(null),
  updateDialogOpen = ref(false),
  selectedReleaseTag = ref(""),
  updateDownloading = ref(false),
  updateProgress = ref<UpdateProgressEvent | null>(null);
type ReleaseInlineSeg = { kind: "text" | "bold" | "code"; text: string };
type ReleaseBlock =
  | { type: "heading"; level: number; text: string }
  | { type: "list"; items: ReleaseInlineSeg[][] }
  | { type: "table"; headers: string[]; rows: string[][] }
  | { type: "paragraph"; segments: ReleaseInlineSeg[] };
function parseInlineMarkdown(line: string): ReleaseInlineSeg[] {
  const segs: ReleaseInlineSeg[] = [];
  const clean = line.replace(/\[([^\]]+)\]\((https?:\/\/[^)]+)\)/g, "$1");
  const regex = /(`[^`]+`|\*\*[^*]+\*\*)/g;
  let last = 0;
  let match: RegExpExecArray | null;
  while ((match = regex.exec(clean)) !== null) {
    if (match.index > last) {
      segs.push({ kind: "text", text: clean.slice(last, match.index) });
    }
    const token = match[0];
    if (token.startsWith("`")) {
      segs.push({ kind: "code", text: token.slice(1, -1) });
    } else if (token.startsWith("**")) {
      segs.push({ kind: "bold", text: token.slice(2, -2) });
    }
    last = match.index + token.length;
  }
  if (last < clean.length) {
    segs.push({ kind: "text", text: clean.slice(last) });
  }
  return segs.length ? segs : [{ kind: "text", text: clean }];
}
function parseReleaseNotes(raw: string): ReleaseBlock[] {
  const blocks: ReleaseBlock[] = [];
  const lines = raw.replace(/\r\n/g, "\n").split("\n");
  let i = 0;
  while (i < lines.length) {
    const line = lines[i].trim();
    if (!line) {
      i += 1;
      continue;
    }
    const hMatch = /^(#{1,4})\s+(.+)$/.exec(line);
    if (hMatch) {
      blocks.push({
        type: "heading",
        level: hMatch[1].length,
        text: hMatch[2].trim(),
      });
      i += 1;
      continue;
    }
    if (
      line.startsWith("|") &&
      i + 1 < lines.length &&
      /^\|[\s:-]+\|/.test(lines[i + 1].trim())
    ) {
      const splitCells = (row: string) =>
        row
          .trim()
          .replace(/^\|/, "")
          .replace(/\|$/, "")
          .split("|")
          .map((c) => c.trim().replace(/^`|`$/g, ""));
      const headers = splitCells(line);
      i += 2;
      const rows: string[][] = [];
      while (i < lines.length && lines[i].trim().startsWith("|")) {
        rows.push(splitCells(lines[i]));
        i += 1;
      }
      blocks.push({ type: "table", headers, rows });
      continue;
    }
    if (/^[-*+]\s+/.test(line)) {
      const items: ReleaseInlineSeg[][] = [];
      while (i < lines.length && /^[-*+]\s+/.test(lines[i].trim())) {
        items.push(
          parseInlineMarkdown(lines[i].trim().replace(/^[-*+]\s+/, "")),
        );
        i += 1;
      }
      blocks.push({ type: "list", items });
      continue;
    }
    blocks.push({ type: "paragraph", segments: parseInlineMarkdown(line) });
    i += 1;
  }
  return blocks;
}
const activeReleaseEntry = computed(() => {
  const list = updateInfo.value?.releases || [];
  if (!list.length) return null;
  return (
    list.find((r) => r.tag_name === selectedReleaseTag.value) || list[0]
  );
});
const activeReleaseBlocks = computed(() => {
  const body = activeReleaseEntry.value?.body || updateInfo.value?.body || "";
  return parseReleaseNotes(body);
});
function formatReleaseDate(iso: string) {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 10);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
function formatFileSizeMb(bytes: number) {
  return `${(bytes / 1_048_576).toFixed(1)} MB`;
}
async function toggleAutoCheckUpdates() {
  autoCheckUpdates.value = !autoCheckUpdates.value;
  await api.settingsSet(
    "auto_check_updates",
    autoCheckUpdates.value ? "true" : "false",
  );
  toast(
    autoCheckUpdates.value ? "已开启启动时自动检查更新" : "已关闭启动时自动检查更新",
  );
}
async function setUpdateSource(next: UpdateSource, recheck = false) {
  updateSource.value = next;
  await api.settingsSet("update_source", next);
  const label =
    next === "gitee"
      ? "Gitee 国内镜像"
      : next === "github"
        ? "GitHub 官方"
        : "自动择优（Gitee / GitHub）";
  toast(`更新来源已切换为：${label}`);
  if (recheck && desktop) {
    await checkUpdatesNow({ silent: true });
  }
}
async function checkUpdatesNow(options?: {
  openDialog?: boolean;
  silent?: boolean;
}) {
  if (!desktop) {
    if (!options?.silent) toast("在线检查更新需要在 ShineKy 桌面客户端中使用");
    return;
  }
  if (updateChecking.value) return;
  updateChecking.value = true;
  updateError.value = null;
  try {
    const res = await api.checkForUpdates(updateSource.value);
    updateInfo.value = res;
    if (
      !selectedReleaseTag.value ||
      !res.releases.some((r) => r.tag_name === selectedReleaseTag.value)
    ) {
      selectedReleaseTag.value = res.tag_name;
    }
    if (options?.openDialog) {
      updateDialogOpen.value = true;
    } else if (!options?.silent) {
      toast(
        res.has_update
          ? `发现新版本 v${res.latest_version}，可点击查看更新说明`
          : `当前已是最新版本 v${res.current_version}`,
      );
    }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    updateError.value = msg;
    if (!options?.silent) {
      toast(msg);
    }
  } finally {
    updateChecking.value = false;
  }
}
async function openUpdateDialog() {
  moreMenuOpen.value = false;
  updateDialogOpen.value = true;
  if (!updateInfo.value && desktop && !updateChecking.value) {
    await checkUpdatesNow({ silent: true });
  }
}
async function startDownloadAndApplyUpdate() {
  const info = updateInfo.value;
  if (!info || !info.exe_asset) {
    if (info?.html_url) {
      await api.openWebUrl(info.html_url);
    }
    return;
  }
  if (updateDownloading.value) return;
  updateDownloading.value = true;
  updateError.value = null;
  updateProgress.value = {
    stage: "downloading",
    downloaded: 0,
    total: info.exe_asset.size,
    percent: 0,
    message: "正在准备下载新版本…",
  };
  try {
    await api.downloadAndApplyUpdate({
      downloadUrl: info.exe_asset.download_url,
      expectedName: info.exe_asset.name,
      expectedSize: info.exe_asset.size,
      sha256Url: info.sha256_url,
    });
    toast("新版本校验通过，正在重启并完成替换…");
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    updateError.value = msg;
    toast(msg);
    updateDownloading.value = false;
  }
}
function closeTitlebarMenus() {
  closeContextMenu();
  moreMenuOpen.value = false;
}
function splitShortcutKeys(shortcut: string) {
  return shortcutLabel(shortcut)
    .split(" + ")
    .map((part) => part.trim())
    .filter(Boolean);
}
async function copyDiagnosticInfo() {
  const lines = [
    "应用：ShineKy 闪启 v0.1.0（免安装版）",
    "版权：© 2026 Wendell Dai",
    "开源协议：GNU GPL-3.0（https://github.com/WendellDai-TECH/ShineKy/blob/main/LICENSE）",
    `运行环境：${desktop ? "Windows Tauri 2 + WebView2" : "浏览器预览"}`,
    `主题与皮肤：${initialTheme.value} / ${skin.value}（磨砂=${frostedGlass.value ? "开" : "关"}，透明度=${windowOpacity.value}%）`,
    `数据统计：${items.value.length} 个启动项，${userCategories.value.length} 个分类`,
    `数据目录：${dataDirPath.value || "未获取"}`,
    `全局热键：主窗口=${shortcuts.value.mainWindow}，快速搜索=${shortcuts.value.quickSearch}`,
  ];
  try {
    await navigator.clipboard.writeText(lines.join("\n"));
    toast("诊断信息已复制到剪贴板");
  } catch {
    toast("当前环境无法写入剪贴板");
  }
}
function exitShineKy() {
  aboutDialogOpen.value = false;
  if (desktop) void api.exitApp();
  else toast("浏览器预览模式无法退出程序");
}
const draggingItem = ref<LauncherItem | null>(null);
const draggingItemPos = ref({ x: 0, y: 0 });
const draggingItemTargetIndex = ref<number | null>(null);
const draggingItemOverId = ref<number | null>(null);
const draggingItemOverIndex = ref<number | null>(null);
let dragCandidate: { item: LauncherItem; startX: number; startY: number } | null =
  null;
let suppressNextItemClick = false;
let suppressClickTimer = 0;
const reorderingCategory = ref<{
  mode: "sidebar" | "settings";
  fromIndex: number;
  name: string;
} | null>(null);
const reorderingCategoryTargetIndex = ref<number | null>(null);
const reorderingCategoryPos = ref({ x: 0, y: 0 });
let categoryLongPressTimer = 0;
let categoryDragCandidate: {
  mode: "sidebar" | "settings";
  fromIndex: number;
  name: string;
  startX: number;
  startY: number;
} | null = null;
let suppressNextCategoryClick = false;
let suppressCategoryClickTimer = 0;
const settingsPages = [
    "常规",
    "外观",
    "分类",
    "项目",
    "快速搜索",
    "网络搜索",
    "网络",
    "浏览器",
    "环境变量",
    "备份",
  ],
  settingIcons = [
    Settings,
    Sun,
    Layers,
    LayoutGrid,
    Search,
    Globe,
    AppWindow,
    AppWindow,
    Command,
    Clock3,
  ];
const initialTheme = ref<UiTheme>("system"),
  skin = ref("极光蓝"),
  corner = ref(65),
  windowOpacity = ref(100),
  frostedGlass = ref(false),
  gridIconSize = ref(40),
  themeColors: [string, string][] = [
    ["#4365ed", "#22bbcf"],
    ["#8651dc", "#e48bbe"],
    ["#008977", "#72c985"],
    ["#c45524", "#ffb450"],
    ["#526073", "#95aabb"],
  ],
  skinNames = ["极光蓝", "鸢尾紫", "松石绿", "落日橙", "石墨灰"];
const activeItem = computed(() =>
  items.value.filter(
    (x) =>
      (x.category === categories.value[selected.value] ||
        (categories.value[selected.value] === "最近使用" &&
          x.last_launched !== null)) &&
      (!search.value ||
        `${x.name} ${x.target}`
          .toLowerCase()
          .includes(search.value.toLowerCase())),
  ),
);
let toastTimer: number | undefined;
let iconSizeSaveTimer: number | undefined;
let launchAnimTimer: number | undefined;
let hoverCategoryTimer: number | undefined;
let lastLaunchedId: number | null = null;
let lastLaunchedAt = 0;
function toast(s: string) {
  message.value = s;
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => (message.value = ""), 2500);
}
const dropTargetCategoryIndex = computed(() => {
  const maxUser = userCategories.value.length;
  if (
    dragTargetCategoryIndex.value !== null &&
    dragTargetCategoryIndex.value >= 0 &&
    dragTargetCategoryIndex.value < maxUser
  ) {
    return dragTargetCategoryIndex.value;
  }
  return selected.value < maxUser ? selected.value : 0;
});
const dropTargetCategoryName = computed(
  () => categories.value[dropTargetCategoryIndex.value] || categories.value[0],
);
async function reload() {
  try {
    items.value = await api.listItems();
  } catch (e) {
    toast("读取项目失败：" + String(e));
  }
}
async function seedDemo() {
  if (!window.confirm("仅添加示例网址启动项。继续？")) return;
  try {
    await api.addItem(
      "闪启官网",
      "https://dawnlauncher.com/zh-cn/guide",
      "网址",
      "常用收藏",
    );
    await reload();
  } catch (e) {
    notifyError(e);
  }
}
function notifyError(e: unknown) {
  toast(e instanceof Error ? e.message : String(e));
}
const addDialogOpen = ref(false),
  editingItemId = ref<number | null>(null),
  addType = ref<"文件" | "文件夹" | "网址">(desktop ? "文件" : "网址"),
  addName = ref(""),
  addTarget = ref(""),
  itemCategory = ref(defaultUserCategories[0]),
  addCustomIcon = ref<string | null>(null),
  addOriginalIcon = ref<string | null>(null),
  iconCandidates = ref<IconCandidate[]>([]),
  pickedIconCandidates = ref<IconCandidate[]>([]),
  iconCandidatesLoading = ref(false),
  iconGroupFilter = ref("全部"),
  fetchedSiteTitle = ref<string | null>(null),
  fetchingSiteMeta = ref(false),
  badgeText = ref(""),
  badgeColor = ref("#3b82f6"),
  badgeTextManual = ref(false),
  lobePickerOpen = ref(false),
  lobeIconsLoading = ref(false),
  lobeIconsCatalog = ref<LobeIconEntry[]>([]),
  lobeSearch = ref(""),
  lobeStyle = ref<"auto" | "dark" | "transparent">("auto"),
  lobeShowAll = ref(false),
  localIconDirs = ref<string[]>([]),
  localIconPickerOpen = ref(false),
  localIconLoading = ref(false),
  localIconLoadingMore = ref(false),
  localIconItems = ref<LocalIconItem[]>([]),
  localIconTotal = ref(0),
  localIconMatched = ref(0),
  localIconHasMore = ref(false),
  localIconMissingDirs = ref<string[]>([]),
  localIconSources = ref<string[]>([]),
  localIconSourceFilter = ref("全部"),
  localIconSearch = ref(""),
  localIconSelectedPath = ref<string | null>(null),
  withIconsPickerOpen = ref(false),
  withIconsMeta = ref<WithIconsCatalogInfo | null>(null),
  withIconsStyle = ref("dock"),
  withIconsCategory = ref("全部"),
  withIconsSearch = ref(""),
  withIconsMonoMode = ref<"auto" | "dark" | "transparent">("auto"),
  withIconsLoading = ref(false),
  withIconsLoadingMore = ref(false),
  withIconsItems = ref<WithIconsItem[]>([]),
  withIconsTotal = ref(0),
  withIconsMatched = ref(0),
  withIconsHasMore = ref(false),
  withIconsStylePalette = ref(true);
let localIconSearchTimer = 0;
let localIconLoadSeq = 0;
let withIconsSearchTimer = 0;
let withIconsLoadSeq = 0;
const withIconsQuickStyles = [
  "dock",
  "soft3d",
  "clay",
  "liquid",
  "glass",
  "suite",
  "bento",
  "skeuo",
  "kawaii",
  "line",
  "solid",
];
const badgeColorPresets = [
  "#3b82f6",
  "#6366f1",
  "#8b5cf6",
  "#ec4899",
  "#ef4444",
  "#f97316",
  "#eab308",
  "#10b981",
  "#06b6d4",
  "#334155",
];
let iconLoadTimer = 0;
let iconLoadSeq = 0;
const addKinds: ("文件" | "文件夹" | "网址")[] = ["文件", "文件夹", "网址"];
function suggestBadgeText(name: string, target: string) {
  const cleanName = name.trim();
  if (cleanName) {
    const first = Array.from(cleanName)[0] || "";
    return /[a-z]/i.test(first) ? first.toUpperCase() : first;
  }
  try {
    const host = new URL(target.trim()).hostname.replace(/^www\./i, "");
    const ch = Array.from(host)[0] || "";
    return ch ? ch.toUpperCase() : "W";
  } catch {
    return "网";
  }
}
function escapeXml(value: string) {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}
function darkenHexColor(hex: string, factor = 0.76) {
  const clean = hex.replace("#", "").trim();
  if (!/^[0-9a-f]{6}$/i.test(clean)) return "#1e40af";
  const r = Math.max(0, Math.min(255, Math.round(parseInt(clean.slice(0, 2), 16) * factor)));
  const g = Math.max(0, Math.min(255, Math.round(parseInt(clean.slice(2, 4), 16) * factor)));
  const b = Math.max(0, Math.min(255, Math.round(parseInt(clean.slice(4, 6), 16) * factor)));
  return `#${r.toString(16).padStart(2, "0")}${g.toString(16).padStart(2, "0")}${b.toString(16).padStart(2, "0")}`;
}
function generateBadgeIconDataUrl(rawText: string, color: string) {
  const chars = Array.from(rawText.trim()).slice(0, 4);
  const text = chars.join("") || suggestBadgeText(addName.value, addTarget.value);
  const len = Array.from(text).length;
  const fontSize = len <= 1 ? 48 : len === 2 ? 34 : len === 3 ? 25 : 21;
  const darker = darkenHexColor(color, 0.72);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="${color}"/><stop offset="100%" stop-color="${darker}"/></linearGradient></defs><rect x="2" y="2" width="92" height="92" rx="22" fill="url(#g)"/><text x="48" y="50" text-anchor="middle" dominant-baseline="central" fill="#ffffff" font-family="Segoe UI, Microsoft YaHei UI, sans-serif" font-size="${fontSize}" font-weight="700">${escapeXml(text)}</text></svg>`;
  const bytes = new TextEncoder().encode(svg);
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return `data:image/svg+xml;base64,${btoa(bin)}`;
}
const allIconCandidates = computed(() => {
  const merged: IconCandidate[] = [];
  const seen = new Set<string>();
  for (const item of [...pickedIconCandidates.value, ...iconCandidates.value]) {
    if (!seen.has(item.data_url)) {
      seen.add(item.data_url);
      merged.push(item);
    }
  }
  return merged;
});
const iconCandidateGroups = computed(() => {
  const groups: string[] = [];
  for (const item of allIconCandidates.value) {
    if (!groups.includes(item.group)) groups.push(item.group);
  }
  return groups;
});
const filteredIconCandidates = computed(() => {
  if (
    iconGroupFilter.value === "全部" ||
    !iconCandidateGroups.value.includes(iconGroupFilter.value)
  ) {
    return allIconCandidates.value;
  }
  return allIconCandidates.value.filter(
    (c) => c.group === iconGroupFilter.value,
  );
});
const addPreviewIcon = computed(() => {
  if (addCustomIcon.value) return addCustomIcon.value;
  if (addType.value === "文件") {
    return iconCandidates.value[0]?.data_url || addOriginalIcon.value || null;
  }
  return null;
});
function encodeSvgDataUrl(svg: string) {
  const bytes = new TextEncoder().encode(svg);
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return `data:image/svg+xml;base64,${btoa(bin)}`;
}
function buildLobeIconDataUrl(
  entry: LobeIconEntry,
  style: "auto" | "dark" | "transparent" = lobeStyle.value,
) {
  const startIdx = entry.svg.indexOf(">");
  const endIdx = entry.svg.lastIndexOf("</svg>");
  const inner =
    startIdx >= 0 && endIdx > startIdx
      ? entry.svg.slice(startIdx + 1, endIdx)
      : "";
  const fillRule = entry.svg.includes('fill-rule="evenodd"')
    ? ' fill-rule="evenodd"'
    : "";
  if (style === "dark") {
    const innerNormalized = entry.color
      ? inner
      : inner.replace(/currentColor/g, "#ffffff");
    const fillAttr = entry.color ? "" : ' fill="#ffffff"';
    return encodeSvgDataUrl(
      `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><rect x="2" y="2" width="92" height="92" rx="22" fill="#182032"/><g transform="translate(18,18) scale(2.5)"${fillAttr}${fillRule}>${innerNormalized}</g></svg>`,
    );
  }
  if (style === "auto" && !entry.color) {
    const innerNormalized = inner.replace(/currentColor/g, "#182032");
    return encodeSvgDataUrl(
      `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><rect x="2" y="2" width="92" height="92" rx="22" fill="#f3f6fb"/><g transform="translate(18,18) scale(2.5)" fill="#182032"${fillRule}>${innerNormalized}</g></svg>`,
    );
  }
  const monoFill =
    document.body.dataset.theme === "dark" ? "#f8fafc" : "#182032";
  const rawSvg = entry.color
    ? entry.svg
    : entry.svg.replace(/currentColor/g, monoFill);
  return encodeSvgDataUrl(rawSvg);
}
async function toggleLobePicker() {
  lobePickerOpen.value = !lobePickerOpen.value;
  if (!lobePickerOpen.value) return;
  localIconPickerOpen.value = false;
  withIconsPickerOpen.value = false;
  if (!lobeIconsCatalog.value.length && !lobeIconsLoading.value) {
    lobeIconsLoading.value = true;
    try {
      const mod = await import("./assets/lobe-icons.json");
      lobeIconsCatalog.value = (mod.default || mod) as LobeIconEntry[];
    } catch (e) {
      notifyError(e);
    } finally {
      lobeIconsLoading.value = false;
    }
  }
}
const filteredLobeIcons = computed(() => {
  const q = lobeSearch.value.trim().toLowerCase();
  const list = q
    ? lobeIconsCatalog.value.filter(
        (e) =>
          e.id.includes(q) ||
          e.name.toLowerCase().includes(q) ||
          (e.q ? e.q.toLowerCase().includes(q) : false),
      )
    : lobeIconsCatalog.value;
  if (q || lobeShowAll.value) return list;
  return list.slice(0, 48);
});
const totalLobeMatches = computed(() => {
  const q = lobeSearch.value.trim().toLowerCase();
  if (!q) return lobeIconsCatalog.value.length;
  return lobeIconsCatalog.value.filter(
    (e) =>
      e.id.includes(q) ||
      e.name.toLowerCase().includes(q) ||
      (e.q ? e.q.toLowerCase().includes(q) : false),
  ).length;
});
function selectLobeIcon(entry: LobeIconEntry) {
  addCustomIcon.value = buildLobeIconDataUrl(entry, lobeStyle.value);
  localIconSelectedPath.value = null;
  toast(`已选用 Lobe 图标：${entry.name}`);
}
function folderDisplayName(dirPath: string) {
  const clean = dirPath.replace(/[\\/]+$/, "");
  const parts = clean.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] || clean;
}
async function persistLocalIconDirs(next: string[]) {
  localIconDirs.value = next;
  await api.settingsSet("local_icon_dirs", JSON.stringify(next));
}
async function loadLocalIcons(options?: {
  reset?: boolean;
  forceRefresh?: boolean;
}) {
  if (!desktop) return;
  if (!localIconDirs.value.length) {
    localIconItems.value = [];
    localIconTotal.value = 0;
    localIconMatched.value = 0;
    localIconHasMore.value = false;
    localIconMissingDirs.value = [];
    localIconSources.value = [];
    localIconSourceFilter.value = "全部";
    return;
  }
  const reset = options?.reset !== false;
  const offset = reset ? 0 : localIconItems.value.length;
  const seq = ++localIconLoadSeq;
  if (reset) localIconLoading.value = true;
  else localIconLoadingMore.value = true;
  try {
    const page = await api.scanLocalIconDirs(localIconDirs.value, {
      query: localIconSearch.value.trim(),
      sourceFilter: localIconSourceFilter.value,
      offset,
      limit: 48,
      forceRefresh: Boolean(options?.forceRefresh),
    });
    if (seq !== localIconLoadSeq) return;
    localIconTotal.value = page.total;
    localIconMatched.value = page.matched;
    localIconHasMore.value = page.has_more;
    localIconMissingDirs.value = page.missing_dirs;
    localIconSources.value = page.sources;
    if (
      localIconSourceFilter.value !== "全部" &&
      !page.sources.includes(localIconSourceFilter.value)
    ) {
      localIconSourceFilter.value = "全部";
    }
    if (reset) {
      localIconItems.value = page.items;
    } else {
      const seen = new Set(localIconItems.value.map((i) => i.path));
      localIconItems.value = [
        ...localIconItems.value,
        ...page.items.filter((i) => !seen.has(i.path)),
      ];
    }
  } catch (e) {
    if (seq === localIconLoadSeq) notifyError(e);
  } finally {
    if (seq === localIconLoadSeq) {
      localIconLoading.value = false;
      localIconLoadingMore.value = false;
    }
  }
}
async function toggleLocalIconPicker() {
  localIconPickerOpen.value = !localIconPickerOpen.value;
  if (!localIconPickerOpen.value) return;
  lobePickerOpen.value = false;
  withIconsPickerOpen.value = false;
  if (desktop && localIconDirs.value.length) {
    await loadLocalIcons({ reset: true, forceRefresh: false });
  }
}
const withIconsStyleGroups = computed(() => {
  const styles = withIconsMeta.value?.styles || [];
  const map = new Map<string, typeof styles>();
  for (const st of styles) {
    const list = map.get(st.group) || [];
    list.push(st);
    map.set(st.group, list);
  }
  return Array.from(map.entries()).map(([group, items]) => ({ group, items }));
});
const withIconsCurrentStyleLabel = computed(() => {
  const found = withIconsMeta.value?.styles.find(
    (s) => s.name === withIconsStyle.value,
  );
  return found ? `${found.title} · ${found.label_zh}` : withIconsStyle.value;
});
const withIconsQuickStyleList = computed(() => {
  const styles = withIconsMeta.value?.styles || [];
  const byName = new Map(styles.map((s) => [s.name, s]));
  return withIconsQuickStyles
    .map((name) => byName.get(name))
    .filter((s): s is NonNullable<typeof s> => Boolean(s));
});
function buildWithIconDataUrl(
  item: WithIconsItem,
  monoMode: "auto" | "dark" | "transparent" = withIconsMonoMode.value,
) {
  if (item.palette) {
    return encodeSvgDataUrl(item.svg);
  }
  if (monoMode === "dark") {
    const nested = item.svg
      .replace(/currentColor/g, "#ffffff")
      .replace(/<svg\b/, '<svg x="18" y="18" width="60" height="60"')
      .replace(/ width="24" height="24"/, "");
    return encodeSvgDataUrl(
      `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><rect x="2" y="2" width="92" height="92" rx="22" fill="#182032"/>${nested}</svg>`,
    );
  }
  if (monoMode === "auto") {
    const nested = item.svg
      .replace(/currentColor/g, "#182032")
      .replace(/<svg\b/, '<svg x="18" y="18" width="60" height="60"')
      .replace(/ width="24" height="24"/, "");
    return encodeSvgDataUrl(
      `<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96"><rect x="2" y="2" width="92" height="92" rx="22" fill="#f3f6fb"/>${nested}</svg>`,
    );
  }
  const monoFill =
    document.body.dataset.theme === "dark" ? "#f8fafc" : "#182032";
  return encodeSvgDataUrl(item.svg.replace(/currentColor/g, monoFill));
}
async function loadWithIcons(options?: { reset?: boolean }) {
  if (!desktop) return;
  const reset = options?.reset !== false;
  const offset = reset ? 0 : withIconsItems.value.length;
  const seq = ++withIconsLoadSeq;
  if (reset) withIconsLoading.value = true;
  else withIconsLoadingMore.value = true;
  try {
    const page = await api.queryWithicons(withIconsStyle.value, {
      query: withIconsSearch.value.trim(),
      category: withIconsCategory.value,
      offset,
      limit: 48,
    });
    if (seq !== withIconsLoadSeq) return;
    withIconsTotal.value = page.total;
    withIconsMatched.value = page.matched;
    withIconsHasMore.value = page.has_more;
    withIconsStylePalette.value = page.style_palette;
    if (reset) {
      withIconsItems.value = page.items;
    } else {
      const seen = new Set(withIconsItems.value.map((i) => i.name));
      withIconsItems.value = [
        ...withIconsItems.value,
        ...page.items.filter((i) => !seen.has(i.name)),
      ];
    }
  } catch (e) {
    if (seq === withIconsLoadSeq) notifyError(e);
  } finally {
    if (seq === withIconsLoadSeq) {
      withIconsLoading.value = false;
      withIconsLoadingMore.value = false;
    }
  }
}
async function toggleWithIconsPicker() {
  withIconsPickerOpen.value = !withIconsPickerOpen.value;
  if (!withIconsPickerOpen.value) return;
  lobePickerOpen.value = false;
  localIconPickerOpen.value = false;
  if (!desktop) {
    toast("WithIcons 离线全量图标库需要在 ShineKy 桌面客户端中使用");
    return;
  }
  if (!withIconsMeta.value) {
    try {
      withIconsMeta.value = await api.withiconsMeta();
    } catch (e) {
      notifyError(e);
      return;
    }
  }
  await loadWithIcons({ reset: true });
}
function selectWithIcon(item: WithIconsItem) {
  addCustomIcon.value = buildWithIconDataUrl(item, withIconsMonoMode.value);
  localIconSelectedPath.value = null;
  toast(`已选用 WithIcons：${item.name}（${item.style}）`);
}
watch([withIconsSearch, withIconsStyle, withIconsCategory], () => {
  if (!withIconsPickerOpen.value) return;
  window.clearTimeout(withIconsSearchTimer);
  withIconsSearchTimer = window.setTimeout(() => {
    void loadWithIcons({ reset: true });
  }, 120);
});
async function addLocalIconDir() {
  if (!desktop) {
    return toast("选择本地图标库目录需要在 ShineKy 桌面客户端中使用");
  }
  try {
    const picked = await api.chooseFolder();
    if (!picked) return;
    const normalized = picked.trim().replace(/[\\/]+$/, "");
    if (!normalized) return;
    const exists = localIconDirs.value.some(
      (d) => d.trim().replace(/[\\/]+$/, "").toLowerCase() === normalized.toLowerCase(),
    );
    if (exists) {
      toast("该图标目录已在列表中");
      return;
    }
    await persistLocalIconDirs([...localIconDirs.value, normalized]);
    toast(`已添加本地图标目录：${folderDisplayName(normalized)}`);
    await loadLocalIcons({ reset: true, forceRefresh: true });
  } catch (e) {
    notifyError(e);
  }
}
async function removeLocalIconDir(dir: string) {
  const next = localIconDirs.value.filter((d) => d !== dir);
  await persistLocalIconDirs(next);
  localIconSourceFilter.value = "全部";
  toast(`已移除图标目录：${folderDisplayName(dir)}（未删除原文件）`);
  await loadLocalIcons({ reset: true, forceRefresh: true });
}
async function openLocalIconDir(dir: string) {
  try {
    await api.openLocalPath(dir);
  } catch (e) {
    notifyError(e);
  }
}
async function normalizeIconDataUrlForStore(dataUrl: string): Promise<string> {
  if (
    dataUrl.length <= 260_000 ||
    dataUrl.startsWith("data:image/svg+xml") ||
    dataUrl.startsWith("data:image/gif")
  ) {
    return dataUrl;
  }
  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error("图片解码失败"));
      el.src = dataUrl;
    });
    const maxDim = 128;
    const w = img.naturalWidth || maxDim;
    const h = img.naturalHeight || maxDim;
    const scale = Math.min(1, maxDim / w, maxDim / h);
    const dw = Math.max(1, Math.round(w * scale));
    const dh = Math.max(1, Math.round(h * scale));
    const canvas = document.createElement("canvas");
    canvas.width = dw;
    canvas.height = dh;
    const ctx = canvas.getContext("2d");
    if (!ctx) return dataUrl;
    ctx.drawImage(img, 0, 0, dw, dh);
    return canvas.toDataURL("image/png");
  } catch {
    return dataUrl;
  }
}
async function selectLocalIcon(item: LocalIconItem) {
  try {
    const raw = await api.loadLocalIconData(item.path);
    addCustomIcon.value = await normalizeIconDataUrlForStore(raw);
    localIconSelectedPath.value = item.path;
    toast(`已选用本地图标：${item.name}`);
  } catch (e) {
    notifyError(e);
  }
}
watch([localIconSearch, localIconSourceFilter], () => {
  if (!localIconPickerOpen.value) return;
  window.clearTimeout(localIconSearchTimer);
  localIconSearchTimer = window.setTimeout(() => {
    void loadLocalIcons({ reset: true, forceRefresh: false });
  }, 150);
});
watch([screen, settingsTab], ([curScreen, curTab]) => {
  if (
    curScreen === "settings" &&
    curTab === 3 &&
    desktop &&
    localIconDirs.value.length &&
    localIconTotal.value === 0 &&
    !localIconLoading.value
  ) {
    void loadLocalIcons({ reset: true, forceRefresh: false });
  }
});
function resetIconPickerState(existingCustomIcon: string | null = null, existingAutoIcon: string | null = null) {
  addCustomIcon.value = existingCustomIcon;
  addOriginalIcon.value = existingAutoIcon;
  iconCandidates.value = [];
  pickedIconCandidates.value = [];
  iconGroupFilter.value = "全部";
  fetchedSiteTitle.value = null;
  fetchingSiteMeta.value = false;
  badgeTextManual.value = false;
  badgeText.value = suggestBadgeText(addName.value, addTarget.value);
  lobePickerOpen.value = false;
  lobeSearch.value = "";
  lobeShowAll.value = false;
  localIconPickerOpen.value = false;
  localIconSearch.value = "";
  localIconSourceFilter.value = "全部";
  localIconSelectedPath.value = null;
  withIconsPickerOpen.value = false;
  withIconsSearch.value = "";
  withIconsCategory.value = "全部";
}
async function loadIconCandidatesNow() {
  if (!addDialogOpen.value || !desktop) return;
  const kind = addType.value;
  if (kind === "网址") return;
  const target = addTarget.value.trim();
  if (kind === "文件" && !target) {
    iconCandidates.value = [];
    iconCandidatesLoading.value = false;
    return;
  }
  const seq = ++iconLoadSeq;
  iconCandidatesLoading.value = true;
  try {
    const list = await api.listIconCandidates(kind, target);
    if (seq !== iconLoadSeq) return;
    iconCandidates.value = list;
  } catch {
    if (seq === iconLoadSeq) iconCandidates.value = [];
  } finally {
    if (seq === iconLoadSeq) iconCandidatesLoading.value = false;
  }
}
watch([addDialogOpen, addType, addTarget], ([open, kind]) => {
  window.clearTimeout(iconLoadTimer);
  if (!open) return;
  if (!badgeTextManual.value) {
    badgeText.value = suggestBadgeText(addName.value, addTarget.value);
  }
  if (kind === "网址") {
    iconCandidatesLoading.value = false;
    return;
  }
  iconGroupFilter.value = "全部";
  iconLoadTimer = window.setTimeout(() => {
    void loadIconCandidatesNow();
  }, 180);
});
watch(addName, (val) => {
  if (addDialogOpen.value && !badgeTextManual.value) {
    badgeText.value = suggestBadgeText(val, addTarget.value);
  }
});
async function pickCustomIconFile() {
  try {
    const picked = await api.pickCustomIcon();
    if (!picked.length) return;
    pickedIconCandidates.value = [
      ...picked,
      ...pickedIconCandidates.value.filter(
        (old) => !picked.some((p) => p.data_url === old.data_url),
      ),
    ];
    addCustomIcon.value = picked[0].data_url;
    localIconSelectedPath.value = null;
    iconGroupFilter.value = "全部";
    toast(
      picked.length > 1
        ? `已从文件提取 ${picked.length} 个图标，可点击切换`
        : "已选择自定义图标",
    );
  } catch (e) {
    notifyError(e);
  }
}
async function fetchWebsiteInfo() {
  const url = addTarget.value.trim();
  if (
    !url ||
    !(
      url.toLowerCase().startsWith("http://") ||
      url.toLowerCase().startsWith("https://")
    )
  ) {
    return toast("请先输入以 http:// 或 https:// 开头的网址");
  }
  fetchingSiteMeta.value = true;
  fetchedSiteTitle.value = null;
  try {
    const meta = await api.fetchWebsiteMeta(url);
    if (meta.title) {
      fetchedSiteTitle.value = meta.title;
      if (!addName.value.trim()) {
        addName.value = meta.title;
      }
      if (!badgeTextManual.value) {
        badgeText.value = suggestBadgeText(meta.title, url);
      }
    }
    if (meta.favicons.length) {
      iconCandidates.value = meta.favicons;
      if (!addCustomIcon.value) {
        addCustomIcon.value = meta.favicons[0].data_url;
      }
    }
    if (meta.error) {
      toast(meta.error);
    } else if (meta.title && meta.favicons.length) {
      toast("已获取网站标题与 Favicon");
    } else if (meta.title) {
      toast("已获取网站标题（未找到 Favicon，可使用文字图标或默认图标）");
    } else if (meta.favicons.length) {
      toast("已获取网站 Favicon");
    }
  } catch (e) {
    notifyError(e);
  } finally {
    fetchingSiteMeta.value = false;
  }
}
function applyGeneratedBadgeIcon(color?: string) {
  if (color) badgeColor.value = color;
  addCustomIcon.value = generateBadgeIconDataUrl(
    badgeText.value || suggestBadgeText(addName.value, addTarget.value),
    badgeColor.value,
  );
}
function onBadgeTextInput() {
  badgeTextManual.value = true;
  if (addCustomIcon.value?.startsWith("data:image/svg+xml;base64,")) {
    applyGeneratedBadgeIcon();
  }
}
function inferDisplayName(path: string, isFolder: boolean) {
  const normalized = path.replace(/[\\/]+$/, "");
  const segment = normalized.split(/[\\/]/).pop() || normalized;
  if (isFolder) return segment;
  const dot = segment.lastIndexOf(".");
  return dot > 0 ? segment.slice(0, dot) : segment;
}
async function add() {
  editingItemId.value = null;
  addName.value = "";
  addTarget.value = "";
  itemCategory.value =
    selected.value < userCategories.value.length
      ? userCategories.value[selected.value]
      : userCategories.value[0];
  addType.value = desktop ? "文件" : "网址";
  resetIconPickerState(null, null);
  addDialogOpen.value = true;
}
function editItem(x: LauncherItem) {
  closeContextMenu();
  editingItemId.value = x.id;
  addType.value = x.kind === "文件夹" || x.kind === "网址" ? x.kind : "文件";
  addName.value = x.name;
  addTarget.value = x.target;
  itemCategory.value = userCategories.value.includes(x.category)
    ? x.category
    : userCategories.value[0];
  resetIconPickerState(x.custom_icon || null, x.icon || null);
  addDialogOpen.value = true;
}
async function addBrowse() {
  if (addType.value === "网址") return;
  const p =
    addType.value === "文件夹"
      ? await api.chooseFolder()
      : await api.chooseTarget("file");
  if (p) {
    addTarget.value = p;
    if (!addName.value.trim()) {
      addName.value = inferDisplayName(p, addType.value === "文件夹");
    }
  }
}
function closeAdd() {
  editingItemId.value = null;
  addType.value = desktop ? "文件" : "网址";
  addDialogOpen.value = false;
}
async function saveItem() {
  const name = addName.value.trim(),
    target = addTarget.value.trim();
  if (!name) return toast("请填写项目名称");
  if (!target) return toast("请选择文件、文件夹或填写网址");
  if (
    addType.value === "网址" &&
    !(
      target.toLowerCase().startsWith("http://") ||
      target.toLowerCase().startsWith("https://")
    )
  )
    return toast("网址需以 http:// 或 https:// 开头");
  try {
    if (editingItemId.value !== null) {
      await api.updateItem(
        editingItemId.value,
        name,
        target,
        addType.value,
        itemCategory.value,
        addCustomIcon.value ?? "",
      );
      toast("项目已更新");
    } else {
      await api.addItem(
        name,
        target,
        addType.value,
        itemCategory.value,
        addCustomIcon.value,
      );
      toast("项目已添加");
    }
    await reload();
    editingItemId.value = null;
    addType.value = desktop ? "文件" : "网址";
    resetIconPickerState(null, null);
    addDialogOpen.value = false;
  } catch (e) {
    notifyError(e);
  }
}
function openItemContextMenu(x: LauncherItem, event: MouseEvent) {
  moreMenuOpen.value = false;
  selectedItemId.value = x.id;
  const menuWidth = 204;
  const menuHeight = x.kind === "文件" ? 364 : x.kind === "文件夹" ? 298 : 244;
  const menuX = Math.min(
    event.clientX,
    Math.max(8, window.innerWidth - menuWidth - 10),
  );
  const menuY = Math.min(
    event.clientY,
    Math.max(8, window.innerHeight - menuHeight - 10),
  );
  contextMenu.value = { item: x, x: menuX, y: menuY };
}
function closeContextMenu() {
  contextMenu.value = null;
}
async function runItemAsAdmin(x: LauncherItem) {
  closeContextMenu();
  try {
    await api.runAsAdmin(x.target);
  } catch (e) {
    notifyError(e);
  }
}
async function openItemWithDialog(x: LauncherItem) {
  closeContextMenu();
  try {
    await api.openWithDialog(x.target);
  } catch (e) {
    notifyError(e);
  }
}
async function openItemExplorerMenu(x: LauncherItem) {
  closeContextMenu();
  try {
    await api.showExplorerContextMenu(x.target);
  } catch (e) {
    notifyError(e);
  }
}
async function createItemDesktopShortcut(x: LauncherItem) {
  closeContextMenu();
  try {
    const created = await api.createDesktopShortcut(x.name, x.target, x.kind);
    const shortName = created.split(/[\\/]/).pop() || created;
    toast(`已在桌面创建快捷方式：${shortName}`);
  } catch (e) {
    notifyError(e);
  }
}
async function sortCurrentCategoryByName() {
  closeContextMenu();
  if (categories.value[selected.value] === "最近使用") {
    sort.value = "name";
    toast("已按名称排序");
    return;
  }
  const cat = categories.value[selected.value];
  const catItems = items.value
    .filter((item) => item.category === cat)
    .sort((a, b) => a.name.localeCompare(b.name, "zh-CN"));
  sort.value = "manual";
  if (catItems.length > 1) {
    try {
      await api.reorderItems(catItems.map((i) => i.id));
      await reload();
    } catch (e) {
      notifyError(e);
      return;
    }
  }
  toast(`已将「${cat}」按名称排序`);
}
async function revealItemLocation(x: LauncherItem) {
  closeContextMenu();
  try {
    await api.revealInExplorer(x.target);
  } catch (e) {
    notifyError(e);
  }
}
async function copyItemTarget(x: LauncherItem) {
  closeContextMenu();
  try {
    await navigator.clipboard.writeText(x.target);
    toast(x.kind === "网址" ? "网址已复制" : "路径已复制");
  } catch {
    toast("当前环境无法写入剪贴板");
  }
}
function remove(x: LauncherItem) {
  removingItem.value = x;
}
function cancelRemoveItem() {
  removingItem.value = null;
}
async function confirmRemoveItem() {
  const target = removingItem.value;
  if (!target) return;
  try {
    await api.removeItem(target.id);
    removingItem.value = null;
    if (selectedItemId.value === target.id) selectedItemId.value = null;
    await reload();
    toast(`已移除启动项「${target.name}」（原文件未删除）`);
  } catch (e) {
    notifyError(e);
  }
}
function hitTestUserCategoryIndex(clientX: number, clientY: number): number | null {
  const buttons = document.querySelectorAll<HTMLElement>(
    ".sidebar button.category[data-category-index]",
  );
  for (const button of buttons) {
    const rect = button.getBoundingClientRect();
    if (
      clientX >= rect.left &&
      clientX <= rect.right &&
      clientY >= rect.top &&
      clientY <= rect.bottom
    ) {
      const idx = Number(button.dataset.categoryIndex);
      if (Number.isInteger(idx) && idx >= 0 && idx < userCategories.value.length) {
        return idx;
      }
    }
  }
  return null;
}
function hitTestItemTile(
  clientX: number,
  clientY: number,
): { id: number; index: number } | null {
  if (categories.value[selected.value] === "最近使用") return null;
  const tiles = document.querySelectorAll<HTMLElement>(
    ".item-grid button.item-tile[data-item-id]",
  );
  for (let i = 0; i < tiles.length; i += 1) {
    const rect = tiles[i].getBoundingClientRect();
    if (
      clientX >= rect.left &&
      clientX <= rect.right &&
      clientY >= rect.top &&
      clientY <= rect.bottom
    ) {
      const id = Number(tiles[i].dataset.itemId);
      if (Number.isFinite(id)) return { id, index: i };
    }
  }
  return null;
}
async function reorderItemInCurrentCategory(
  movingItem: LauncherItem,
  targetItemId: number,
) {
  if (movingItem.id === targetItemId) return;
  if (categories.value[selected.value] === "最近使用") return;
  const currentList = [...sortedItems.value];
  const fromIndex = currentList.findIndex((item) => item.id === movingItem.id);
  const toIndex = currentList.findIndex((item) => item.id === targetItemId);
  if (fromIndex < 0 || toIndex < 0 || fromIndex === toIndex) return;
  const [moved] = currentList.splice(fromIndex, 1);
  currentList.splice(toIndex, 0, moved);
  const orderedIds = currentList.map((item) => item.id);
  const remainingInCategory = items.value
    .filter(
      (item) =>
        item.category === movingItem.category && !orderedIds.includes(item.id),
    )
    .map((item) => item.id);
  const finalIds = [...orderedIds, ...remainingInCategory];
  if (sort.value !== "manual") sort.value = "manual";
  try {
    await api.reorderItems(finalIds);
    await reload();
    toast(`已调整「${movingItem.name}」的顺序`);
  } catch (e) {
    notifyError(e);
  }
}
const draggingItemSourceIndex = computed(() => {
  if (!draggingItem.value) return -1;
  return sortedItems.value.findIndex((x) => x.id === draggingItem.value?.id);
});
const draggingItemOverName = computed(() => {
  if (draggingItemOverId.value === null) return "";
  return (
    sortedItems.value.find((x) => x.id === draggingItemOverId.value)?.name || ""
  );
});
async function moveItemToCategory(item: LauncherItem, targetCategory: string) {
  if (!targetCategory || targetCategory === item.category) return;
  try {
    await api.updateItem(
      item.id,
      item.name,
      item.target,
      item.kind,
      targetCategory,
    );
    await reload();
    toast(`已将「${item.name}」移动到「${targetCategory}」`);
  } catch (e) {
    notifyError(e);
  }
}
function cleanupItemDragListeners() {
  window.removeEventListener("pointermove", onItemPointerMove);
  window.removeEventListener("pointerup", onItemPointerUp);
  window.removeEventListener("pointercancel", onItemPointerCancel);
}
function onItemPointerDown(x: LauncherItem, event: PointerEvent) {
  if (event.button !== 0) return;
  if (isQuickWindow || screen.value !== "home") return;
  dragCandidate = {
    item: x,
    startX: event.clientX,
    startY: event.clientY,
  };
  window.addEventListener("pointermove", onItemPointerMove);
  window.addEventListener("pointerup", onItemPointerUp);
  window.addEventListener("pointercancel", onItemPointerCancel);
}
function onItemPointerMove(event: PointerEvent) {
  if (!dragCandidate) return;
  if (!draggingItem.value) {
    const dist = Math.hypot(
      event.clientX - dragCandidate.startX,
      event.clientY - dragCandidate.startY,
    );
    if (dist < 6) return;
    draggingItem.value = dragCandidate.item;
  }
  draggingItemPos.value = { x: event.clientX, y: event.clientY };
  const catIdx = hitTestUserCategoryIndex(
    event.clientX,
    event.clientY,
  );
  draggingItemTargetIndex.value = catIdx;
  if (catIdx !== null) {
    draggingItemOverId.value = null;
    draggingItemOverIndex.value = null;
  } else {
    const tileHit = hitTestItemTile(event.clientX, event.clientY);
    draggingItemOverId.value = tileHit ? tileHit.id : null;
    draggingItemOverIndex.value = tileHit ? tileHit.index : null;
  }
}
function onItemPointerUp(event: PointerEvent) {
  cleanupItemDragListeners();
  const active = draggingItem.value;
  const targetIdx = active
    ? hitTestUserCategoryIndex(event.clientX, event.clientY)
    : null;
  const tileHit =
    active && targetIdx === null
      ? hitTestItemTile(event.clientX, event.clientY)
      : null;
  dragCandidate = null;
  draggingItem.value = null;
  draggingItemTargetIndex.value = null;
  draggingItemOverId.value = null;
  draggingItemOverIndex.value = null;
  if (active) {
    suppressNextItemClick = true;
    window.clearTimeout(suppressClickTimer);
    suppressClickTimer = window.setTimeout(() => {
      suppressNextItemClick = false;
    }, 100);
    if (targetIdx !== null) {
      const targetCategory = userCategories.value[targetIdx];
      if (targetCategory && targetCategory !== active.category) {
        void moveItemToCategory(active, targetCategory);
      }
    } else if (tileHit && tileHit.id !== active.id) {
      void reorderItemInCurrentCategory(active, tileHit.id);
    }
  }
}
function onItemPointerCancel() {
  cleanupItemDragListeners();
  dragCandidate = null;
  draggingItem.value = null;
  draggingItemTargetIndex.value = null;
  draggingItemOverId.value = null;
  draggingItemOverIndex.value = null;
}
function open(x: LauncherItem) {
  triggerLaunch(x);
}
function onItemClick(x: LauncherItem) {
  if (suppressNextItemClick) return;
  selectedItemId.value = x.id;
  if (openMode.value === "click") triggerLaunch(x);
}
function onItemDoubleClick(x: LauncherItem) {
  if (suppressNextItemClick) return;
  selectedItemId.value = x.id;
  triggerLaunch(x);
}
function triggerLaunch(x: LauncherItem) {
  const now = Date.now();
  if (lastLaunchedId === x.id && now - lastLaunchedAt < 450) return;
  lastLaunchedId = x.id;
  lastLaunchedAt = now;
  launchingItemId.value = null;
  window.clearTimeout(launchAnimTimer);
  window.requestAnimationFrame(() => {
    launchingItemId.value = x.id;
    launchAnimTimer = window.setTimeout(() => {
      if (launchingItemId.value === x.id) launchingItemId.value = null;
    }, 520);
  });
  void launch(x);
}
async function launch(x: LauncherItem) {
  try {
    await api.launchItem(x.id);
    if (screen.value === "quick") {
      hideQuick();
    } else {
      screen.value = "home";
      if (hideMainOnLaunch.value && desktop) {
        void currentWindow.hide().catch(() => {});
      }
    }
  } catch (e) {
    notifyError(e);
  }
}
function selectCategory(index: number) {
  if (suppressNextCategoryClick) return;
  selected.value = index;
  if (rememberLastCategory.value) {
    void api.settingsSet(
      "last_category",
      categories.value[index] || "常用收藏",
    );
  }
}
async function reorderUserCategory(fromIndex: number, toIndex: number) {
  if (
    fromIndex === toIndex ||
    fromIndex < 0 ||
    toIndex < 0 ||
    fromIndex >= userCategories.value.length ||
    toIndex >= userCategories.value.length
  ) {
    return;
  }
  const activeCategoryName = categories.value[selected.value];
  const next = [...userCategories.value];
  const [moved] = next.splice(fromIndex, 1);
  next.splice(toIndex, 0, moved);
  userCategories.value = next;
  const updatedSelected = categories.value.indexOf(activeCategoryName);
  if (updatedSelected >= 0) selected.value = updatedSelected;
  await saveUserCategories();
  toast(`已调整分类「${moved}」的顺序`);
}
function hitTestReorderCategoryIndex(
  mode: "sidebar" | "settings",
  clientX: number,
  clientY: number,
): number | null {
  const selector =
    mode === "sidebar"
      ? ".sidebar button.category[data-category-index]"
      : ".setting-row[data-settings-category-index]";
  const attr = mode === "sidebar" ? "categoryIndex" : "settingsCategoryIndex";
  const elements = Array.from(document.querySelectorAll<HTMLElement>(selector));
  if (!elements.length) return null;
  for (const el of elements) {
    const rect = el.getBoundingClientRect();
    if (
      clientX >= rect.left - 24 &&
      clientX <= rect.right + 24 &&
      clientY >= rect.top &&
      clientY <= rect.bottom
    ) {
      const idx = Number(el.dataset[attr]);
      if (Number.isInteger(idx) && idx >= 0 && idx < userCategories.value.length) {
        return idx;
      }
    }
  }
  const firstRect = elements[0].getBoundingClientRect();
  const lastRect = elements[elements.length - 1].getBoundingClientRect();
  if (clientX >= firstRect.left - 40 && clientX <= firstRect.right + 40) {
    if (clientY < firstRect.top) return 0;
    if (clientY > lastRect.bottom) return userCategories.value.length - 1;
  }
  return null;
}
function cleanupCategoryReorderListeners() {
  window.clearTimeout(categoryLongPressTimer);
  window.removeEventListener("pointermove", onCategoryReorderPointerMove);
  window.removeEventListener("pointerup", onCategoryReorderPointerUp);
  window.removeEventListener("pointercancel", onCategoryReorderCancel);
}
function onSidebarCategoryPointerDown(index: number, event: PointerEvent) {
  if (event.button !== 0 || index >= userCategories.value.length) return;
  const name = userCategories.value[index];
  if (!name) return;
  cleanupCategoryReorderListeners();
  categoryDragCandidate = {
    mode: "sidebar",
    fromIndex: index,
    name,
    startX: event.clientX,
    startY: event.clientY,
  };
  categoryLongPressTimer = window.setTimeout(() => {
    if (!categoryDragCandidate || categoryDragCandidate.mode !== "sidebar") return;
    reorderingCategory.value = {
      mode: "sidebar",
      fromIndex: categoryDragCandidate.fromIndex,
      name: categoryDragCandidate.name,
    };
    reorderingCategoryTargetIndex.value = categoryDragCandidate.fromIndex;
    reorderingCategoryPos.value = {
      x: categoryDragCandidate.startX,
      y: categoryDragCandidate.startY,
    };
  }, 260);
  window.addEventListener("pointermove", onCategoryReorderPointerMove);
  window.addEventListener("pointerup", onCategoryReorderPointerUp);
  window.addEventListener("pointercancel", onCategoryReorderCancel);
}
function onSettingsCategoryPointerDown(index: number, event: PointerEvent) {
  if (event.button !== 0 || index >= userCategories.value.length) return;
  const target = event.target as HTMLElement | null;
  if (target?.closest("button, input")) return;
  const name = userCategories.value[index];
  if (!name || renamingCategory.value === name) return;
  cleanupCategoryReorderListeners();
  categoryDragCandidate = {
    mode: "settings",
    fromIndex: index,
    name,
    startX: event.clientX,
    startY: event.clientY,
  };
  window.addEventListener("pointermove", onCategoryReorderPointerMove);
  window.addEventListener("pointerup", onCategoryReorderPointerUp);
  window.addEventListener("pointercancel", onCategoryReorderCancel);
}
function onCategoryReorderPointerMove(event: PointerEvent) {
  if (!categoryDragCandidate) return;
  if (!reorderingCategory.value) {
    const dist = Math.hypot(
      event.clientX - categoryDragCandidate.startX,
      event.clientY - categoryDragCandidate.startY,
    );
    if (categoryDragCandidate.mode === "sidebar") {
      if (dist > 8) {
        cleanupCategoryReorderListeners();
        categoryDragCandidate = null;
      }
      return;
    }
    if (dist < 5) return;
    reorderingCategory.value = {
      mode: "settings",
      fromIndex: categoryDragCandidate.fromIndex,
      name: categoryDragCandidate.name,
    };
  }
  reorderingCategoryPos.value = { x: event.clientX, y: event.clientY };
  reorderingCategoryTargetIndex.value = hitTestReorderCategoryIndex(
    reorderingCategory.value.mode,
    event.clientX,
    event.clientY,
  );
}
function onCategoryReorderPointerUp(event: PointerEvent) {
  cleanupCategoryReorderListeners();
  const active = reorderingCategory.value;
  const targetIdx = active
    ? hitTestReorderCategoryIndex(active.mode, event.clientX, event.clientY)
    : null;
  categoryDragCandidate = null;
  reorderingCategory.value = null;
  reorderingCategoryTargetIndex.value = null;
  if (active) {
    suppressNextCategoryClick = true;
    window.clearTimeout(suppressCategoryClickTimer);
    suppressCategoryClickTimer = window.setTimeout(() => {
      suppressNextCategoryClick = false;
    }, 100);
    if (targetIdx !== null && targetIdx !== active.fromIndex) {
      void reorderUserCategory(active.fromIndex, targetIdx);
    }
  }
}
function onCategoryReorderCancel() {
  cleanupCategoryReorderListeners();
  categoryDragCandidate = null;
  reorderingCategory.value = null;
  reorderingCategoryTargetIndex.value = null;
}
async function toggleAutostart() {
  try {
    autostart.value = await api.setAutostart(!autostart.value);
    toast(autostart.value ? "已开启开机启动" : "已关闭开机启动");
  } catch (e) {
    notifyError(e);
  }
}
function toggleStartHidden() {
  startHidden.value = !startHidden.value;
  void api.settingsSet("start_hidden", String(startHidden.value));
}
function toggleDoubleCtrl() {
  doubleCtrl.value = !doubleCtrl.value;
  void api.settingsSet("double_ctrl", String(doubleCtrl.value));
}
function toggleDoubleAlt() {
  doubleAlt.value = !doubleAlt.value;
  void api.settingsSet("double_alt", String(doubleAlt.value));
}
function toggleRememberLastCategory() {
  rememberLastCategory.value = !rememberLastCategory.value;
  void api.settingsSet(
    "remember_last_category",
    String(rememberLastCategory.value),
  );
  if (rememberLastCategory.value) {
    void api.settingsSet(
      "last_category",
      categories.value[selected.value] || "常用收藏",
    );
  }
}
function toggleHideMainOnLaunch() {
  hideMainOnLaunch.value = !hideMainOnLaunch.value;
  void api.settingsSet("hide_main_on_launch", String(hideMainOnLaunch.value));
}
async function saveUserCategories() {
  await api.settingsSet("categories", JSON.stringify(userCategories.value));
}
async function addCategory() {
  const name = newCategoryName.value.trim();
  if (!name || name.length > 40) return toast("请输入 1–40 字的分类名称");
  if (name === "最近使用" || userCategories.value.includes(name)) {
    return toast("该分类已存在");
  }
  userCategories.value = [...userCategories.value, name];
  newCategoryName.value = "";
  await saveUserCategories();
  toast(`已新建分类「${name}」`);
}
function startRenameCategory(name: string) {
  renamingCategory.value = name;
  renameCategoryInput.value = name;
}
async function confirmRenameCategory(oldName: string) {
  const next = renameCategoryInput.value.trim();
  if (!next || next.length > 40) return toast("请输入 1–40 字的分类名称");
  if (next === oldName) {
    renamingCategory.value = null;
    return;
  }
  if (next === "最近使用" || userCategories.value.includes(next)) {
    return toast("该分类名称已存在");
  }
  try {
    await api.renameCategory(oldName, next);
    userCategories.value = userCategories.value.map((c) =>
      c === oldName ? next : c,
    );
    await saveUserCategories();
    await reload();
    renamingCategory.value = null;
    toast(`已重命名为「${next}」`);
  } catch (e) {
    notifyError(e);
  }
}
async function deleteCategory(name: string) {
  if (name === "常用收藏") return toast("内置分类「常用收藏」不可删除");
  deletingCategory.value = name;
}
function cancelDeleteCategory() {
  deletingCategory.value = null;
}
async function confirmDeleteCategory() {
  const name = deletingCategory.value;
  if (!name) return;
  try {
    await api.reassignCategory(name, "常用收藏");
    userCategories.value = userCategories.value.filter((c) => c !== name);
    deletingCategory.value = null;
    if (selected.value >= categories.value.length) selected.value = 0;
    await saveUserCategories();
    await reload();
    toast(`已删除分类「${name}」，原项目已归入「常用收藏」`);
  } catch (e) {
    notifyError(e);
  }
}
async function runInvalidItemCheck() {
  try {
    invalidItems.value = await api.checkInvalidItems();
    if (!invalidItems.value.length) {
      toast("检查完成，所有本地启动项均有效");
    } else {
      toast(`发现 ${invalidItems.value.length} 个目标路径不存在的启动项`);
    }
  } catch (e) {
    notifyError(e);
  }
}
async function saveWebEngines() {
  await api.settingsSet("web_engines", JSON.stringify(webEngines.value));
  await api.settingsSet("default_web_engine", defaultWebEngine.value);
}
async function addWebEngine() {
  const keyword = newEngineKeyword.value.trim().toLowerCase();
  const name = newEngineName.value.trim();
  const urlTemplate = newEngineUrl.value.trim();
  if (!keyword || !/^[a-z0-9_-]{1,16}$/i.test(keyword)) {
    return toast("关键词请使用 1–16 位字母或数字");
  }
  if (!name) return toast("请填写搜索引擎名称");
  if (
    !(
      urlTemplate.startsWith("http://") || urlTemplate.startsWith("https://")
    ) ||
    !urlTemplate.includes("{query}")
  ) {
    return toast("搜索地址需以 http(s):// 开头并包含 {query}");
  }
  if (webEngines.value.some((e) => e.keyword === keyword)) {
    return toast("该触发关键词已存在");
  }
  webEngines.value = [...webEngines.value, { keyword, name, urlTemplate }];
  newEngineKeyword.value = "";
  newEngineName.value = "";
  newEngineUrl.value = "";
  await saveWebEngines();
  toast(`已添加搜索源「${name}」`);
}
async function removeWebEngine(keyword: string) {
  if (webEngines.value.length <= 1) return toast("至少保留一个搜索源");
  webEngines.value = webEngines.value.filter((e) => e.keyword !== keyword);
  if (defaultWebEngine.value === keyword) {
    defaultWebEngine.value = webEngines.value[0].keyword;
  }
  await saveWebEngines();
  toast("已移除搜索源");
}
async function setDefaultWebEngine(keyword: string) {
  defaultWebEngine.value = keyword;
  await saveWebEngines();
}
async function saveProxyConfig() {
  proxyConfig.value = {
    ...proxyConfig.value,
    port: Math.min(
      65535,
      Math.max(0, Math.round(Number(proxyConfig.value.port) || 0)),
    ),
  };
  await api.settingsSet("network_proxy", JSON.stringify(proxyConfig.value));
}
async function runProxyTest() {
  proxyTestStatus.value = "测试中…";
  try {
    await saveProxyConfig();
    proxyTestStatus.value = await api.testProxyConnection(
      proxyConfig.value.mode,
      proxyConfig.value.host,
      proxyConfig.value.port,
    );
  } catch (e) {
    proxyTestStatus.value = e instanceof Error ? e.message : String(e);
  }
}
async function setDefaultBrowser(path: string) {
  defaultBrowser.value = path;
  await api.settingsSet("default_browser", path);
  toast("已保存默认浏览器设置");
}
async function pickCustomBrowser() {
  const picked = await api.chooseTarget("file");
  if (!picked) return;
  if (!picked.toLowerCase().endsWith(".exe")) {
    return toast("请选择浏览器的 .exe 可执行文件");
  }
  await setDefaultBrowser(picked);
}
async function saveEnvVars() {
  await api.settingsSet("env_vars", JSON.stringify(envVars.value));
  await reload();
}
async function addEnvVar() {
  const key = newEnvKey.value.trim().toUpperCase();
  const value = newEnvValue.value.trim();
  if (!/^[A-Z_][A-Z0-9_]{0,31}$/.test(key)) {
    return toast("变量名请使用字母、数字或下划线，且不以数字开头");
  }
  if (!value) return toast("请填写环境变量值或选择目录");
  const next = envVars.value.filter((item) => item.key !== key);
  next.push({ key, value });
  envVars.value = next;
  newEnvKey.value = "";
  newEnvValue.value = "";
  await saveEnvVars();
  toast(`已保存变量 %${key}%`);
}
async function pickEnvFolder() {
  const p = await api.chooseFolder();
  if (p) newEnvValue.value = p;
}
async function removeEnvVar(key: string) {
  envVars.value = envVars.value.filter((item) => item.key !== key);
  await saveEnvVars();
  toast(`已移除变量 %${key}%`);
}
async function openDataDirectory() {
  try {
    await api.openDataDir();
  } catch (e) {
    notifyError(e);
  }
}
async function exportBackupFile() {
  try {
    const saved = await api.backupExport();
    if (saved) toast(`备份已保存到 ${saved}`);
  } catch (e) {
    notifyError(e);
  }
}
async function restoreBackupFile() {
  try {
    const summary = await api.backupRestore();
    if (!summary) return;
    await reload();
    await syncSettings();
    toast(
      `恢复完成：导入 ${summary.restored_items} 项（跳过 ${summary.skipped_items} 项），已自动备份当前数据`,
    );
  } catch (e) {
    notifyError(e);
  }
}
const webSearchCandidates = computed(() => {
  const raw = panelSearch.value.trim();
  const prefixMatch = raw.match(/^:?([a-z0-9_-]+)\s+(.+)$/i);
  const matchedEngine = prefixMatch
    ? webEngines.value.find(
        (e) => e.keyword.toLowerCase() === prefixMatch[1].toLowerCase(),
      )
    : undefined;
  const query = matchedEngine && prefixMatch ? prefixMatch[2].trim() : raw;
  const ordered = matchedEngine
    ? [
        matchedEngine,
        ...webEngines.value.filter((e) => e.keyword !== matchedEngine.keyword),
      ]
    : [
        ...webEngines.value.filter((e) => e.keyword === defaultWebEngine.value),
        ...webEngines.value.filter((e) => e.keyword !== defaultWebEngine.value),
      ];
  return ordered.map((engine) => ({
    ...engine,
    query,
    url: query
      ? engine.urlTemplate.replace("{query}", encodeURIComponent(query))
      : "",
  }));
});
async function runWebSearch(candidate: {
  name: string;
  query: string;
  url: string;
}) {
  if (!candidate.query || !candidate.url) {
    return toast("请先输入网络搜索关键词");
  }
  try {
    await api.openWebUrl(candidate.url);
    hideQuick();
  } catch (e) {
    notifyError(e);
  }
}
function setQuickType(kind: "全部" | "文件" | "文件夹") {
  const q = panelSearch.value.replace(/^\/(all|fo|f)\s*/i, "").trim();
  panelSearch.value =
    kind === "全部" ? `/all ${q}` : kind === "文件夹" ? `/fo ${q}` : `/f ${q}`;
  quickIndex.value = 0;
}
let everythingTimer = 0;
let everythingReqSeq = 0;
async function queryEverythingNow(raw: string) {
  const seq = ++everythingReqSeq;
  const stripped = raw.replace(/^\/(all|fo|f)(?:\s+|$)/i, "").trim();
  if (stripped) everythingLoading.value = true;
  try {
    const res = await api.searchEverything(raw, 100);
    if (seq !== everythingReqSeq) return;
    everythingAvailable.value = res.available;
    everythingTotal.value = res.total;
    everythingItems.value = res.items;
    everythingMessage.value = res.message;
  } catch (e) {
    if (seq !== everythingReqSeq) return;
    everythingAvailable.value = false;
    everythingTotal.value = 0;
    everythingItems.value = [];
    everythingMessage.value = e instanceof Error ? e.message : String(e);
  } finally {
    if (seq === everythingReqSeq) everythingLoading.value = false;
  }
}
watch([quickSource, panelSearch], ([src, raw]) => {
  quickIndex.value = 0;
  if (desktop) {
    void invoke("set_quick_search_source", { source: src }).catch(() => {});
  }
  window.clearTimeout(everythingTimer);
  if (src !== 2) return;
  const stripped = raw.replace(/^\/(all|fo|f)(?:\s+|$)/i, "").trim();
  if (!stripped) {
    everythingLoading.value = false;
    everythingItems.value = [];
    everythingTotal.value = 0;
    void queryEverythingNow("");
    return;
  }
  everythingLoading.value = true;
  everythingTimer = window.setTimeout(() => {
    void queryEverythingNow(raw);
  }, 120);
});
function everythingIconKind(item: EverythingItem) {
  if (item.is_folder) return "文件夹";
  const ext = item.name.split(".").pop()?.toLowerCase() || "";
  if (["exe", "lnk", "msi", "bat", "cmd", "ps1"].includes(ext)) return "应用";
  if (["png", "jpg", "jpeg", "gif", "svg", "webp", "ico"].includes(ext))
    return "图片";
  return "文件";
}
async function openEverythingItem(item: EverythingItem) {
  try {
    await api.openLocalPath(item.full_path);
    hideQuick();
  } catch (e) {
    notifyError(e);
  }
}
async function revealEverythingItem(item: EverythingItem) {
  try {
    await api.revealInExplorer(item.full_path);
  } catch (e) {
    notifyError(e);
  }
}
const terminalCandidates = computed(() => {
  const trimmed = panelSearch.value.trim();
  const list: { command: string; isCurrent: boolean }[] = [];
  if (trimmed) {
    list.push({ command: trimmed, isCurrent: true });
  }
  for (const cmd of terminalHistory.value) {
    if (trimmed && cmd.toLowerCase() === trimmed.toLowerCase()) continue;
    if (trimmed && !cmd.toLowerCase().includes(trimmed.toLowerCase())) continue;
    list.push({ command: cmd, isCurrent: false });
    if (list.length >= 6) break;
  }
  return list;
});
async function executeTerminalCommand(commandText?: string) {
  const cmd = (commandText ?? panelSearch.value).trim();
  if (!cmd) return toast("请输入要执行的命令");
  try {
    await api.runTerminalCommand(
      cmd,
      terminalShell.value,
      terminalKeepOpen.value,
    );
    terminalHistory.value = [
      cmd,
      ...terminalHistory.value.filter((x) => x !== cmd),
    ].slice(0, 8);
    void api.settingsSet(
      "terminal_history",
      JSON.stringify(terminalHistory.value),
    );
    toast(
      `已在 ${terminalShell.value === "powershell" ? "PowerShell" : "CMD"} 终端窗口执行`,
    );
    hideQuick();
  } catch (e) {
    notifyError(e);
  }
}
function selectedQuick() {
  if (quickSource.value === 1) {
    const candidate = webSearchCandidates.value[quickIndex.value];
    if (candidate) void runWebSearch(candidate);
    return;
  }
  if (quickSource.value === 2) {
    const item = everythingItems.value[quickIndex.value];
    if (item) void openEverythingItem(item);
    return;
  }
  if (quickSource.value === 3) {
    const candidate = terminalCandidates.value[quickIndex.value];
    if (candidate) void executeTerminalCommand(candidate.command);
    else void executeTerminalCommand();
    return;
  }
  const x = quickResults.value[quickIndex.value];
  if (x) open(x);
}
function makeIcon(x: LauncherItem) {
  const ext = x.target.split(/[?#]/)[0].split(".").pop()?.toLowerCase();
  if (x.kind === "网址") return "网址";
  if (x.kind === "文件夹") return "文件夹";
  if (["exe", "lnk", "app", "msi"].includes(ext || "")) return "应用";
  if (["png", "jpg", "jpeg", "gif", "svg", "webp", "ico"].includes(ext || ""))
    return "图片";
  return "文件";
}
const sortedItems = computed(() => {
  const list = [...activeItem.value];
  if (sort.value === "name") {
    list.sort((a, b) => a.name.localeCompare(b.name, "zh-CN"));
  } else if (categories.value[selected.value] === "最近使用") {
    list.sort((a, b) => (b.last_launched || 0) - (a.last_launched || 0));
  }
  return list;
});
const quickResults = computed(() => {
  if (quickSource.value === 2) return [];
  const raw = panelSearch.value.trim();
  const q = raw.replace(/^\/(all|fo|f)(?:\s+|$)/i, "").toLowerCase();
  return items.value.filter(
    (x) => !q || `${x.name} ${x.target}`.toLowerCase().includes(q),
  );
});
function setTheme(mode: UiTheme) {
  initialTheme.value = mode;
  void api.settingsSet("theme", mode);
  applyTheme();
}
function setSkin(name: string) {
  skin.value = name;
  void api.settingsSet("skin", name);
  applyTheme();
}
function applyTheme() {
  let k = Math.max(0, skinNames.indexOf(skin.value)),
    dark =
      initialTheme.value === "dark" ||
      (initialTheme.value === "system" &&
        window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.body.dataset.theme = dark ? "dark" : "light";
  document.body.classList.toggle("frosted", frostedGlass.value);
  document.documentElement.style.setProperty("--accent", themeColors[k][0]);
  document.documentElement.style.setProperty("--accent2", themeColors[k][1]);
  document.documentElement.style.setProperty(
    "--corner",
    `${corner.value * 0.28}px`,
  );
  const alpha = Math.min(100, Math.max(35, Math.round(windowOpacity.value)));
  document.documentElement.style.setProperty("--win-alpha", `${alpha}%`);
  applyGridIconSize();
  if (desktop) {
    void invoke("apply_window_appearance", {
      frost: frostedGlass.value,
      dark,
      corner: Math.min(100, Math.max(0, Math.round(corner.value))),
    }).catch(() => {});
  }
}
function toggleFrostedGlass() {
  frostedGlass.value = !frostedGlass.value;
  if (frostedGlass.value && windowOpacity.value >= 95) {
    windowOpacity.value = 78;
    void api.settingsSet("opacity", String(windowOpacity.value));
  } else if (!frostedGlass.value && windowOpacity.value === 78) {
    windowOpacity.value = 100;
    void api.settingsSet("opacity", String(windowOpacity.value));
  }
  void api.settingsSet("frost", String(frostedGlass.value));
  applyTheme();
}
function onOpacityInput() {
  if (windowOpacity.value < 100 && !frostedGlass.value) {
    frostedGlass.value = true;
    void api.settingsSet("frost", "true");
  }
  applyTheme();
}
function onOpacityChange() {
  void api.settingsSet("opacity", String(windowOpacity.value));
  applyTheme();
}
function applyGridIconSize() {
  const size = Math.min(76, Math.max(28, Math.round(gridIconSize.value)));
  const root = document.documentElement.style;
  root.setProperty("--tile-icon", `${size}px`);
  root.setProperty("--tile-native-icon", `${Math.round(size * 0.86)}px`);
  root.setProperty("--tile-svg-icon", `${Math.round(size * 0.62)}px`);
  root.setProperty("--tile-radius", `${Math.max(8, Math.round(size * 0.26))}px`);
  root.setProperty("--tile-width", `${Math.max(62, size + 22)}px`);
  root.setProperty("--tile-height", `${size + 28}px`);
  root.setProperty(
    "--tile-font",
    `${Math.max(10, Math.min(14, Math.round(size * 0.24)))}px`,
  );
  root.setProperty("--tile-gap", `${Math.max(3, Math.round(size * 0.08))}px`);
}
function adjustGridIconSize(delta: number) {
  const next = Math.min(76, Math.max(28, Math.round(gridIconSize.value + delta)));
  if (next === gridIconSize.value) return;
  gridIconSize.value = next;
  applyGridIconSize();
  toast(`图标大小 ${next}px`);
  window.clearTimeout(iconSizeSaveTimer);
  iconSizeSaveTimer = window.setTimeout(() => {
    void api.settingsSet("grid_icon_size", String(gridIconSize.value));
  }, 220);
}
function onGridWheel(event: WheelEvent) {
  if (layout.value !== "grid" || event.deltaY === 0 || !event.ctrlKey) return;
  event.preventDefault();
  adjustGridIconSize(event.deltaY < 0 ? 4 : -4);
}
function onGridIconSizeInput() {
  applyGridIconSize();
}
function onGridIconSizeChange() {
  applyGridIconSize();
  void api.settingsSet("grid_icon_size", String(gridIconSize.value));
}
function setLayout(v: "grid" | "list" | "cover") {
  layout.value = v;
  void api.settingsSet("layout", v);
}
function setSidebarSwitchMode(mode: "click" | "hover") {
  sidebarSwitchMode.value = mode;
  void api.settingsSet("sidebar_switch_mode", mode);
}
function setOpenMode(mode: "dblclick" | "click") {
  openMode.value = mode;
  void api.settingsSet("open_mode", mode);
}
function onCategoryHover(index: number) {
  if (sidebarSwitchMode.value !== "hover") return;
  if (draggingItem.value || dragOverActive.value || reorderingCategory.value) return;
  window.clearTimeout(hoverCategoryTimer);
  hoverCategoryTimer = window.setTimeout(() => {
    if (draggingItem.value || dragOverActive.value || reorderingCategory.value) return;
    selectCategory(index);
  }, 50);
}
function cancelCategoryHover() {
  window.clearTimeout(hoverCategoryTimer);
}
function resolveDragCategoryIndex(position: { x: number; y: number }) {
  const scale = window.devicePixelRatio || 1;
  const target = document
    .elementFromPoint(position.x / scale, position.y / scale)
    ?.closest<HTMLElement>("[data-category-index]");
  if (!target) return null;
  const index = Number(target.dataset.categoryIndex);
  return Number.isInteger(index) &&
    index >= 0 &&
    index < userCategories.value.length
    ? index
    : null;
}
async function handleDroppedPaths(paths: string[], targetIndex: number) {
  if (!paths.length) return;
  const targetCategory =
    userCategories.value[targetIndex] || userCategories.value[0];
  try {
    const res = await api.addDroppedPaths(paths, targetCategory);
    if (res.added.length) {
      selectCategory(targetIndex);
      screen.value = "home";
      addDialogOpen.value = false;
      selectedItemId.value = res.added[0].id;
      await reload();
    }
    const parts: string[] = [];
    if (res.added.length) {
      parts.push(`已添加 ${res.added.length} 个项目到「${targetCategory}」`);
    }
    if (res.skipped_duplicates) {
      parts.push(`跳过 ${res.skipped_duplicates} 个已存在项`);
    }
    if (res.failed.length) {
      parts.push(`${res.failed.length} 个未添加`);
    }
    toast(parts.join("，") || "未检测到可添加的项目");
  } catch (e) {
    notifyError(e);
  }
}
let unlistenTheme: (() => void) | undefined,
  unlistenDrag: (() => void) | undefined,
  unlistenQuickSearchShortcut: (() => void) | undefined,
  unlistenQuickSearchShortcutError: (() => void) | undefined,
  unlistenQuickSearchFocus: UnlistenFn | undefined,
  unlistenTrayOpenMain: (() => void) | undefined,
  unlistenTrayOpenSettings: (() => void) | undefined,
  unlistenUpdateProgress: (() => void) | undefined;
let autoUpdateTimer = 0;
function moveWindow(e: PointerEvent) {
  if (e.button === 0 && api.desktop)
    void currentWindow
      .startDragging()
      .catch(() => {});
}
function showQuick() {
  if (desktop && !isQuickWindow) {
    void invoke("set_quick_search_active", { active: true });
    void showQuickWindow();
    return;
  }
  screen.value = "quick";
  quickVisible.value = true;
  quickShownAt.value = Date.now();
  if (desktop) {
    void invoke("set_quick_search_active", { active: true });
    window.dispatchEvent(new Event("quick-search-shown"));
  }
  if (desktop) {
    void currentWindow
      .show()
      .then(() => currentWindow.setFocus())
      .catch(() => {});
  }
  setTimeout(
    () => document.querySelector<HTMLInputElement>("#quick-input")?.focus(),
    0,
  );
}
function showQuickWindow() {
  void quickWindow().then(async (window) => {
    if (!window) return;
    await currentWindow.hide();
    await window.center();
    await window.show();
    await window.setFocus();
  }).catch(notifyError);
}
function hideQuick() {
  if (desktop && !isQuickWindow) {
    void emitTo("quick_search", "quick-search-dismiss");
    void invoke("set_quick_search_active", { active: false });
    void quickWindow().then((window) => window?.hide());
    return;
  }
  if (!desktop && screen.value !== "quick") return;
  quickVisible.value = false;
  if (!desktop) screen.value = "home";
  floatingSearch.value = false;
  if (desktop) {
    void invoke("set_quick_search_active", { active: false });
    window.dispatchEvent(new Event("quick-search-hidden"));
  }
  if (desktop) {
    void currentWindow.hide().catch(() => {});
  }
}
function showMainWindow() {
  if (desktop && isQuickWindow) {
    void invoke("set_quick_search_active", { active: false });
    window.dispatchEvent(new Event("quick-search-hidden"));
    void emitTo("quick_search", "quick-search-dismiss");
    void currentWindow.hide();
    void Window.getByLabel("main").then((main) => main?.show().then(() => main.setFocus()));
    return;
  }
  quickVisible.value = false;
  screen.value = "home";
  floatingSearch.value = false;
  if (desktop) {
    void invoke("set_quick_search_active", { active: false });
    window.dispatchEvent(new Event("quick-search-hidden"));
  }
  if (desktop) {
    void currentWindow
      .show()
      .then(() => currentWindow.setFocus())
      .catch(() => {});
  }
}
function toggleQuick() {
  if (quickVisible.value) hideQuick();
  else showQuick();
}
function closeQuickSearch() {
  hideQuick();
}
function showQuickSettings() {
  if (desktop && isQuickWindow) {
    quickVisible.value = false;
    void invoke("set_quick_search_active", { active: false });
    window.dispatchEvent(new Event("quick-search-hidden"));
    void emitTo("main", "open-quick-search-settings");
    void currentWindow.hide();
    void Window.getByLabel("main").then((main) =>
      main?.show().then(() => main.setFocus()),
    );
    return;
  }
  quickVisible.value = false;
  if (desktop) {
    void invoke("set_quick_search_active", { active: false });
    window.dispatchEvent(new Event("quick-search-hidden"));
  }
  settingsTab.value = 4;
  screen.value = "settings";
}
async function persistShortcuts() {
  const serialized = JSON.stringify(shortcuts.value);
  await api.settingsSet("shortcuts", serialized);
  if (desktop) await invoke("update_shortcut_bindings", { shortcuts: serialized });
}
function isShortcut(event: KeyboardEvent, shortcut: string) {
  const keys = shortcut.toLowerCase().split("+").map((key) => key.trim());
  const expectsAlt = keys.includes("alt");
  const expectsCtrl = keys.includes("ctrl");
  const expectsShift = keys.includes("shift");
  const expectsMeta = keys.includes("win");
  const key = keys.find((part) => !["alt", "ctrl", "shift", "win"].includes(part));
  if (!key) return false;
  const pressed = event.key.toLowerCase();
  const normalizedKey = key === "space" ? " " : key;
  return (
    event.altKey === expectsAlt &&
    event.ctrlKey === expectsCtrl &&
    event.shiftKey === expectsShift &&
    event.metaKey === expectsMeta &&
    pressed === normalizedKey
  );
}
function shortcutLabel(shortcut: string) {
  return shortcut
    .split("+")
    .map((part) => (part === "Space" ? "Space" : part))
    .join(" + ");
}
function beginShortcutRecording(target: ShortcutAction | number) {
  shortcutRecording.value = target;
  if (desktop) {
    void invoke("set_quick_search_active", { active: false });
    void invoke("set_shortcut_recording", { recording: true });
  }
}
function recordShortcut(event: KeyboardEvent) {
  if (shortcutRecording.value === null) return false;
  event.preventDefault();
  event.stopPropagation();
  if (event.key === "Backspace") {
    shortcutRecording.value = null;
    if (desktop) void invoke("set_shortcut_recording", { recording: false });
    return true;
  }
  if (["Alt", "Control", "Shift", "Meta"].includes(event.key)) return true;
  const key = event.code === "Space" ? "Space" : event.key.length === 1 ? event.key.toUpperCase() : event.key;
  const parts = [
    event.ctrlKey ? "Ctrl" : "",
    event.altKey ? "Alt" : "",
    event.shiftKey ? "Shift" : "",
    event.metaKey ? "Win" : "",
    key,
  ].filter(Boolean);
  const value = parts.join("+");
  const bindings = [
    ["mainWindow", shortcuts.value.mainWindow],
    ["quickSearch", shortcuts.value.quickSearch],
    ...shortcuts.value.sources.map((value, index) => [index, value] as const),
    ["sourceNext", shortcuts.value.sourceNext],
    ["sourcePrevious", shortcuts.value.sourcePrevious],
    ["expandResults", shortcuts.value.expandResults],
    ["closeQuick", shortcuts.value.closeQuick],
    ["openSelected", shortcuts.value.openSelected],
    ["moveSelectionUp", shortcuts.value.moveSelectionUp],
    ["moveSelectionDown", shortcuts.value.moveSelectionDown],
  ] as const;
  const existing = bindings
    .filter(([action]) => action !== shortcutRecording.value)
    .map(([, binding]) => binding);
  if (existing.includes(value)) {
    toast("该快捷键已被使用，请选择另一个组合键");
    if (desktop) void invoke("set_shortcut_recording", { recording: false });
    shortcutRecording.value = null;
    return true;
  }
  if (typeof shortcutRecording.value === "number") {
    const next = [...shortcuts.value.sources];
    next[shortcutRecording.value] = value;
    shortcuts.value = { ...shortcuts.value, sources: next };
  } else {
    shortcuts.value = { ...shortcuts.value, [shortcutRecording.value]: value };
  }
  shortcutRecording.value = null;
  void persistShortcuts();
  if (desktop) void invoke("set_shortcut_recording", { recording: false });
  return true;
}
function onQuickBackdropClick(event: MouseEvent) {
  if (closeQuickOnBlur.value && event.target === event.currentTarget) hideQuick();
}
function onQuickWindowBlur() {
  if (closeQuickOnBlur.value && quickVisible.value) {
    window.requestAnimationFrame(() => {
      if (quickVisible.value && !document.activeElement?.closest(".quick-window")) {
        hideQuick();
      }
    });
  }
}
function toggleCloseQuickOnBlur() {
  closeQuickOnBlur.value = !closeQuickOnBlur.value;
  void api.settingsSet("close_quick_on_blur", String(closeQuickOnBlur.value));
}
function focusQuickInput() {
  window.setTimeout(
    () => document.querySelector<HTMLInputElement>("#quick-input")?.focus(),
    0,
  );
}
function clearQuickSearchFocus() {
  const activeElement = document.activeElement;
  if (activeElement instanceof HTMLElement && activeElement.closest(".quick-window")) {
    activeElement.blur();
  }
}
function handleGlobalShortcut(shortcut: string) {
  if (shortcut === "quick-search") {
    if (desktop && !isQuickWindow) {
      void quickWindow().then(async (window) => {
        if (!window) return;
        if (await window.isVisible()) await window.hide();
        else showQuickWindow();
      });
    } else {
      toggleQuick();
      if (screen.value === "quick") focusQuickInput();
    }
  } else if (shortcut === "main-window") {
    if (desktop && !isQuickWindow) {
      showQuickWindow();
    } else if (screen.value === "quick") showMainWindow();
    else showQuick();
  } else if (/^source-[0-3]$/.test(shortcut)) {
    const index = Number(shortcut.slice("source-".length));
    if (Number.isInteger(index) && index >= 0 && index < 4) {
      quickSource.value = index;
      if (index === 2) quickExpanded.value = true;
      if (desktop && !isQuickWindow) {
        void quickWindow().then(async (window) => {
          if (!window) return;
          await emitTo("quick_search", "quick-search-source", index);
          showQuickWindow();
        });
        return;
      }
      if (screen.value !== "quick") showQuick();
      focusQuickInput();
    }
  } else if (shortcut === "source-next" || shortcut === "source-previous") {
    const offset = shortcut === "source-next" ? 1 : 3;
    quickSource.value = (quickSource.value + offset) % 4;
    if (quickSource.value === 2) quickExpanded.value = true;
    if (desktop && !isQuickWindow) {
      void quickWindow().then(async (window) => {
        if (!window) return;
        await emitTo("quick_search", "quick-search-cycle", shortcut);
        showQuickWindow();
      });
      return;
    }
    if (screen.value !== "quick") showQuick();
    focusQuickInput();
  } else if (shortcut === "expand-results") {
    if (screen.value === "quick" && quickSource.value === 2) quickExpanded.value = !quickExpanded.value;
  } else if (shortcut === "close-quick-search") {
    if (screen.value === "quick") hideQuick();
  } else if (shortcut === "open-selected") {
    if (
      screen.value === "quick" &&
      quickSource.value >= 0 &&
      quickSource.value <= 3
    ) {
      selectedQuick();
    }
  } else if (shortcut === "move-selection-up" || shortcut === "move-selection-down") {
    const candidateCount =
      quickSource.value === 1
        ? webSearchCandidates.value.length
        : quickSource.value === 0
          ? Math.min(quickResults.value.length, 8)
          : quickSource.value === 2
            ? Math.min(everythingItems.value.length, quickExpanded.value ? 100 : 6)
            : terminalCandidates.value.length;
    if (screen.value === "quick" && candidateCount) {
      const direction = shortcut === "move-selection-down" ? 1 : -1;
      quickIndex.value =
        (quickIndex.value + direction + candidateCount) % candidateCount;
    }
  }
}
function keydown(e: KeyboardEvent) {
  if (recordShortcut(e)) return;
  if (e.key === "Escape" && shortcutsHelpOpen.value) {
    shortcutsHelpOpen.value = false;
    return;
  }
  if (e.key === "Escape" && updateDialogOpen.value && !updateDownloading.value) {
    updateDialogOpen.value = false;
    return;
  }
  if (e.key === "Escape" && aboutDialogOpen.value) {
    aboutDialogOpen.value = false;
    return;
  }
  if (e.key === "Escape" && moreMenuOpen.value) {
    moreMenuOpen.value = false;
    return;
  }
  if (e.key === "Escape" && draggingItem.value) {
    onItemPointerCancel();
    return;
  }
  if (e.key === "Escape" && reorderingCategory.value) {
    onCategoryReorderCancel();
    return;
  }
  if (e.key === "Escape" && removingItem.value) {
    cancelRemoveItem();
    return;
  }
  if (e.key === "Enter" && removingItem.value) {
    e.preventDefault();
    void confirmRemoveItem();
    return;
  }
  if (e.key === "Escape" && deletingCategory.value) {
    cancelDeleteCategory();
    return;
  }
  if (e.key === "Enter" && deletingCategory.value) {
    e.preventDefault();
    void confirmDeleteCategory();
    return;
  }
  if (e.key === "Escape" && contextMenu.value) {
    closeContextMenu();
    return;
  }
  if (
    contextMenu.value &&
    !e.ctrlKey &&
    !e.altKey &&
    !e.metaKey &&
    e.key.length === 1
  ) {
    const item = contextMenu.value.item;
    const k = e.key.toUpperCase();
    if (k === "A" && item.kind === "文件") {
      e.preventDefault();
      void runItemAsAdmin(item);
      return;
    }
    if (k === "W" && item.kind === "文件") {
      e.preventDefault();
      void openItemWithDialog(item);
      return;
    }
    if (k === "F" && item.kind !== "网址") {
      e.preventDefault();
      void revealItemLocation(item);
      return;
    }
    if (k === "X" && item.kind !== "网址") {
      e.preventDefault();
      void openItemExplorerMenu(item);
      return;
    }
    if (k === "C") {
      e.preventDefault();
      void copyItemTarget(item);
      return;
    }
    if (k === "S") {
      e.preventDefault();
      void createItemDesktopShortcut(item);
      return;
    }
    if (k === "N") {
      e.preventDefault();
      closeContextMenu();
      void add();
      return;
    }
    if (k === "R") {
      e.preventDefault();
      void sortCurrentCategoryByName();
      return;
    }
    if (k === "E") {
      e.preventDefault();
      editItem(item);
      return;
    }
  }
  if (
    !isQuickWindow &&
    screen.value === "home" &&
    !addDialogOpen.value &&
    e.key === "Tab" &&
    !e.ctrlKey &&
    !e.altKey &&
    !e.metaKey
  ) {
    const mainSearch = document.querySelector<HTMLInputElement>(
      "#main-search-input",
    );
    if (mainSearch && document.activeElement !== mainSearch) {
      e.preventDefault();
      mainSearch.focus();
      mainSearch.select();
      return;
    }
  }
  if (!desktop && isShortcut(e, shortcuts.value.quickSearch)) {
    e.preventDefault();
    toggleQuick();
    return;
  }
  if (!desktop && isShortcut(e, shortcuts.value.mainWindow)) {
    e.preventDefault();
    showQuick();
    return;
  }
  if (screen.value === "quick") {
    const sourceIndex = shortcuts.value.sources.findIndex((binding) =>
      isShortcut(e, binding),
    );
    if (sourceIndex >= 0) {
      e.preventDefault();
      handleGlobalShortcut(`source-${sourceIndex}`);
      return;
    }
    const action = ([
      [shortcuts.value.sourceNext, "source-next"],
      [shortcuts.value.sourcePrevious, "source-previous"],
      [shortcuts.value.expandResults, "expand-results"],
      [shortcuts.value.closeQuick, "close-quick-search"],
      [shortcuts.value.openSelected, "open-selected"],
      [shortcuts.value.moveSelectionUp, "move-selection-up"],
      [shortcuts.value.moveSelectionDown, "move-selection-down"],
    ] as const).find(([binding]) => isShortcut(e, binding))?.[1];
    if (action) {
      e.preventDefault();
      handleGlobalShortcut(action);
      return;
    }
    return;
  }
  if (e.key === "Escape") {
    if (screen.value !== "home" || floatingSearch.value) {
      showMainWindow();
      search.value = "";
    }
  }
}
async function syncSettings() {
  const conf = await api.settingsGet();
  initialTheme.value = (conf.theme as UiTheme) || "system";
  skin.value = conf.skin || "极光蓝";
  layout.value = (conf.layout as "grid" | "list" | "cover") || "grid";
  sidebarSwitchMode.value =
    conf.sidebar_switch_mode === "hover" ? "hover" : "click";
  openMode.value = conf.open_mode === "click" ? "click" : "dblclick";
  closeQuickOnBlur.value = conf.close_quick_on_blur === "true";
  startHidden.value = conf.start_hidden === "true";
  autoCheckUpdates.value = conf.auto_check_updates !== "false";
  updateSource.value =
    conf.update_source === "gitee" || conf.update_source === "github"
      ? conf.update_source
      : "auto";
  doubleCtrl.value = conf.double_ctrl === "true";
  doubleAlt.value = conf.double_alt === "true";
  rememberLastCategory.value = conf.remember_last_category === "true";
  hideMainOnLaunch.value = conf.hide_main_on_launch === "true";
  defaultBrowser.value = conf.default_browser || "system";
  defaultWebEngine.value = conf.default_web_engine || "g";
  try {
    const savedCategories = JSON.parse(conf.categories || "null") as
      | string[]
      | null;
    if (Array.isArray(savedCategories) && savedCategories.length) {
      const cleanedCategories = savedCategories
        .map((c) => String(c).trim())
        .filter((c) => c && c !== "最近使用");
      userCategories.value = cleanedCategories.includes("常用收藏")
        ? cleanedCategories
        : ["常用收藏", ...cleanedCategories];
    }
  } catch {
    userCategories.value = [...defaultUserCategories];
  }
  if (rememberLastCategory.value && conf.last_category) {
    const lastIndex = categories.value.indexOf(conf.last_category);
    if (lastIndex >= 0) selected.value = lastIndex;
  }
  try {
    const savedEngines = JSON.parse(conf.web_engines || "null") as
      | WebSearchEngine[]
      | null;
    if (Array.isArray(savedEngines) && savedEngines.length) {
      webEngines.value = savedEngines;
    }
  } catch {
    webEngines.value = [...defaultWebEngines];
  }
  try {
    const savedProxy = JSON.parse(conf.network_proxy || "null") as
      | Partial<NetworkProxyConfig>
      | null;
    if (savedProxy) {
      proxyConfig.value = {
        mode:
          savedProxy.mode === "direct" || savedProxy.mode === "manual"
            ? savedProxy.mode
            : "system",
        host: savedProxy.host || "127.0.0.1",
        port: Number(savedProxy.port) || 7890,
        username: savedProxy.username || "",
      };
    }
  } catch {
    // 保留默认代理配置
  }
  try {
    const savedEnvVars = JSON.parse(conf.env_vars || "null") as
      | EnvVarEntry[]
      | null;
    if (Array.isArray(savedEnvVars)) {
      envVars.value = savedEnvVars.filter((e) => e?.key && e?.value);
    }
  } catch {
    envVars.value = [];
  }
  try {
    const savedIconDirs = JSON.parse(conf.local_icon_dirs || "null") as
      | string[]
      | null;
    if (Array.isArray(savedIconDirs)) {
      localIconDirs.value = savedIconDirs
        .map((d) => String(d).trim())
        .filter(Boolean);
    } else {
      localIconDirs.value = [];
    }
  } catch {
    localIconDirs.value = [];
  }
  try {
    const saved = JSON.parse(conf.shortcuts || "null") as Partial<typeof defaultShortcuts> | null;
    shortcuts.value = {
      mainWindow: saved?.mainWindow || defaultShortcuts.mainWindow,
      quickSearch: saved?.quickSearch || defaultShortcuts.quickSearch,
      sources: defaultShortcuts.sources.map((fallback, index) => saved?.sources?.[index] || fallback),
      sourceNext: saved?.sourceNext || defaultShortcuts.sourceNext,
      sourcePrevious: saved?.sourcePrevious || defaultShortcuts.sourcePrevious,
      expandResults: saved?.expandResults || defaultShortcuts.expandResults,
      closeQuick: saved?.closeQuick || defaultShortcuts.closeQuick,
      openSelected: saved?.openSelected || defaultShortcuts.openSelected,
      moveSelectionUp: saved?.moveSelectionUp || defaultShortcuts.moveSelectionUp,
      moveSelectionDown: saved?.moveSelectionDown || defaultShortcuts.moveSelectionDown,
    };
  } catch {
    shortcuts.value = { ...defaultShortcuts };
  }
  const cr = Number(conf.corner);
  if (Number.isFinite(cr) && cr >= 0 && cr <= 100) corner.value = cr;
  const op = Number(conf.opacity);
  if (Number.isFinite(op) && op >= 35 && op <= 100) windowOpacity.value = op;
  frostedGlass.value = conf.frost === "true";
  const iconSz = Number(conf.grid_icon_size);
  if (Number.isFinite(iconSz) && iconSz >= 28 && iconSz <= 76) {
    gridIconSize.value = iconSz;
  }
  try {
    const savedHist = conf.terminal_history
      ? (JSON.parse(conf.terminal_history) as string[])
      : [];
    if (Array.isArray(savedHist)) {
      terminalHistory.value = savedHist
        .filter((x): x is string => typeof x === "string" && x.trim().length > 0)
        .slice(0, 8);
    }
  } catch {
    terminalHistory.value = [];
  }
  applyTheme();
}
onMounted(async () => {
  await reload();
  await syncSettings();
  if (!isQuickWindow) {
    api
      .getDataDir()
      .then((dir) => (dataDirPath.value = dir))
      .catch(() => {});
    api
      .detectBrowsers()
      .then((list) => (detectedBrowsers.value = list))
      .catch(() => {});
    api
      .getAutostart()
      .then((enabled) => (autostart.value = enabled))
      .catch(() => {});
  }
  window.addEventListener("pointerdown", closeTitlebarMenus);
  window.addEventListener("resize", onWindowResize);
  if (desktop) {
    window.addEventListener("quick-search-shown", focusQuickInput);
    window.addEventListener("quick-search-hidden", clearQuickSearchFocus);
    if (isQuickWindow) {
      screen.value = "quick";
      quickVisible.value = true;
      quickShownAt.value = Date.now();
      void invoke("set_quick_search_active", { active: true });
      focusQuickInput();
    }
    void currentWindow.onFocusChanged(({ payload: focused }) => {
      if (isQuickWindow && focused) {
        void reload();
        void syncSettings();
        screen.value = "quick";
        quickVisible.value = true;
        quickShownAt.value = Date.now();
        void invoke("set_quick_search_active", { active: true });
        focusQuickInput();
      }
      if (
        isQuickWindow &&
        !focused &&
        quickVisible.value &&
        closeQuickOnBlur.value &&
        Date.now() - quickShownAt.value > 300
      ) {
        hideQuick();
      }
    }).then((unlisten) => {
      unlistenQuickSearchFocus = unlisten;
    });
    unlistenQuickSearchShortcut = await listen<string>(
      "global-shortcut-pressed",
      (event) => {
        if (isQuickWindow) {
          if (!quickVisible.value) return;
          if (event.payload === "main-window") {
            quickVisible.value = false;
            void invoke("set_quick_search_active", { active: false });
            clearQuickSearchFocus();
          } else if (
            event.payload !== "quick-search" &&
            !/^source-[0-3]$/.test(event.payload)
          ) {
            handleGlobalShortcut(event.payload);
          }
          return;
        }
        if (event.payload === "quick-search") {
          void quickWindow().then((window) => {
            if (!window) return;
            return window.isVisible().then((visible) => {
              void invoke("set_quick_search_active", { active: visible });
              if (!visible) {
                void emitTo("quick_search", "quick-search-dismiss");
              }
            });
          }).catch(notifyError);
        } else if (event.payload === "main-window") {
          void invoke("set_quick_search_active", { active: false });
          void emitTo("quick_search", "quick-search-dismiss");
        } else if (event.payload === "source-next" || event.payload === "source-previous") {
          void emitTo("quick_search", "quick-search-cycle", event.payload);
          void invoke("set_quick_search_active", { active: true });
          showQuickWindow();
        }
      },
    );
    unlistenQuickSearchShortcutError = await listen<string>(
      "quick-search-shortcut-error",
      (event) => toast(event.payload),
    );
    unlistenTrayOpenMain = await listen("tray-open-main", () => {
      if (!isQuickWindow) showMainWindow();
    });
    unlistenTrayOpenSettings = await listen("tray-open-settings", () => {
      if (!isQuickWindow) {
        quickVisible.value = false;
        floatingSearch.value = false;
        settingsTab.value = 0;
        screen.value = "settings";
      }
    });
    if (!isQuickWindow) {
      unlistenUpdateProgress = await listen<UpdateProgressEvent>(
        "update-progress",
        ({ payload }) => {
          updateProgress.value = payload;
        },
      );
      if (autoCheckUpdates.value) {
        autoUpdateTimer = window.setTimeout(() => {
          void checkUpdatesNow({ silent: true });
        }, 3500);
      }
      await listen("open-quick-search-settings", () => {
        quickVisible.value = false;
        settingsTab.value = 4;
        screen.value = "settings";
        void currentWindow
          .unminimize()
          .then(() => currentWindow.show())
          .then(() => currentWindow.setFocus())
          .catch(() => {});
      });
      unlistenDrag = await currentWindow.onDragDropEvent((event) => {
        if (event.payload.type === "enter") {
          dragOverActive.value = true;
          dragTargetCategoryIndex.value = resolveDragCategoryIndex(
            event.payload.position,
          );
        } else if (event.payload.type === "over") {
          dragOverActive.value = true;
          dragTargetCategoryIndex.value = resolveDragCategoryIndex(
            event.payload.position,
          );
        } else if (event.payload.type === "leave") {
          dragOverActive.value = false;
          dragTargetCategoryIndex.value = null;
        } else if (event.payload.type === "drop") {
          const hoveredIndex = resolveDragCategoryIndex(event.payload.position);
          const targetIndex =
            hoveredIndex !== null ? hoveredIndex : dropTargetCategoryIndex.value;
          dragOverActive.value = false;
          dragTargetCategoryIndex.value = null;
          void handleDroppedPaths(event.payload.paths, targetIndex);
        }
      });
    }
    if (isQuickWindow) {
      await listen("quick-search-dismiss", () => {
        quickVisible.value = false;
        void invoke("set_quick_search_active", { active: false });
        clearQuickSearchFocus();
      });
      await listen<number>("quick-search-source", ({ payload }) => {
        quickSource.value = payload;
        if (payload === 2) quickExpanded.value = true;
        screen.value = "quick";
        quickVisible.value = true;
        void invoke("set_quick_search_active", { active: true });
        focusQuickInput();
      });
      await listen<string>("quick-search-cycle", ({ payload }) => {
        const offset = payload === "source-next" ? 1 : 3;
        quickSource.value = (quickSource.value + offset) % 4;
        if (quickSource.value === 2) quickExpanded.value = true;
        screen.value = "quick";
        quickVisible.value = true;
        void invoke("set_quick_search_active", { active: true });
        focusQuickInput();
      });
    }
  }
  window.addEventListener("keydown", keydown);
});
onUnmounted(() => {
  window.removeEventListener("keydown", keydown);
  window.removeEventListener("pointerdown", closeTitlebarMenus);
  window.removeEventListener("resize", onWindowResize);
  cleanupItemDragListeners();
  cleanupCategoryReorderListeners();
  window.removeEventListener("quick-search-shown", focusQuickInput);
  window.removeEventListener("quick-search-hidden", clearQuickSearchFocus);
  unlistenQuickSearchShortcut?.();
  unlistenQuickSearchShortcutError?.();
  unlistenQuickSearchFocus?.();
  unlistenTrayOpenMain?.();
  unlistenTrayOpenSettings?.();
  unlistenUpdateProgress?.();
  unlistenTheme?.();
  unlistenDrag?.();
  window.clearTimeout(toastTimer);
  window.clearTimeout(autoUpdateTimer);
  window.clearTimeout(iconSizeSaveTimer);
  window.clearTimeout(launchAnimTimer);
  window.clearTimeout(hoverCategoryTimer);
  window.clearTimeout(everythingTimer);
  window.clearTimeout(suppressClickTimer);
  window.clearTimeout(suppressCategoryClickTimer);
  window.clearTimeout(iconLoadTimer);
});
</script>
<template>
  <div
    class="shell"
    :class="{
      'top-layout': settingsTab === 2 && false,
      'quick-shell': isQuickWindow,
    }"
  >
    <div
      v-if="!isQuickWindow && screen === 'home'"
      class="window"
      :class="['layout-' + layout, { collapsed, 'drag-over': dragOverActive }]"
    >
      <header class="titlebar" @pointerdown="moveWindow">
        <img :src="logo" alt="ShineKy" /><strong>ShineKy</strong
        ><small>闪启</small>
        <div class="window-search">
          <Search /><input
            id="main-search-input"
            v-model="search"
            placeholder="搜索当前分类中的项目…"
            @pointerdown.stop
            @keydown.esc.stop="
              search = '';
              ($event.target as HTMLInputElement)?.blur();
            "
            @keydown.stop
          /><kbd>Tab</kbd>
        </div>
        <button
          class="icon-button"
          :class="{ active: pinned }"
          title="窗口置顶"
          @pointerdown.stop
          @click="
            pinned = !pinned;
            desktop &&
              getCurrentWindow().setAlwaysOnTop(pinned).catch(notifyError);
          "
        >
          <Pin /></button
        ><button
          class="icon-button"
          title="最小化"
          @pointerdown.stop
          @click="desktop && getCurrentWindow().minimize()"
        >
          <Minimize2 /></button
        ><button
          v-if="showSettingsInTitlebar"
          class="icon-button"
          title="设置"
          @pointerdown.stop
          @click="openSettingsFromTitlebar"
        >
          <Settings /></button
        ><button
          v-if="showShortcutsInTitlebar"
          class="icon-button"
          title="快捷键说明"
          @pointerdown.stop
          @click="openShortcutsHelp"
        >
          <Keyboard /></button
        ><button
          v-if="showAboutInTitlebar"
          class="icon-button"
          title="关于 ShineKy"
          @pointerdown.stop
          @click="openAboutDialog"
        >
          <Info /></button
        ><div
          v-if="hasTitlebarOverflow"
          class="titlebar-more-wrap"
          @pointerdown.stop
        >
          <button
            class="icon-button"
            :class="{ active: moreMenuOpen }"
            title="更多"
            @click="moreMenuOpen = !moreMenuOpen"
          >
            <MoreHorizontal />
          </button>
          <div v-if="moreMenuOpen" class="titlebar-more-menu">
            <button
              v-if="!showSettingsInTitlebar"
              @click="openSettingsFromTitlebar"
            >
              <Settings />设置
            </button>
            <button
              v-if="!showShortcutsInTitlebar"
              @click="openShortcutsHelp"
            >
              <Keyboard />快捷键说明
            </button>
            <button v-if="!showAboutInTitlebar" @click="openAboutDialog">
              <Info />关于 ShineKy
            </button>
          </div>
        </div
        ><button
          class="icon-button close-button"
          title="隐藏到托盘 / 关闭预览"
          @pointerdown.stop
          @click="desktop ? getCurrentWindow().hide() : (screen = 'home')"
        >
          <X />
        </button>
      </header>
      <div class="main-body">
        <aside
          v-if="catsVisible"
          class="sidebar"
          :class="{ compact: collapsed }"
        >
          <div class="sidebar-heading">
            <span v-if="!collapsed">我的分类</span
            ><button
              class="side-add"
              title="新建分类"
              @click="
                screen = 'settings';
                settingsTab = 2;
              "
            >
              <Plus />
            </button>
          </div>
          <button
            v-for="(name, i) in categories"
            :key="name"
            class="category"
            :data-category-index="i < userCategories.length ? i : undefined"
            :class="{
              selected: selected === i,
              'drop-target':
                (dragOverActive && dragTargetCategoryIndex === i) ||
                (Boolean(draggingItem) && draggingItemTargetIndex === i),
              'reordering-source':
                reorderingCategory?.mode === 'sidebar' &&
                reorderingCategory.fromIndex === i,
              'reorder-before':
                reorderingCategory?.mode === 'sidebar' &&
                reorderingCategoryTargetIndex === i &&
                reorderingCategory.fromIndex > i,
              'reorder-after':
                reorderingCategory?.mode === 'sidebar' &&
                reorderingCategoryTargetIndex === i &&
                reorderingCategory.fromIndex < i,
            }"
            :title="
              i < userCategories.length
                ? collapsed
                  ? `${name}（长按可拖动排序）`
                  : '长按可拖动调整分类顺序'
                : collapsed
                  ? name
                  : ''
            "
            @pointerdown="onSidebarCategoryPointerDown(i, $event)"
            @click="selectCategory(i)"
            @pointerenter="onCategoryHover(i)"
            @pointerleave="cancelCategoryHover"
          >
            <component :is="iconForCategory(name)" /><span v-if="!collapsed">{{
              name
            }}</span>
          </button>
        </aside>
        <section class="content" @wheel="onGridWheel">
          <div v-if="dragOverActive" class="drop-overlay" aria-live="polite">
            <div class="drop-overlay-card">
              <Plus />
              <strong>松开鼠标，添加到「{{ dropTargetCategoryName }}」</strong>
              <span>支持文件、桌面快捷方式（.lnk / .url）和文件夹</span>
            </div>
          </div>
          <div class="content-heading">
            <h1>{{ categories[selected] }}</h1>
            <div class="view-tools">
              <button
                :class="{ active: layout === 'grid' }"
                title="平铺"
                @click="setLayout('grid')"
              >
                <LayoutGrid /></button
              ><button
                :class="{ active: layout === 'list' }"
                title="列表"
                @click="setLayout('list')"
              >
                <List /></button
              ><button
                :class="{ active: layout === 'cover' }"
                title="封面"
                @click="setLayout('cover')"
              >
                <PanelsTopLeft /></button
              ><button
                title="项目设置"
                @click="
                  screen = 'settings';
                  settingsTab = 3;
                "
              >
                <Settings /></button
              ><button class="primary-button" @click="add">
                <Plus />添加项目
              </button>
            </div>
          </div>
          <div v-if="items.length === 0" class="empty">
            <div class="empty-icon"><Plus /></div>
            <strong>从添加第一个启动项目开始</strong
            ><span
              >文件、文件夹或网址；这里只保存启动入口，不会移动原文件。</span
            ><button class="primary-button" @click="add">
              <Plus />添加项目</button
            ><button v-if="!desktop" class="ghost-button" @click="seedDemo">
              添加演示项目
            </button>
          </div>
          <template v-else-if="activeItem.length"
            ><div class="group-heading">
              <span
                >{{ categories[selected] }} · {{ activeItem.length }} 项</span
              >
              <div class="sort-tools">
                <button
                  :class="{ active: sort === 'manual' }"
                  @click="sort = 'manual'"
                >
                  自定义顺序</button
                ><button
                  :class="{ active: sort === 'name' }"
                  @click="sort = 'name'"
                >
                  名称
                </button>
              </div>
              <button
                class="icon-button"
                title="右键项目可编辑、打开所在位置或无损移除"
                @click="toast('右键项目可打开所在位置、编辑或无损移除')"
              >
                <MoreHorizontal />
              </button>
            </div>
            <div
              class="item-grid"
              :class="{ list: layout === 'list', cover: layout === 'cover' }"
            >
              <button
                v-for="(x, itemIdx) in sortedItems"
                :key="x.id"
                class="item-tile"
                :data-item-id="x.id"
                :class="{
                  selected: selectedItemId === x.id,
                  launching: launchingItemId === x.id,
                  'dragging-source': draggingItem?.id === x.id,
                  'item-reorder-before':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    draggingItemOverId === x.id &&
                    draggingItemSourceIndex > itemIdx,
                  'item-reorder-after':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    draggingItemOverId === x.id &&
                    draggingItemSourceIndex >= 0 &&
                    draggingItemSourceIndex < itemIdx,
                }"
                @pointerdown="onItemPointerDown(x, $event)"
                @click="onItemClick(x)"
                @dblclick="onItemDoubleClick(x)"
                @keydown.enter.prevent="triggerLaunch(x)"
                @contextmenu.prevent.stop="openItemContextMenu(x, $event)"
                @keydown.delete.prevent="remove(x)"
              >
                <span
                  class="app-icon"
                  :class="{ 'has-native-icon': Boolean(x.icon) }"
                  ><img
                    v-if="x.icon"
                    :src="x.icon"
                    :alt="x.name"
                    class="native-icon"
                    draggable="false"
                  /><Globe v-else-if="makeIcon(x) === '网址'" /><Folder
                    v-else-if="makeIcon(x) === '文件夹'" /><AppWindow
                    v-else-if="makeIcon(x) === '应用'" /><NotebookPen
                    v-else-if="makeIcon(x) === '图片'" /><Files
                    v-else /><ArrowUpRight
                    v-if="makeIcon(x) === '网址' && !x.icon"
                    class="external" /></span
                ><strong>{{ x.name }}</strong
                ><span v-if="layout !== 'grid'" class="item-path">{{
                  x.target
                }}</span>
              </button>
            </div>
          </template
          >
          <div v-else class="empty">
            没有匹配项目
            <p>换个关键词，或添加新项目。</p>
            <button class="primary-button" @click="add">
              <Plus />添加项目
            </button>
          </div>
        </section>
      </div>
      <footer>
        <button
          class="footer-toggle"
          title="折叠 / 展开侧栏"
          @click="collapsed = !collapsed"
        >
          <PanelLeft />{{ collapsed ? "展开侧栏" : "收起侧栏" }}</button
        ><button class="footer-search" @click="showQuick">
          <Search />快速搜索<kbd>{{
            shortcutLabel(shortcuts.quickSearch)
          }}</kbd></button
        ><span class="push" /><span class="theme-label"
          >{{ skin }} ·
          {{
            initialTheme === "system"
              ? "跟随系统"
              : initialTheme === "dark"
                ? "深色"
                : "浅色"
          }}</span
        ><button
          class="icon-button"
          title="外观与设置"
          @click="
            screen = 'settings';
            settingsTab = 1;
          "
        >
          <Settings /></button
        ><span class="version">ShineKy 0.1 · 本地</span>
        <button
          v-if="updateInfo?.has_update"
          type="button"
          class="update-pill-badge"
          @click="openUpdateDialog"
        >
          发现新版本 v{{ updateInfo.latest_version }}
        </button>
      </footer>
    </div>
    <div v-else-if="!isQuickWindow && screen === 'settings'" class="window settings-window">
      <header class="settings-header">
        <img :src="logo" /><strong>闪启设置</strong>
        <div class="push" />
        <button class="icon-button" title="返回" @click="screen = 'home'">
          <X />
        </button>
      </header>
      <div class="settings-body">
        <aside class="settings-nav">
          <button
            v-for="(n, i) in settingsPages"
            :key="n"
            :class="{ active: settingsTab === i }"
            @click="settingsTab = i"
          >
            <component :is="settingIcons[i]" />{{ n }}
          </button>
        </aside>
        <section class="settings-content">
          <h1>{{ settingsPages[settingsTab] }}</h1>
          <template v-if="settingsTab === 0"
            ><h2>启动与托盘</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>开机启动</span>
                <button
                  class="switch-button"
                  :aria-pressed="autostart"
                  @click="toggleAutostart"
                >
                  {{ autostart ? "开启" : "关闭" }}
                </button>
              </div>
              <div class="setting-row">
                <span>启动时隐藏主窗口</span>
                <button
                  class="switch-button"
                  :aria-pressed="startHidden"
                  @click="toggleStartHidden"
                >
                  {{ startHidden ? "开启" : "关闭" }}
                </button>
              </div>
            </div>
            <h2>显示 / 隐藏</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>显示 / 隐藏主窗口</span>
                <button
                  class="shortcut-button"
                  @click="beginShortcutRecording('mainWindow')"
                  @keydown="recordShortcut"
                >
                  {{
                    shortcutRecording === "mainWindow"
                      ? "请按下快捷键…"
                      : shortcutLabel(shortcuts.mainWindow)
                  }}
                </button>
              </div>
              <div class="setting-row">
                <span>连续按两次 Ctrl 切换主窗口</span>
                <button
                  class="switch-button"
                  :aria-pressed="doubleCtrl"
                  @click="toggleDoubleCtrl"
                >
                  {{ doubleCtrl ? "开启" : "关闭" }}
                </button>
              </div>
              <div class="setting-row">
                <span>连续按两次 Alt 切换主窗口</span>
                <button
                  class="switch-button"
                  :aria-pressed="doubleAlt"
                  @click="toggleDoubleAlt"
                >
                  {{ doubleAlt ? "开启" : "关闭" }}
                </button>
              </div>
            </div>
            <h2>软件更新</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>启动时自动检查更新</span>
                <button
                  class="switch-button"
                  :aria-pressed="autoCheckUpdates"
                  @click="toggleAutoCheckUpdates"
                >
                  {{ autoCheckUpdates ? "开启" : "关闭" }}
                </button>
              </div>
              <div class="setting-row">
                <span>更新来源</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: updateSource === 'auto' }"
                    @click="setUpdateSource('auto')"
                  >
                    自动择优</button
                  ><button
                    :class="{ active: updateSource === 'gitee' }"
                    @click="setUpdateSource('gitee')"
                  >
                    Gitee 镜像</button
                  ><button
                    :class="{ active: updateSource === 'github' }"
                    @click="setUpdateSource('github')"
                  >
                    GitHub 官方
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>
                  当前版本 v0.1.0
                  <template v-if="updateInfo?.has_update">
                    · 可更新至 v{{ updateInfo.latest_version }}
                  </template>
                  <template v-else-if="updateInfo">
                    · 已是最新
                  </template>
                </span>
                <div class="row-actions">
                  <button
                    type="button"
                    class="text-button"
                    @click="openUpdateDialog"
                  >
                    更新说明
                  </button>
                  <button
                    type="button"
                    class="shortcut-button"
                    :disabled="updateChecking"
                    @click="checkUpdatesNow({ openDialog: true })"
                  >
                    {{ updateChecking ? "检查中…" : "检查更新" }}
                  </button>
                </div>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 1"
            ><h2>皮肤</h2>
            <div class="skin-row">
              <button
                v-for="(n, i) in skinNames"
                :key="n"
                class="skin-option"
                :class="{ active: skin === n }"
                @click="setSkin(n)"
              >
                <i
                  :style="{
                    '--skin-a': themeColors[i][0],
                    '--skin-b': themeColors[i][1],
                  }"
                /><span>{{ n }}</span
                ><Check v-if="skin === n" />
              </button>
            </div>
            <h2>颜色模式</h2>
            <div class="mode-row">
              <button
                :class="{ active: initialTheme === 'light' }"
                @click="setTheme('light')"
              >
                <Sun />浅色</button
              ><button
                :class="{ active: initialTheme === 'dark' }"
                @click="setTheme('dark')"
              >
                <Moon />深色</button
              ><button
                :class="{ active: initialTheme === 'system' }"
                @click="setTheme('system')"
              >
                <Monitor />跟随系统
              </button>
            </div>
            <h2>窗口外观</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>窗口圆角</span>
                <div class="range-row">
                  <input
                    v-model.number="corner"
                    type="range"
                    min="0"
                    max="100"
                    @input="applyTheme()"
                    @change="
                      api.settingsSet('corner', String(corner));
                      applyTheme();
                    "
                  /><span>{{ corner }}%</span>
                </div>
              </div>
              <div class="setting-row">
                <span>窗口透明度</span>
                <div class="range-row">
                  <input
                    v-model.number="windowOpacity"
                    type="range"
                    min="35"
                    max="100"
                    @input="onOpacityInput"
                    @change="onOpacityChange"
                  /><span>{{ windowOpacity }}%</span>
                </div>
              </div>
              <div class="setting-row">
                <span>磨砂玻璃效果</span>
                <button
                  class="switch-button"
                  :aria-pressed="frostedGlass"
                  @click="toggleFrostedGlass"
                >
                  {{ frostedGlass ? "开启" : "关闭" }}
                </button>
              </div>
              <div class="setting-row">
                <span>界面标题栏</span><span>使用闪启自绘标题栏</span>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 2"
            ><h2>分类栏</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>布局</span><span>左侧（A 方案）</span>
              </div>
              <div class="setting-row">
                <span>显示模式</span
                ><button
                  class="text-button"
                  @click="
                    collapsed = !collapsed;
                    screen = 'home';
                  "
                >
                  {{ collapsed ? "仅图标" : "图标与名称" }} · 立即预览
                </button>
              </div>
              <div class="setting-row">
                <span>侧栏切换方式</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: sidebarSwitchMode === 'click' }"
                    @click="setSidebarSwitchMode('click')"
                  >
                    点击切换</button
                  ><button
                    :class="{ active: sidebarSwitchMode === 'hover' }"
                    @click="setSidebarSwitchMode('hover')"
                  >
                    悬停切换
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>记住上次分类</span>
                <button
                  class="switch-button"
                  :aria-pressed="rememberLastCategory"
                  @click="toggleRememberLastCategory"
                >
                  {{ rememberLastCategory ? "开启" : "关闭" }}
                </button>
              </div>
            </div>
            <h2>分类管理</h2>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newCategoryName"
                  maxlength="40"
                  placeholder="输入新分类名称…"
                  @keydown.enter.prevent="addCategory"
                />
                <button class="primary-button" @click="addCategory">
                  <Plus />新建分类
                </button>
              </div>
              <div
                v-for="(cat, idx) in userCategories"
                :key="cat"
                class="setting-row category-manage-row"
                :data-settings-category-index="idx"
                :class="{
                  'reordering-source':
                    reorderingCategory?.mode === 'settings' &&
                    reorderingCategory.fromIndex === idx,
                  'reorder-before':
                    reorderingCategory?.mode === 'settings' &&
                    reorderingCategoryTargetIndex === idx &&
                    reorderingCategory.fromIndex > idx,
                  'reorder-after':
                    reorderingCategory?.mode === 'settings' &&
                    reorderingCategoryTargetIndex === idx &&
                    reorderingCategory.fromIndex < idx,
                }"
                @pointerdown="onSettingsCategoryPointerDown(idx, $event)"
              >
                <template v-if="renamingCategory === cat">
                  <input
                    v-model="renameCategoryInput"
                    maxlength="40"
                    class="inline-input"
                    @keydown.enter.prevent="confirmRenameCategory(cat)"
                    @keydown.esc="renamingCategory = null"
                  />
                  <div class="row-actions">
                    <button
                      class="text-button"
                      @click="confirmRenameCategory(cat)"
                    >
                      保存
                    </button>
                    <button
                      class="text-button muted-btn"
                      @click="renamingCategory = null"
                    >
                      取消
                    </button>
                  </div>
                </template>
                <template v-else>
                  <span class="category-manage-label"
                    ><span class="drag-handle" title="拖动调整顺序">⋮⋮</span
                    >{{ cat }}</span
                  >
                  <div class="row-actions">
                    <button
                      class="text-button"
                      @click="startRenameCategory(cat)"
                    >
                      重命名
                    </button>
                    <button
                      v-if="cat !== '常用收藏'"
                      class="text-button danger-btn"
                      @click="deleteCategory(cat)"
                    >
                      删除
                    </button>
                  </div>
                </template>
              </div>
            </div>
            <p class="note">
              在上方列表中直接按住分类行拖动即可调整顺序；在主窗口左侧分类栏中长按分类也可拖动排序。
            </p></template
          >
          <template v-else-if="settingsTab === 3"
            ><h2>项目布局</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>排列方式</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: layout === 'grid' }"
                    @click="setLayout('grid')"
                  >
                    <LayoutGrid />平铺</button
                  ><button
                    :class="{ active: layout === 'list' }"
                    @click="setLayout('list')"
                  >
                    <List />列表</button
                  ><button
                    :class="{ active: layout === 'cover' }"
                    @click="setLayout('cover')"
                  >
                    <PanelsTopLeft />封面
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>平铺图标大小</span>
                <div class="range-row">
                  <input
                    v-model.number="gridIconSize"
                    type="range"
                    min="28"
                    max="76"
                    step="2"
                    @input="onGridIconSizeInput"
                    @change="onGridIconSizeChange"
                  /><span>{{ gridIconSize }}px</span>
                </div>
              </div>
              <div class="setting-row">
                <span>打开方式</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: openMode === 'dblclick' }"
                    @click="setOpenMode('dblclick')"
                  >
                    双击打开</button
                  ><button
                    :class="{ active: openMode === 'click' }"
                    @click="setOpenMode('click')"
                  >
                    单击打开
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>打开后隐藏主窗口</span>
                <button
                  class="switch-button"
                  :aria-pressed="hideMainOnLaunch"
                  @click="toggleHideMainOnLaunch"
                >
                  {{ hideMainOnLaunch ? "开启" : "关闭" }}
                </button>
              </div>
              <div class="setting-row">
                <span>无效项目检查</span>
                <button class="shortcut-button" @click="runInvalidItemCheck">
                  立即检查
                </button>
              </div>
            </div>
            <div v-if="invalidItems !== null" class="setting-card sub-card">
              <div v-if="!invalidItems.length" class="setting-row">
                <span>检查结果</span><span>所有本地启动项均存在且有效</span>
              </div>
              <div
                v-for="bad in invalidItems"
                :key="bad.id"
                class="setting-row"
              >
                <span>{{ bad.name }}</span>
                <span class="path-ellipsis" :title="bad.target">{{
                  bad.target
                }}</span>
              </div>
            </div>
            <h2>本地图标库目录</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>已配置图标目录</span>
                <div class="row-actions">
                  <button
                    v-if="localIconDirs.length"
                    class="text-button"
                    @click="loadLocalIcons({ reset: true, forceRefresh: true })"
                  >
                    重新扫描
                  </button>
                  <button class="primary-button" @click="addLocalIconDir">
                    <FolderOpen />添加目录…
                  </button>
                </div>
              </div>
              <div v-if="!localIconDirs.length" class="setting-row">
                <span>尚未添加本机图标文件夹</span>
                <span class="muted-text">支持 PNG / WEBP / SVG / ICO / JPG / GIF</span>
              </div>
              <div
                v-for="dir in localIconDirs"
                :key="dir"
                class="setting-row local-icon-dir-row"
              >
                <div class="local-icon-dir-info">
                  <strong>{{ folderDisplayName(dir) }}</strong>
                  <span class="path-ellipsis" :title="dir">{{ dir }}</span>
                </div>
                <div class="row-actions">
                  <span
                    v-if="localIconMissingDirs.includes(dir)"
                    class="dir-missing-badge"
                    >目录不存在</span
                  >
                  <button class="text-button" @click="openLocalIconDir(dir)">
                    打开
                  </button>
                  <button
                    class="text-button danger-btn"
                    @click="removeLocalIconDir(dir)"
                  >
                    移除
                  </button>
                </div>
              </div>
              <div v-if="localIconDirs.length && localIconTotal > 0" class="setting-row">
                <span>已索引图标数量</span>
                <span>共 {{ localIconTotal }} 个（仅读取不修改原文件）</span>
              </div>
            </div>
            <p class="note">
              添加本机图标目录（例如下载到本地的 CraftEcho-Icons、Thiings 或个人图标包）后，在新建/编辑项目时可直接通过「本地图标库」按文件名搜索选用；移除目录仅解除关联，不会删除硬盘上的文件。
            </p></template
          >
          <template v-else-if="settingsTab === 4"
            ><h2>快速搜索</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>快速搜索显示 / 隐藏</span><button
                  class="shortcut-button"
                  @click="beginShortcutRecording('quickSearch')"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === "quickSearch"
                    ? "请按下快捷键…"
                    : shortcutLabel(shortcuts.quickSearch)
                }}</button>
              </div>
              <div class="setting-row">
                <span>完整窗口 / 快速搜索切换</span><button
                  class="shortcut-button"
                  @click="beginShortcutRecording('mainWindow')"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === "mainWindow"
                    ? "请按下快捷键…"
                    : shortcutLabel(shortcuts.mainWindow)
                }}</button>
              </div>
              <div class="setting-row">
                <span>失去焦点时关闭快速搜索</span><button
                  class="switch-button"
                  :aria-pressed="closeQuickOnBlur"
                  @click="toggleCloseQuickOnBlur"
                >{{ closeQuickOnBlur ? "开启" : "关闭" }}</button>
              </div>
              <div v-for="(action, name) in {
                sourceNext: '顺向切换来源',
                sourcePrevious: '反向切换来源',
                expandResults: '展开 / 收起结果',
                closeQuick: '关闭快速搜索',
                openSelected: '打开选中项目',
                moveSelectionUp: '选择上一项',
                moveSelectionDown: '选择下一项',
              }" :key="name" class="setting-row">
                <span>{{ action }}</span><button class="shortcut-button"
                  @click="beginShortcutRecording(name as ShortcutAction)"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === name
                    ? "请按下快捷键…"
                    : shortcutLabel(shortcuts[name as ShortcutAction])
                }}</button>
              </div>
              <div
                v-for="(name, index) in ['项目', '网络', 'Everything', '命令行']"
                :key="name"
                class="setting-row"
              >
                <span>{{ name }}</span><button
                  class="shortcut-button"
                  @click="beginShortcutRecording(index)"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === index
                    ? "请按下快捷键…"
                    : shortcutLabel(shortcuts.sources[index])
                }}</button>
              </div>
              <div class="setting-row">
                <span>Everything 类型</span
                ><span
                  ><kbd>/all</kbd> 全部 · <kbd>/f</kbd> 文件 ·
                  <kbd>/fo</kbd> 文件夹</span
                >
              </div>
            </div>
            <p class="note">
              Everything 通过本机 IPC 即时查询运行中的 Everything 索引；命令行在独立终端窗口（CMD / PowerShell）中执行；网络搜索源可在「网络搜索」设置页管理。
            </p></template
          >
          <template v-else-if="settingsTab === 5"
            ><h2>网络搜索源</h2>
            <p class="note">
              在快速搜索切换到「网络」选项卡，输入关键词或「前缀 + 空格 + 关键词」（如 bd 闪启）即可在浏览器中打开搜索结果。
            </p>
            <div class="setting-card">
              <div
                v-for="engine in webEngines"
                :key="engine.keyword"
                class="setting-row"
              >
                <span><kbd>{{ engine.keyword }}</kbd> {{ engine.name }}</span>
                <div class="row-actions">
                  <button
                    class="text-button"
                    :class="{ 'is-default': defaultWebEngine === engine.keyword }"
                    @click="setDefaultWebEngine(engine.keyword)"
                  >
                    {{ defaultWebEngine === engine.keyword ? "默认" : "设为默认" }}
                  </button>
                  <button
                    class="text-button danger-btn"
                    @click="removeWebEngine(engine.keyword)"
                  >
                    删除
                  </button>
                </div>
              </div>
            </div>
            <h2>添加搜索源</h2>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newEngineKeyword"
                  class="kw-input"
                  maxlength="16"
                  placeholder="前缀如 zh"
                />
                <input
                  v-model="newEngineName"
                  class="name-input"
                  maxlength="30"
                  placeholder="名称如 知乎"
                />
                <input
                  v-model="newEngineUrl"
                  placeholder="https://example.com/search?q={query}"
                  @keydown.enter.prevent="addWebEngine"
                />
                <button class="primary-button" @click="addWebEngine">
                  <Plus />添加
                </button>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 6"
            ><h2>HTTP 代理设置</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>连接方式</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: proxyConfig.mode === 'system' }"
                    @click="
                      proxyConfig.mode = 'system';
                      saveProxyConfig();
                    "
                  >
                    系统代理</button
                  ><button
                    :class="{ active: proxyConfig.mode === 'direct' }"
                    @click="
                      proxyConfig.mode = 'direct';
                      saveProxyConfig();
                    "
                  >
                    不使用代理</button
                  ><button
                    :class="{ active: proxyConfig.mode === 'manual' }"
                    @click="
                      proxyConfig.mode = 'manual';
                      saveProxyConfig();
                    "
                  >
                    手动配置
                  </button>
                </div>
              </div>
              <template v-if="proxyConfig.mode === 'manual'">
                <div class="setting-row">
                  <span>代理主机</span>
                  <input
                    v-model="proxyConfig.host"
                    class="inline-input"
                    placeholder="127.0.0.1"
                    @change="saveProxyConfig"
                  />
                </div>
                <div class="setting-row">
                  <span>代理端口</span>
                  <input
                    v-model.number="proxyConfig.port"
                    class="inline-input"
                    type="number"
                    min="1"
                    max="65535"
                    placeholder="7890"
                    @change="saveProxyConfig"
                  />
                </div>
                <div class="setting-row">
                  <span>用户名（可选）</span>
                  <input
                    v-model="proxyConfig.username"
                    class="inline-input"
                    placeholder="留空表示无需认证"
                    @change="saveProxyConfig"
                  />
                </div>
              </template>
              <div class="setting-row">
                <span>连接测试</span>
                <div class="row-actions">
                  <span v-if="proxyTestStatus" class="status-hint">{{
                    proxyTestStatus
                  }}</span>
                  <button class="shortcut-button" @click="runProxyTest">
                    测试连接
                  </button>
                </div>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 7"
            ><h2>默认浏览器</h2>
            <p class="note">
              打开网址项目或执行网络搜索时，优先使用此处选定的浏览器。
            </p>
            <div class="setting-card">
              <div class="setting-row">
                <span>系统默认浏览器</span>
                <button
                  class="switch-button"
                  :aria-pressed="defaultBrowser === 'system'"
                  @click="setDefaultBrowser('system')"
                >
                  {{ defaultBrowser === "system" ? "当前使用" : "选择" }}
                </button>
              </div>
              <div
                v-for="browser in detectedBrowsers"
                :key="browser.path"
                class="setting-row"
              >
                <span class="stack-cell"
                  ><strong>{{ browser.name }}</strong
                  ><small>{{ browser.path }}</small></span
                >
                <button
                  class="switch-button"
                  :aria-pressed="defaultBrowser === browser.path"
                  @click="setDefaultBrowser(browser.path)"
                >
                  {{ defaultBrowser === browser.path ? "当前使用" : "选择" }}
                </button>
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  ><strong>自定义浏览器</strong
                  ><small
                    v-if="
                      defaultBrowser !== 'system' &&
                      !detectedBrowsers.some((b) => b.path === defaultBrowser)
                    "
                    >{{ defaultBrowser }}</small
                  ></span
                >
                <button class="shortcut-button" @click="pickCustomBrowser">
                  选择程序…
                </button>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 8"
            ><h2>环境变量</h2>
            <p class="note">
              添加后可在项目路径中使用 <kbd>%变量名%</kbd>（例如
              <kbd>%WORK%\文档.txt</kbd>），打开与图标解析时自动展开。
            </p>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newEnvKey"
                  class="kw-input"
                  maxlength="32"
                  placeholder="变量名如 WORK"
                />
                <input
                  v-model="newEnvValue"
                  placeholder="目录或路径值"
                  @keydown.enter.prevent="addEnvVar"
                />
                <button
                  v-if="desktop"
                  class="shortcut-button"
                  @click="pickEnvFolder"
                >
                  选目录…
                </button>
                <button class="primary-button" @click="addEnvVar">
                  <Plus />添加
                </button>
              </div>
              <div v-if="!envVars.length" class="setting-row">
                <span>暂无自定义环境变量</span
                ><span>可直接引用系统环境变量</span>
              </div>
              <div v-for="env in envVars" :key="env.key" class="setting-row">
                <span class="stack-cell"
                  ><kbd>%{{ env.key }}%</kbd><small>{{ env.value }}</small></span
                >
                <button
                  class="text-button danger-btn"
                  @click="removeEnvVar(env.key)"
                >
                  删除
                </button>
              </div>
            </div></template
          >
          <template v-else-if="settingsTab === 9"
            ><h2>本地数据备份</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span class="stack-cell"
                  ><strong>数据目录</strong
                  ><small>{{ dataDirPath || "系统应用数据目录" }}</small></span
                >
                <button class="shortcut-button" @click="openDataDirectory">
                  打开目录
                </button>
              </div>
              <div class="setting-row">
                <span>导出本地备份（项目记录与设置）</span>
                <button class="primary-button" @click="exportBackupFile">
                  导出备份
                </button>
              </div>
              <div class="setting-row">
                <span>从备份文件恢复（恢复前自动保存当前快照）</span>
                <button class="shortcut-button" @click="restoreBackupFile">
                  导入恢复
                </button>
              </div>
            </div>
            <p class="note">
              备份与恢复仅操作启动记录与设置项，不会移动或删除本机原文件。
            </p></template
          >
        </section>
      </div>
      <footer>
        <span>ShineKy 闪启 · 首版开发</span><span class="push" /><button
          class="primary-button"
          @click="screen = 'home'"
        >
          完成
        </button>
      </footer>
    </div>
    <div v-else-if="isQuickWindow || screen === 'quick'" class="quick-backdrop" @click.self="onQuickBackdropClick">
      <div class="window quick-window" @pointerdown.stop>
      <header class="quick-header">
        <img :src="logo" /><strong>快速搜索</strong><span class="push" /><button
          class="icon-button"
          title="搜索快捷键说明"
          @click="showQuickSettings"
        >
          <HelpCircle /></button
        ><button
          class="icon-button"
          title="切换到完整窗口"
          @click="showMainWindow"
        >
          <PanelsTopLeft />
        </button><button
          class="icon-button"
          title="关闭快速搜索"
          @click="closeQuickSearch"
        >
          <X />
        </button>
      </header>
      <section class="quick-content">
        <div class="quick-input">
          <Search /><input
            id="quick-input"
            v-model="panelSearch"
            :placeholder="
              quickSource === 0
                ? '搜索闪启项目…'
                : quickSource === 2
                  ? '搜索 Everything 文件： /all /f /fo …'
                  : quickSource === 1
                    ? '输入网络搜索关键词…'
                    : '输入命令…'
            "
          /><span v-if="quickSource === 2" class="parameter-help"
            >/all 全部 · /f 文件 · /fo 文件夹</span
          >
        </div>
        <div class="quick-tabs">
          <button
            v-for="(n, i) in ['项目', '网络', 'Everything', '命令行']"
            :class="{ active: quickSource === i }"
            :title="shortcutLabel(shortcuts.sources[i])"
            @keydown="recordShortcut"
            @click="quickSource = i"
            @contextmenu.prevent="beginShortcutRecording(i)"
          >
            {{ shortcutRecording === i ? "按快捷键" : n }}</button><span class="quick-count push"
            ><template v-if="quickSource === 0">{{ quickResults.length }} 项</template
            ><template v-else-if="quickSource === 2">{{
              everythingTotal > everythingItems.length
                ? `${everythingItems.length} / ${everythingTotal} 项`
                : `${everythingItems.length} 项`
            }}</template
            ><template v-else-if="quickSource === 1">{{
              webSearchCandidates.length
            }} 源</template
            ><template v-else>{{
              terminalShell === "powershell" ? "PowerShell" : "CMD"
            }}</template></span
          >
        </div>
        <template v-if="quickSource === 0"
          ><button
            v-for="(x, i) in quickResults.slice(0, 8)"
            :key="x.id"
            class="quick-result"
            :class="{ active: quickIndex === i, launching: launchingItemId === x.id }"
            @click="open(x)"
            @pointerenter="quickIndex = i"
            @focus="quickIndex = i"
          >
            <span
              class="quick-icon-box"
              :class="{ 'has-native-icon': Boolean(x.icon) }"
              ><img
                v-if="x.icon"
                :src="x.icon"
                :alt="x.name"
                class="quick-icon"
                draggable="false"
              /><Globe v-else-if="makeIcon(x) === '网址'" /><Folder
                v-else-if="makeIcon(x) === '文件夹'" /><AppWindow
                v-else-if="makeIcon(x) === '应用'" /><NotebookPen
                v-else-if="makeIcon(x) === '图片'" /><Files v-else /></span
            ><strong>{{
              x.name
            }}</strong
            ><small>{{ x.target }}</small>
          </button>
          <p v-if="!quickResults.length" class="empty-tip">
            {{
              items.length ? "没有匹配项目" : "尚无项目；先从主窗口添加启动项。"
            }}
          </p></template
        ><template v-else-if="quickSource === 2"
          ><div class="quick-kind">
            <span>{{
              everythingLoading
                ? "正在查询 Everything…"
                : everythingAvailable
                  ? "Everything 本机索引"
                  : "Everything 未连接"
            }}</span><button
              :class="{ active: panelSearch.startsWith('/all') }"
              @click="setQuickType('全部')"
            >
              /all</button
            ><button
              :class="{ active: panelSearch.startsWith('/f ') }"
              @click="setQuickType('文件')"
            >
              /f</button
            ><button
              :class="{ active: panelSearch.startsWith('/fo') }"
              @click="setQuickType('文件夹')"
            >
              /fo
            </button>
          </div>
          <button
            v-for="(x, i) in everythingItems.slice(0, quickExpanded ? 100 : 6)"
            :key="x.full_path"
            class="quick-result"
            :class="{ active: quickIndex === i }"
            @click="openEverythingItem(x)"
            @pointerenter="quickIndex = i"
            @focus="quickIndex = i"
            @contextmenu.prevent="revealEverythingItem(x)"
          >
            <span class="quick-icon-box"
              ><Folder v-if="everythingIconKind(x) === '文件夹'" /><AppWindow
                v-else-if="everythingIconKind(x) === '应用'" /><NotebookPen
                v-else-if="everythingIconKind(x) === '图片'" /><Files v-else /></span
            ><strong>{{ x.name }}</strong
            ><small>{{ x.path || x.full_path }}</small></button
          ><button
            v-if="everythingItems.length > 6"
            class="ghost-button"
            @click="quickExpanded = !quickExpanded"
          >
            {{ quickExpanded ? "收起" : "展开全部结果" }} <kbd>F3</kbd>
          </button>
          <p v-if="!everythingItems.length && !everythingLoading" class="empty-tip">
            {{
              everythingMessage
                ? everythingMessage
                : panelSearch.replace(/^\/(all|fo|f)\s*/i, "").trim()
                  ? "未在 Everything 索引中找到匹配项"
                  : "Everything 已就绪；输入关键词即时检索本机文件与文件夹（右键结果可定位目录）。"
            }}
          </p></template
        >
        <template v-else-if="quickSource === 1">
          <button
            v-for="(engine, i) in webSearchCandidates"
            :key="engine.keyword"
            class="quick-result"
            :class="{ active: quickIndex === i }"
            @click="runWebSearch(engine)"
            @pointerenter="quickIndex = i"
            @focus="quickIndex = i"
          >
            <span class="quick-icon-box"><Globe /></span>
            <strong
              >{{ engine.name
              }}<template v-if="engine.query">
                · {{ engine.query }}</template
              ></strong
            >
            <small>前缀 {{ engine.keyword }}</small>
          </button>
          <p v-if="!panelSearch.trim()" class="empty-tip">
            输入关键词后按 Enter 在浏览器打开搜索，支持前缀如 bd / g / gh + 空格。
          </p>
        </template>
        <template v-else>
          <div class="quick-kind">
            <span>终端执行（独立可见窗口）</span
            ><button
              :class="{ active: terminalShell === 'cmd' }"
              @click="terminalShell = 'cmd'"
            >
              CMD</button
            ><button
              :class="{ active: terminalShell === 'powershell' }"
              @click="terminalShell = 'powershell'"
            >
              PowerShell</button
            ><button
              :class="{ active: terminalKeepOpen }"
              @click="terminalKeepOpen = !terminalKeepOpen"
            >
              {{ terminalKeepOpen ? "执行后保留窗口" : "执行后自动关闭" }}
            </button>
          </div>
          <button
            v-for="(cand, i) in terminalCandidates"
            :key="`${cand.isCurrent ? 'cur' : 'hist'}-${cand.command}`"
            class="quick-result"
            :class="{ active: quickIndex === i }"
            @click="executeTerminalCommand(cand.command)"
            @pointerenter="quickIndex = i"
            @focus="quickIndex = i"
          >
            <span class="quick-icon-box"><Command /></span
            ><strong>{{ cand.command }}</strong
            ><small>{{
              cand.isCurrent
                ? `${terminalShell === "powershell" ? "PowerShell" : "CMD"} · 按 Enter 运行`
                : "最近命令 · 按 Enter 再次运行"
            }}</small>
          </button>
          <p v-if="!terminalCandidates.length" class="empty-tip">
            输入命令后按 Enter 在独立终端窗口中执行（例如 ipconfig、whoami、dir）。
          </p>
        </template>
      </section>
      <footer>
        <kbd>{{ shortcutLabel(shortcuts.moveSelectionUp) }} / {{ shortcutLabel(shortcuts.moveSelectionDown) }} 选择</kbd><kbd>{{ shortcutLabel(shortcuts.openSelected) }} 打开</kbd><kbd>{{ shortcutLabel(shortcuts.sourceNext) }} 切来源</kbd
        ><kbd>{{ shortcutLabel(shortcuts.closeQuick) }} 关闭</kbd><span class="push" /><button
          @click="showQuickSettings"
        >
          设置
        </button>
      </footer>
      </div>
    </div>
    <div v-if="addDialogOpen" class="modal-backdrop" @click.self="closeAdd">
      <section
        class="sheet item-editor-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="add-title"
        @keydown.esc="closeAdd"
      >
        <form @submit.prevent="saveItem">
          <header class="sheet-head">
            <strong id="add-title">{{
              editingItemId !== null ? "编辑项目" : "添加项目"
            }}</strong
            ><button
              type="button"
              class="icon-button"
              aria-label="关闭"
              @click="closeAdd"
            >
              <X />
            </button>
          </header>
          <div class="quick-tabs">
            <button
              type="button"
              v-for="kind in addKinds"
              :key="kind"
              :class="{ active: addType === kind }"
              :disabled="
                (kind === '文件' && !desktop) || (kind === '文件夹' && !desktop)
              "
              @click="addType = kind"
            >
              {{ kind }}
            </button>
          </div>
          <label
            >显示名称<input
              v-model="addName"
              maxlength="180"
              placeholder="例如：工作文档"
              autocomplete="off"
          /></label>
          <p v-if="!desktop && addType !== '网址'" class="note">
            浏览器预览不能访问本机文件和文件夹；请在 Windows 桌面客户端中选择。
          </p>
          <label v-if="addType !== '网址'"
            >{{ addType === "文件夹" ? "文件夹路径" : "文件路径" }}
            <div class="actions">
              <input
                v-model="addTarget"
                maxlength="4096"
                placeholder="选择本地目标"
              /><button type="button" class="primary-button" @click="addBrowse">
                选择…
              </button>
            </div></label
          ><label v-else
            >网址
            <div class="actions">
              <input
                v-model="addTarget"
                maxlength="4096"
                placeholder="https://example.com"
                @keydown.enter.prevent="saveItem"
              /><button
                type="button"
                class="primary-button"
                :disabled="fetchingSiteMeta"
                @click="fetchWebsiteInfo"
              >
                {{ fetchingSiteMeta ? "获取中…" : "获取标题与图标" }}
              </button>
            </div>
            <button
              v-if="fetchedSiteTitle && fetchedSiteTitle !== addName.trim()"
              type="button"
              class="text-button title-suggestion"
              @click="addName = fetchedSiteTitle"
            >
              采用网页标题：{{ fetchedSiteTitle }}
            </button></label
          ><label
            >所属分类<select v-model="itemCategory">
              <option v-for="c in userCategories" :key="c">
                {{ c }}
              </option>
            </select></label
          >
          <div class="icon-picker-box">
            <div class="icon-picker-head">
              <span class="icon-preview-box" :class="{ 'has-native-icon': Boolean(addPreviewIcon) }">
                <img
                  v-if="addPreviewIcon"
                  :src="addPreviewIcon"
                  alt="图标预览"
                  class="native-icon"
                  draggable="false"
                />
                <Globe v-else-if="addType === '网址'" />
                <Folder v-else-if="addType === '文件夹'" />
                <Files v-else />
              </span>
              <div class="icon-picker-meta">
                <strong>项目图标</strong>
                <span>{{
                  addCustomIcon
                    ? "已选用自定义图标"
                    : addType === "网址"
                      ? "当前使用默认网站图标"
                      : addType === "文件夹"
                        ? "当前使用默认文件夹图标"
                        : "当前使用默认提取图标"
                }}</span>
              </div>
              <button
                v-if="addCustomIcon"
                type="button"
                class="icon-reset-btn"
                @click="
                  addCustomIcon = null;
                  localIconSelectedPath = null;
                "
              >
                恢复默认
              </button>
            </div>
            <div class="icon-picker-actions">
              <button
                type="button"
                :class="{ active: lobePickerOpen }"
                @click="toggleLobePicker"
              >
                Lobe 图标库
              </button>
              <button
                v-if="desktop"
                type="button"
                :class="{ active: withIconsPickerOpen }"
                @click="toggleWithIconsPicker"
              >
                WithIcons 库
              </button>
              <button
                v-if="desktop"
                type="button"
                :class="{ active: localIconPickerOpen }"
                @click="toggleLocalIconPicker"
              >
                本地图标库
              </button>
              <button
                v-if="desktop"
                type="button"
                @click="pickCustomIconFile"
              >
                自选图标/图片…
              </button>
            </div>
            <div v-if="localIconPickerOpen" class="lobe-picker-panel">
              <div v-if="!localIconDirs.length" class="local-icon-empty">
                <p>
                  尚未配置本地图标库目录。选择一个包含 PNG / WEBP / SVG / ICO 的本机文件夹即可直接搜索选用（自动递归扫描子目录，不复制不修改原文件）。
                </p>
                <button
                  type="button"
                  class="primary-button"
                  @click="addLocalIconDir"
                >
                  <FolderOpen />选择本地图标文件夹…
                </button>
              </div>
              <template v-else>
                <div class="lobe-picker-bar">
                  <div class="local-icon-bar-top">
                    <input
                      v-model="localIconSearch"
                      placeholder="按文件名或子目录搜索本地图标…"
                      class="lobe-search-input"
                      @keydown.enter.prevent
                    />
                    <button
                      type="button"
                      class="text-button"
                      title="添加更多本地图标文件夹"
                      @click="addLocalIconDir"
                    >
                      + 目录
                    </button>
                    <button
                      type="button"
                      class="text-button"
                      title="重新扫描本地图标文件夹"
                      @click="loadLocalIcons({ reset: true, forceRefresh: true })"
                    >
                      刷新
                    </button>
                  </div>
                  <div
                    v-if="localIconSources.length > 1"
                    class="lobe-style-tabs local-source-tabs"
                  >
                    <button
                      type="button"
                      :class="{ active: localIconSourceFilter === '全部' }"
                      @click="localIconSourceFilter = '全部'"
                    >
                      全部
                    </button>
                    <button
                      v-for="src in localIconSources"
                      :key="src"
                      type="button"
                      :class="{ active: localIconSourceFilter === src }"
                      @click="localIconSourceFilter = src"
                    >
                      {{ src }}
                    </button>
                  </div>
                </div>
                <div v-if="localIconMissingDirs.length" class="local-icon-warn">
                  部分已配置目录当前不可访问：{{
                    localIconMissingDirs.map(folderDisplayName).join("、")
                  }}
                </div>
                <div v-if="localIconLoading" class="icon-picker-tip">
                  正在扫描本地图标库目录…
                </div>
                <div
                  v-else-if="!localIconItems.length"
                  class="icon-picker-tip"
                >
                  {{
                    localIconSearch.trim()
                      ? "未找到匹配的本地图标，请尝试其他关键词"
                      : "所选目录下未发现 PNG / WEBP / SVG / ICO / JPG / GIF 图标文件"
                  }}
                </div>
                <template v-else>
                  <div class="icon-grid-picker lobe-grid">
                    <button
                      v-for="item in localIconItems"
                      :key="item.path"
                      type="button"
                      class="icon-swatch"
                      :class="{
                        active:
                          Boolean(addCustomIcon) &&
                          localIconSelectedPath === item.path,
                      }"
                      :title="`${item.source_dir} / ${item.rel_path}`"
                      @click="selectLocalIcon(item)"
                    >
                      <img
                        :src="item.data_url"
                        :alt="item.name"
                        loading="lazy"
                        draggable="false"
                      />
                      <small>{{ item.name }}</small>
                    </button>
                  </div>
                  <div class="lobe-picker-foot">
                    <span>
                      已显示 {{ localIconItems.length }} / {{ localIconMatched }}
                      个匹配（共 {{ localIconTotal }} 个本地图标）
                    </span>
                    <button
                      v-if="localIconHasMore"
                      type="button"
                      class="text-button"
                      :disabled="localIconLoadingMore"
                      @click="loadLocalIcons({ reset: false, forceRefresh: false })"
                    >
                      {{ localIconLoadingMore ? "加载中…" : "加载更多" }}
                    </button>
                  </div>
                </template>
              </template>
            </div>
            <div v-if="withIconsPickerOpen" class="lobe-picker-panel">
              <div class="lobe-picker-bar">
                <div class="local-icon-bar-top">
                  <input
                    v-model="withIconsSearch"
                    placeholder="搜索 1,200 图标（英文名/分类中文，如 rocket、火箭、folder、ai）…"
                    class="lobe-search-input"
                    @keydown.enter.prevent
                  />
                  <select
                    v-model="withIconsCategory"
                    class="withicons-select"
                    title="按图标分类筛选"
                  >
                    <option value="全部">
                      全部分类 ({{ withIconsMeta?.total_icons || 1200 }})
                    </option>
                    <option
                      v-for="cat in withIconsMeta?.categories || []"
                      :key="cat.id"
                      :value="cat.id"
                    >
                      {{ cat.label_zh }} ({{ cat.count }})
                    </option>
                  </select>
                </div>
                <div class="withicons-style-row">
                  <div class="lobe-style-tabs local-source-tabs">
                    <button
                      v-for="st in withIconsQuickStyleList"
                      :key="st.name"
                      type="button"
                      :class="{ active: withIconsStyle === st.name }"
                      :title="`${st.title} (${st.label_zh})`"
                      @click="withIconsStyle = st.name"
                    >
                      {{ st.label_zh }}
                    </button>
                  </div>
                  <select
                    v-model="withIconsStyle"
                    class="withicons-select"
                    title="切换全部 34 种风格"
                  >
                    <optgroup
                      v-for="grp in withIconsStyleGroups"
                      :key="grp.group"
                      :label="grp.group"
                    >
                      <option
                        v-for="st in grp.items"
                        :key="st.name"
                        :value="st.name"
                      >
                        {{ st.title }} · {{ st.label_zh }}
                      </option>
                    </optgroup>
                  </select>
                </div>
                <div v-if="!withIconsStylePalette" class="lobe-style-tabs">
                  <button
                    type="button"
                    :class="{ active: withIconsMonoMode === 'auto' }"
                    @click="withIconsMonoMode = 'auto'"
                  >
                    自动卡片
                  </button>
                  <button
                    type="button"
                    :class="{ active: withIconsMonoMode === 'dark' }"
                    @click="withIconsMonoMode = 'dark'"
                  >
                    深底白标
                  </button>
                  <button
                    type="button"
                    :class="{ active: withIconsMonoMode === 'transparent' }"
                    @click="withIconsMonoMode = 'transparent'"
                  >
                    透明纯标
                  </button>
                </div>
              </div>
              <div v-if="withIconsLoading" class="icon-picker-tip">
                正在加载 WithIcons（{{ withIconsCurrentStyleLabel }}）…
              </div>
              <div v-else-if="!withIconsItems.length" class="icon-picker-tip">
                未找到匹配的 WithIcons 图标，请尝试其他关键词或分类
              </div>
              <template v-else>
                <div class="icon-grid-picker lobe-grid">
                  <button
                    v-for="item in withIconsItems"
                    :key="`${item.style}-${item.name}-${withIconsMonoMode}`"
                    type="button"
                    class="icon-swatch"
                    :class="{
                      active:
                        addCustomIcon ===
                        buildWithIconDataUrl(item, withIconsMonoMode),
                    }"
                    :title="`${item.name} · ${item.category_zh} (${item.style})`"
                    @click="selectWithIcon(item)"
                  >
                    <img
                      :src="buildWithIconDataUrl(item, withIconsMonoMode)"
                      :alt="item.name"
                      loading="lazy"
                      draggable="false"
                    />
                    <small>{{ item.name }}</small>
                  </button>
                </div>
                <div class="lobe-picker-foot">
                  <span>
                    已显示 {{ withIconsItems.length }} / {{ withIconsMatched }}
                    个匹配（{{ withIconsCurrentStyleLabel }} · 共
                    {{ withIconsMeta?.total_styles || 34 }} 风格
                    {{ withIconsMeta?.total_variants || 40800 }} 图标）
                  </span>
                  <button
                    v-if="withIconsHasMore"
                    type="button"
                    class="text-button"
                    :disabled="withIconsLoadingMore"
                    @click="loadWithIcons({ reset: false })"
                  >
                    {{ withIconsLoadingMore ? "加载中…" : "加载更多" }}
                  </button>
                </div>
              </template>
            </div>
            <div v-if="lobePickerOpen" class="lobe-picker-panel">
              <div class="lobe-picker-bar">
                <input
                  v-model="lobeSearch"
                  placeholder="搜索 360 个 Lobe 图标（如 openai、deepseek、cursor、通义）…"
                  class="lobe-search-input"
                  @keydown.enter.prevent
                />
                <div class="lobe-style-tabs">
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'auto' }"
                    @click="lobeStyle = 'auto'"
                  >
                    自动卡片
                  </button>
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'dark' }"
                    @click="lobeStyle = 'dark'"
                  >
                    深底白标
                  </button>
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'transparent' }"
                    @click="lobeStyle = 'transparent'"
                  >
                    透明纯标
                  </button>
                </div>
              </div>
              <div v-if="lobeIconsLoading" class="icon-picker-tip">
                正在加载离线 Lobe 图标库…
              </div>
              <template v-else>
                <div class="icon-grid-picker lobe-grid">
                  <button
                    v-for="entry in filteredLobeIcons"
                    :key="`${entry.id}-${lobeStyle}`"
                    type="button"
                    class="icon-swatch"
                    :class="{
                      active:
                        addCustomIcon ===
                        buildLobeIconDataUrl(entry, lobeStyle),
                    }"
                    :title="`${entry.name} (${entry.id})`"
                    @click="selectLobeIcon(entry)"
                  >
                    <img
                      :src="buildLobeIconDataUrl(entry, lobeStyle)"
                      :alt="entry.name"
                      loading="lazy"
                      draggable="false"
                    />
                    <small>{{ entry.name }}</small>
                  </button>
                </div>
                <div class="lobe-picker-foot">
                  <span>
                    共 {{ totalLobeMatches }} 个匹配（内置离线 Lobe Icons）
                  </span>
                  <button
                    v-if="!lobeSearch.trim() && !lobeShowAll && totalLobeMatches > 48"
                    type="button"
                    class="text-button"
                    @click="lobeShowAll = true"
                  >
                    展开全部 {{ totalLobeMatches }} 个
                  </button>
                </div>
              </template>
            </div>
            <div
              v-if="iconCandidateGroups.length > 1"
              class="icon-group-tabs"
            >
              <button
                type="button"
                :class="{ active: iconGroupFilter === '全部' }"
                @click="iconGroupFilter = '全部'"
              >
                全部 ({{ allIconCandidates.length }})
              </button>
              <button
                v-for="group in iconCandidateGroups"
                :key="group"
                type="button"
                :class="{ active: iconGroupFilter === group }"
                @click="iconGroupFilter = group"
              >
                {{ group }}
              </button>
            </div>
            <div v-if="iconCandidatesLoading" class="icon-picker-tip">
              正在提取可用图标…
            </div>
            <div
              v-else-if="filteredIconCandidates.length || addType === '网址' || addType === '文件夹'"
              class="icon-grid-picker"
            >
              <button
                type="button"
                class="icon-swatch"
                :class="{ active: !addCustomIcon }"
                title="使用本软件默认图标"
                @click="
                  addCustomIcon = null;
                  localIconSelectedPath = null;
                "
              >
                <Globe v-if="addType === '网址'" />
                <Folder v-else-if="addType === '文件夹'" />
                <Files v-else />
                <small>默认</small>
              </button>
              <button
                v-for="cand in filteredIconCandidates"
                :key="cand.id"
                type="button"
                class="icon-swatch"
                :class="{ active: addCustomIcon === cand.data_url }"
                :title="`${cand.group} · ${cand.label}`"
                @click="
                  addCustomIcon = cand.data_url;
                  localIconSelectedPath = null;
                "
              >
                <img :src="cand.data_url" :alt="cand.label" draggable="false" />
                <small>{{ cand.label }}</small>
              </button>
            </div>
            <div v-if="addType === '网址'" class="badge-builder">
              <div class="badge-builder-row">
                <span>文字图标</span>
                <input
                  v-model="badgeText"
                  maxlength="4"
                  placeholder="首字/词组"
                  class="badge-text-input"
                  @input="onBadgeTextInput"
                />
                <input
                  v-model="badgeColor"
                  type="color"
                  class="badge-color-input"
                  title="自定义背景颜色"
                  @input="applyGeneratedBadgeIcon()"
                />
                <button
                  type="button"
                  class="text-button"
                  @click="applyGeneratedBadgeIcon()"
                >
                  应用文字图标
                </button>
              </div>
              <div class="badge-color-row">
                <button
                  v-for="c in badgeColorPresets"
                  :key="c"
                  type="button"
                  class="color-dot"
                  :class="{ active: badgeColor.toLowerCase() === c }"
                  :style="{ background: c }"
                  :title="c"
                  @click="applyGeneratedBadgeIcon(c)"
                />
              </div>
            </div>
          </div>
          <p>只保存启动入口；移除记录不会删除原文件。</p>
          <div class="actions">
            <button type="button" @click="closeAdd">取消</button
            ><button class="primary-button" type="submit">
              {{ editingItemId !== null ? "保存修改" : "保存项目" }}
            </button>
          </div>
        </form>
      </section>
    </div>
    <div
      v-if="contextMenu"
      class="context-menu"
      :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }"
      @pointerdown.stop
    >
      <button
        v-if="contextMenu.item.kind === '文件'"
        @click="runItemAsAdmin(contextMenu.item)"
      >
        <Shield />以管理员身份运行(A)
      </button>
      <button
        v-if="contextMenu.item.kind === '文件'"
        @click="openItemWithDialog(contextMenu.item)"
      >
        <ExternalLink />打开方式(W)
      </button>
      <button
        v-if="contextMenu.item.kind !== '网址'"
        @click="revealItemLocation(contextMenu.item)"
      >
        <FolderOpen />打开文件所在位置(F)
      </button>
      <button
        v-if="contextMenu.item.kind !== '网址'"
        @click="openItemExplorerMenu(contextMenu.item)"
      >
        <MoreHorizontal />资源管理器菜单(X)
      </button>
      <button @click="copyItemTarget(contextMenu.item)">
        <Copy />{{
          contextMenu.item.kind === "网址" ? "复制网址(C)" : "复制完整路径(C)"
        }}
      </button>
      <button @click="createItemDesktopShortcut(contextMenu.item)">
        <Link2 />创建桌面快捷方式(S)
      </button>
      <hr />
      <button
        @click="
          closeContextMenu();
          add();
        "
      >
        <Plus />新建项目(N)
      </button>
      <button @click="sortCurrentCategoryByName">
        <ArrowDownAZ />按名称排序(R)
      </button>
      <button @click="editItem(contextMenu.item)">
        <PenTool />编辑项目信息(E)
      </button>
      <button @click="editItem(contextMenu.item)">
        <Layers />更换图标
      </button>
      <hr />
      <button
        class="danger-item"
        @click="
          const targetItem = contextMenu.item;
          closeContextMenu();
          remove(targetItem);
        "
      >
        <Trash2 />删除
      </button>
    </div>
    <div
      v-if="aboutDialogOpen"
      class="modal-backdrop"
      @click.self="aboutDialogOpen = false"
    >
      <section
        class="sheet about-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="about-title"
      >
        <header class="sheet-head">
          <strong id="about-title">关于 ShineKy 闪启</strong
          ><button
            class="icon-button"
            type="button"
            @click="aboutDialogOpen = false"
          >
            <X />
          </button>
        </header>
        <div class="about-hero">
          <img :src="logo" alt="ShineKy" class="about-logo" />
          <div class="about-hero-meta">
            <div class="about-name-row">
              <strong>ShineKy 闪启</strong>
              <span class="about-ver">v0.1.0 · 免安装版</span>
            </div>
            <p class="about-sub">
              轻量、现代、本地优先的 Windows 快速启动器。
            </p>
            <span class="about-copy"
              >© 2026 Wendell Dai · GNU GPL-3.0 开源协议</span
            >
          </div>
          <button
            type="button"
            class="about-action-btn"
            @click="exitShineKy"
          >
            <Power />退出闪启
          </button>
        </div>
        <div class="about-section-title">项目、声明与协议</div>
        <div class="about-list">
          <div class="about-card">
            <div class="about-card-row">
              <RefreshCw class="about-card-icon" />
              <div class="about-card-body">
                <strong>
                  在线更新与更新说明
                  <span v-if="updateInfo?.has_update" class="update-inline-tag">
                    新版本 v{{ updateInfo.latest_version }}
                  </span>
                </strong>
                <span>{{
                  updateInfo?.has_update
                    ? `检测到新版本 v${updateInfo.latest_version}，支持 SHA-256 校验后自动替换免安装程序。`
                    : updateInfo
                      ? `当前已是最新版本 v${updateInfo.current_version}，可随时查看各版本更新说明。`
                      : "从 GitHub Releases 检查新版本并阅读完整更新说明。"
                }}</span>
              </div>
              <div class="about-card-actions">
                <button
                  type="button"
                  class="about-action-btn"
                  @click="openUpdateDialog"
                >
                  更新说明
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  :disabled="updateChecking"
                  @click="checkUpdatesNow({ openDialog: true })"
                >
                  {{ updateChecking ? "检查中…" : "检查更新" }}
                </button>
              </div>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <FileText class="about-card-icon" />
              <div class="about-card-body">
                <strong>诊断信息</strong>
                <span>复制当前版本、主题外观、项目与分类数量及本机数据目录。</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="copyDiagnosticInfo"
              >
                <Copy />复制诊断信息
              </button>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <FolderOpen class="about-card-icon" />
              <div class="about-card-body">
                <strong>本地数据与隐私声明</strong>
                <span>所有启动项、分类、自定义图标与设置均仅保存在本机 SQLite，移除项目不删除原文件。</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="openDataDirectory"
              >
                打开数据目录
              </button>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <Shield class="about-card-icon" />
              <div class="about-card-body">
                <strong>GNU GPL-3.0 开源协议与免责声明</strong>
                <span>ShineKy 闪启依据 GNU General Public License v3.0 开源发布，版权归 Wendell Dai 所有。</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="aboutLicenseExpanded = !aboutLicenseExpanded"
              >
                {{ aboutLicenseExpanded ? "收起声明" : "查看协议" }}
              </button>
            </div>
            <div v-if="aboutLicenseExpanded" class="about-detail-box">
              <p>版权所有 © 2026 Wendell Dai。本程序为自由软件，你可在自由软件基金会发布的 GNU 通用公共许可证第三版（GNU GPL v3.0）条款下自由使用、研究、修改并重新分发，但衍生作品须保留原始版权声明并继续以 GPL-3.0 协议开源。</p>
              <p>本软件按“现状（AS IS）”提供，不附带任何明示或暗示的担保（包括适销性或特定用途适用性担保）。完整许可证与源代码见 GitHub 仓库。</p>
              <p>本软件仅作为本地快速启动与检索入口使用，用户通过本软件启动的第三方应用程序、打开的本地文件、访问的外部网址及在命令行终端中执行的指令，其风险与责任由使用者自行承担。</p>
              <div class="about-license-links">
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://github.com/WendellDai-TECH/ShineKy/blob/main/LICENSE')"
                >
                  <ExternalLink />查看 GPL-3.0 原文
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://github.com/WendellDai-TECH/ShineKy')"
                >
                  <ExternalLink />GitHub 源码仓库
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://gitee.com/SmartVision/ShineKy')"
                >
                  <ExternalLink />Gitee 国内镜像
                </button>
              </div>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <Package class="about-card-icon" />
              <div class="about-card-body">
                <strong>第三方开源组件</strong>
                <span>基于 Tauri 2、Vue 3、Vite、Rusqlite、Lucide Icons 与 windows-sys 构建。</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="aboutThirdPartyExpanded = !aboutThirdPartyExpanded"
              >
                {{ aboutThirdPartyExpanded ? "收起列表" : "查看许可声明" }}
              </button>
            </div>
            <div v-if="aboutThirdPartyExpanded" class="about-detail-box">
              <p>Tauri 2 (MIT / Apache-2.0) · Vue 3 (MIT) · Vite (MIT) · Lucide Icons (ISC) · @lobehub/icons-static-svg (MIT) · with icons (@withicons/*, MIT)</p>
              <p>rusqlite / SQLite (MIT / Public Domain) · windows-sys (MIT / Apache-2.0) · serde / serde_json (MIT / Apache-2.0) · rfd (MIT) · png (MIT / Apache-2.0) · brotli-decompressor (BSD-3-Clause / MIT)</p>
            </div>
          </div>
        </div>
      </section>
    </div>
    <div
      v-if="shortcutsHelpOpen"
      class="modal-backdrop"
      @click.self="shortcutsHelpOpen = false"
    >
      <section
        class="sheet shortcuts-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="shortcuts-help-title"
      >
        <header class="shortcuts-head">
          <span class="shortcuts-badge"><Keyboard /></span>
          <div class="shortcuts-head-meta">
            <strong id="shortcuts-help-title">快捷键说明</strong>
            <span>常用操作、窗口唤起、快速搜索与列表交互快捷键。</span>
          </div>
          <button
            class="icon-button"
            type="button"
            @click="shortcutsHelpOpen = false"
          >
            <X />
          </button>
        </header>
        <div class="shortcuts-card-grid">
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <Search /><span>搜索当前分类</span>
            </div>
            <div class="keycap-row"><kbd>Tab</kbd></div>
            <small>在主窗口直接聚焦顶部搜索框，按 Esc 清空并返回。</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <LayoutGrid /><span>平铺图标缩放</span>
            </div>
            <div class="keycap-row"><kbd>Ctrl</kbd><span>+</span><kbd>滚轮</kbd></div>
            <small>鼠标悬停在分类项目面板时按住 Ctrl 滚动滚轮等比例缩放图标。</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <Trash2 /><span>移除选中项目</span>
            </div>
            <div class="keycap-row"><kbd>Delete</kbd></div>
            <small>移除主窗口当前选中的启动项，确认前不会删除，原文件始终保留。</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <PanelsTopLeft /><span>显示或隐藏快速搜索</span>
              <span class="global-tag">全局</span>
            </div>
            <div class="keycap-row">
              <template
                v-for="(k, idx) in splitShortcutKeys(shortcuts.quickSearch)"
                :key="`qs-${idx}`"
              >
                <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
              </template>
            </div>
            <small>按一次弹出快速搜索，再按一次直接隐藏。</small>
          </div>
        </div>
        <div class="shortcut-info-card wide">
          <div class="shortcut-card-title">
            <Command /><span>显示或隐藏 ShineKy 主窗口</span>
            <span class="global-tag">全局</span>
          </div>
          <div class="keycap-row">
            <template
              v-for="(k, idx) in splitShortcutKeys(shortcuts.mainWindow)"
              :key="`mw-${idx}`"
            >
              <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
            </template>
            <template v-if="doubleCtrl">
              <span class="key-or">/</span><kbd>双击 Ctrl</kbd>
            </template>
            <template v-if="doubleAlt">
              <span class="key-or">/</span><kbd>双击 Alt</kbd>
            </template>
          </div>
          <small>当前配置，在其他程序中也可使用；按一次显示，再按一次隐藏。</small>
        </div>
        <div class="shortcuts-section">
          <div class="shortcuts-section-head">
            <strong>快速搜索来源直达</strong>
            <span class="keycap-row inline">
              <kbd>全局</kbd>
            </span>
          </div>
          <div class="source-shortcut-grid">
            <div
              v-for="(label, idx) in ['项目', '网络', 'Everything', '命令行']"
              :key="label"
              class="source-shortcut-item"
            >
              <span>{{ label }}</span>
              <div class="keycap-row inline">
                <template
                  v-for="(k, kidx) in splitShortcutKeys(shortcuts.sources[idx])"
                  :key="`src-${idx}-${kidx}`"
                >
                  <span v-if="kidx > 0">+</span><kbd>{{ k }}</kbd>
                </template>
              </div>
            </div>
          </div>
          <div class="shortcuts-cycle-row">
            <div class="keycap-row inline">
              <template
                v-for="(k, idx) in splitShortcutKeys(shortcuts.sourceNext)"
                :key="`sn-${idx}`"
              >
                <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
              </template>
              <span class="key-or">/</span>
              <template
                v-for="(k, idx) in splitShortcutKeys(shortcuts.sourcePrevious)"
                :key="`sp-${idx}`"
              >
                <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
              </template>
            </div>
            <span>切换到下一个 / 上一个搜索来源</span>
          </div>
        </div>
        <div class="shortcuts-accordion">
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.quick = !shortcutsHelpSections.quick"
            >
              <span>快速搜索窗口内操作</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.quick }"
              />
            </button>
            <div v-if="shortcutsHelpSections.quick" class="accordion-body">
              <div><kbd>{{ shortcutLabel(shortcuts.moveSelectionUp) }}</kbd> / <kbd>{{ shortcutLabel(shortcuts.moveSelectionDown) }}</kbd> 上下选择候选项</div>
              <div><kbd>{{ shortcutLabel(shortcuts.openSelected) }}</kbd> 打开项目 / 执行网页搜索 / 运行命令行</div>
              <div><kbd>{{ shortcutLabel(shortcuts.expandResults) }}</kbd> 展开或收起 Everything 全部结果（支持 <code>/all</code>、<code>/f</code>、<code>/fo</code>）</div>
              <div><kbd>{{ shortcutLabel(shortcuts.closeQuick) }}</kbd> 关闭快速搜索窗口</div>
            </div>
          </div>
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.drag = !shortcutsHelpSections.drag"
            >
              <span>鼠标拖拽整理与排序</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.drag }"
              />
            </button>
            <div v-if="shortcutsHelpSections.drag" class="accordion-body">
              <div>从系统桌面或资源管理器拖入文件、快捷方式或文件夹，自动创建启动项。</div>
              <div>按住启动项拖到左侧分类可切换归属分类，拖到当前分类其他项目上可调整排序。</div>
              <div>在左侧分类栏长按分类可上下拖动调整顺序，在「设置 → 分类」面板可直接拖动行排序。</div>
            </div>
          </div>
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.menu = !shortcutsHelpSections.menu"
            >
              <span>右键菜单快捷访问键</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.menu }"
              />
            </button>
            <div v-if="shortcutsHelpSections.menu" class="accordion-body">
              <div>打开项目右键菜单后，可直接按字母键触发：<kbd>A</kbd> 管理员运行、<kbd>W</kbd> 打开方式、<kbd>F</kbd> 打开位置、<kbd>X</kbd> 资源管理器菜单、<kbd>C</kbd> 复制路径、<kbd>S</kbd> 创建桌面快捷方式、<kbd>N</kbd> 新建项目、<kbd>R</kbd> 按名称排序、<kbd>E</kbd> 编辑信息。</div>
            </div>
          </div>
        </div>
        <footer class="shortcuts-footer">
          <span><kbd>Esc</kbd> 关闭说明</span>
          <div class="shortcuts-footer-actions">
            <button
              type="button"
              @click="
                shortcutsHelpOpen = false;
                screen = 'settings';
                settingsTab = 4;
              "
            >
              自定义快捷键
            </button>
            <button
              type="button"
              class="primary-button"
              @click="shortcutsHelpOpen = false"
            >
              关闭
            </button>
          </div>
        </footer>
      </section>
    </div>
    <div
      v-if="removingItem"
      class="modal-backdrop"
      @click.self="cancelRemoveItem"
    >
      <section
        class="sheet confirm-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="remove-title"
      >
        <header class="sheet-head">
          <strong id="remove-title">移除启动项</strong
          ><button
            class="icon-button"
            type="button"
            @click="cancelRemoveItem"
          >
            <X />
          </button>
        </header>
        <p class="confirm-copy">
          确定将「{{ removingItem.name }}」从闪启中移除吗？仅移除启动入口，不会删除本机原文件。
        </p>
        <div class="actions">
          <button type="button" @click="cancelRemoveItem">取消</button
          ><button
            class="danger-button"
            type="button"
            @click="confirmRemoveItem"
          >
            确认移除
          </button>
        </div>
      </section>
    </div>
    <div
      v-if="deletingCategory"
      class="modal-backdrop"
      @click.self="cancelDeleteCategory"
    >
      <section
        class="sheet confirm-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="delete-cat-title"
      >
        <header class="sheet-head">
          <strong id="delete-cat-title">删除分类</strong
          ><button
            class="icon-button"
            type="button"
            @click="cancelDeleteCategory"
          >
            <X />
          </button>
        </header>
        <p class="confirm-copy">
          确定删除分类「{{ deletingCategory }}」吗？该分类下的启动项会自动移回「常用收藏」，不会丢失。
        </p>
        <div class="actions">
          <button type="button" @click="cancelDeleteCategory">取消</button
          ><button
            class="danger-button"
            type="button"
            @click="confirmDeleteCategory"
          >
            确认删除
          </button>
        </div>
      </section>
    </div>
    <div
      v-if="draggingItem"
      class="drag-ghost"
      :style="{
        left: draggingItemPos.x + 14 + 'px',
        top: draggingItemPos.y + 14 + 'px',
      }"
    >
      <strong>{{ draggingItem.name }}</strong>
      <span
        v-if="
          draggingItemTargetIndex !== null &&
          userCategories[draggingItemTargetIndex] &&
          userCategories[draggingItemTargetIndex] !== draggingItem.category
        "
      >
        移动到「{{ userCategories[draggingItemTargetIndex] }}」
      </span>
      <span
        v-else-if="
          draggingItemOverId !== null &&
          draggingItemOverId !== draggingItem.id &&
          draggingItemOverName
        "
      >
        移至「{{ draggingItemOverName }}」{{
          draggingItemOverIndex !== null &&
          draggingItemSourceIndex > draggingItemOverIndex
            ? "之前"
            : "之后"
        }}
      </span>
      <span v-else>拖动可调整顺序，或拖到左侧分类移动</span>
    </div>
    <div
      v-if="reorderingCategory"
      class="drag-ghost"
      :style="{
        left: reorderingCategoryPos.x + 14 + 'px',
        top: reorderingCategoryPos.y + 14 + 'px',
      }"
    >
      <strong>{{ reorderingCategory.name }}</strong>
      <span
        v-if="
          reorderingCategoryTargetIndex !== null &&
          reorderingCategoryTargetIndex !== reorderingCategory.fromIndex &&
          userCategories[reorderingCategoryTargetIndex]
        "
      >
        移至「{{ userCategories[reorderingCategoryTargetIndex] }}」{{
          reorderingCategory.fromIndex > reorderingCategoryTargetIndex
            ? "之前"
            : "之后"
        }}
      </span>
      <span v-else>上下拖动以调整分类顺序</span>
    </div>
    <div
      v-if="updateDialogOpen"
      class="modal-backdrop"
      @click.self="!updateDownloading && (updateDialogOpen = false)"
    >
      <section
        class="sheet update-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="update-dialog-title"
      >
        <header class="sheet-head">
          <strong id="update-dialog-title">版本更新与更新说明</strong
          ><button
            class="icon-button"
            type="button"
            :disabled="updateDownloading"
            @click="updateDialogOpen = false"
          >
            <X />
          </button>
        </header>
        <div class="update-summary-bar">
          <div class="update-ver-meta">
            <div class="update-ver-row">
              <strong>
                当前 v{{ updateInfo?.current_version || "0.1.0" }}
                <template v-if="updateInfo">
                  → 最新 v{{ updateInfo.latest_version }}
                </template>
              </strong>
              <span
                class="update-status-pill"
                :class="{ 'has-new': updateInfo?.has_update }"
              >
                {{
                  updateChecking
                    ? "正在检查…"
                    : updateInfo?.has_update
                      ? "发现新版本"
                      : updateInfo
                        ? "已是最新版本"
                        : "尚未获取"
                }}
              </span>
            </div>
            <span v-if="activeReleaseEntry?.published_at" class="update-date">
              发布日期：{{ formatReleaseDate(activeReleaseEntry.published_at) }}
              <template v-if="updateInfo?.source_label">
                · 来源：{{ updateInfo.source_label }} ({{ updateInfo.latency_ms }}ms)
              </template>
              <template v-if="updateInfo?.exe_asset && updateInfo.exe_asset.size > 0">
                · 免安装单文件 {{ formatFileSizeMb(updateInfo.exe_asset.size) }}
              </template>
              <template v-if="updateInfo?.sha256_url">
                · 支持 SHA-256 校验
              </template>
            </span>
          </div>
          <div class="update-head-actions">
            <button
              type="button"
              class="about-action-btn"
              :disabled="updateChecking || updateDownloading"
              @click="checkUpdatesNow()"
            >
              <RefreshCw />{{ updateChecking ? "检查中…" : "重新检查" }}
            </button>
            <button
              v-if="updateInfo?.has_update && updateInfo.exe_asset"
              type="button"
              class="primary-button"
              :disabled="updateDownloading"
              @click="startDownloadAndApplyUpdate"
            >
              <Download />{{ updateDownloading ? "更新中…" : "立即下载并更新" }}
            </button>
            <button
              v-if="updateInfo?.html_url"
              type="button"
              class="about-action-btn"
              @click="api.openWebUrl(updateInfo.html_url)"
            >
              <ExternalLink />Release 页面
            </button>
          </div>
        </div>
        <div class="update-source-bar">
          <span>更新源</span>
          <div class="lobe-style-tabs">
            <button
              type="button"
              :class="{ active: updateSource === 'auto' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('auto', true)"
            >
              自动择优（Gitee / GitHub）
            </button>
            <button
              type="button"
              :class="{ active: updateSource === 'gitee' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('gitee', true)"
            >
              Gitee 国内镜像
            </button>
            <button
              type="button"
              :class="{ active: updateSource === 'github' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('github', true)"
            >
              GitHub 官方
            </button>
          </div>
        </div>
        <div
          v-if="updateProgress && updateDownloading"
          class="update-progress-box"
        >
          <div class="update-progress-head">
            <span>{{ updateProgress.message }}</span>
            <strong>{{ updateProgress.percent }}%</strong>
          </div>
          <div class="update-progress-track">
            <div
              class="update-progress-fill"
              :style="{ width: `${updateProgress.percent}%` }"
            />
          </div>
        </div>
        <div v-if="updateError" class="local-icon-warn">
          {{ updateError }}
        </div>
        <div
          v-if="(updateInfo?.releases?.length || 0) > 1"
          class="update-version-tabs"
        >
          <button
            v-for="rel in updateInfo?.releases || []"
            :key="rel.tag_name"
            type="button"
            :class="{ active: selectedReleaseTag === rel.tag_name }"
            @click="selectedReleaseTag = rel.tag_name"
          >
            {{ rel.tag_name }}
            <template v-if="rel.is_current">（当前）</template>
          </button>
        </div>
        <div class="release-notes-box">
          <div v-if="updateChecking && !updateInfo" class="icon-picker-tip">
            正在从 GitHub Releases 拉取更新说明…
          </div>
          <div v-else-if="!activeReleaseBlocks.length" class="icon-picker-tip">
            暂无可显示的更新说明，可点击上方「重新检查」获取最新发布内容。
          </div>
          <template v-else>
            <template v-for="(block, bIdx) in activeReleaseBlocks" :key="bIdx">
              <h3
                v-if="block.type === 'heading'"
                :class="`rn-h${Math.min(block.level, 3)}`"
              >
                {{ block.text }}
              </h3>
              <ul v-else-if="block.type === 'list'" class="rn-list">
                <li v-for="(segs, lIdx) in block.items" :key="lIdx">
                  <template v-for="(seg, sIdx) in segs" :key="sIdx">
                    <strong v-if="seg.kind === 'bold'">{{ seg.text }}</strong>
                    <code v-else-if="seg.kind === 'code'">{{ seg.text }}</code>
                    <template v-else>{{ seg.text }}</template>
                  </template>
                </li>
              </ul>
              <div v-else-if="block.type === 'table'" class="rn-table-wrap">
                <table class="rn-table">
                  <thead>
                    <tr>
                      <th v-for="(h, hIdx) in block.headers" :key="hIdx">
                        {{ h }}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="(row, rIdx) in block.rows" :key="rIdx">
                      <td v-for="(cell, cIdx) in row" :key="cIdx">
                        {{ cell }}
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
              <p v-else class="rn-p">
                <template v-for="(seg, sIdx) in block.segments" :key="sIdx">
                  <strong v-if="seg.kind === 'bold'">{{ seg.text }}</strong>
                  <code v-else-if="seg.kind === 'code'">{{ seg.text }}</code>
                  <template v-else>{{ seg.text }}</template>
                </template>
              </p>
            </template>
          </template>
        </div>
        <div class="update-foot-note">
          免安装更新仅替换当前 shineky.exe，本机 %LOCALAPPDATA%\ShineKy\shineky.db 数据与设置完整保留。
        </div>
      </section>
    </div>
    <Transition
      ><div v-if="message" class="toast" role="status">
        {{ message }}
      </div></Transition
    >
  </div>
</template>
