<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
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
} from "lucide-vue-next";
import { api } from "./bridge";
import type {
  DetectedBrowser,
  EnvVarEntry,
  LauncherItem,
  NetworkProxyConfig,
  UiTheme,
  WebSearchEngine,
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
  itemCategory = ref(defaultUserCategories[0]);
const addKinds: ("文件" | "文件夹" | "网址")[] = ["文件", "文件夹", "网址"];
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
      );
      toast("项目已更新");
    } else {
      await api.addItem(name, target, addType.value, itemCategory.value);
      toast("项目已添加");
    }
    await reload();
    editingItemId.value = null;
    addType.value = desktop ? "文件" : "网址";
    addDialogOpen.value = false;
  } catch (e) {
    notifyError(e);
  }
}
function openItemContextMenu(x: LauncherItem, event: MouseEvent) {
  selectedItemId.value = x.id;
  const menuWidth = 178;
  const menuHeight = x.kind === "网址" ? 182 : 218;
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
async function remove(x: LauncherItem) {
  if (
    !window.confirm(
      `只从闪启中移除「${x.name}」的启动记录？\n原文件不会被删除。`,
    )
  )
    return;
  try {
    await api.removeItem(x.id);
    await reload();
    toast("已移除项目记录");
  } catch (e) {
    notifyError(e);
  }
}
function open(x: LauncherItem) {
  triggerLaunch(x);
}
function onItemClick(x: LauncherItem) {
  selectedItemId.value = x.id;
  if (openMode.value === "click") triggerLaunch(x);
}
function onItemDoubleClick(x: LauncherItem) {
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
  selected.value = index;
  if (rememberLastCategory.value) {
    void api.settingsSet(
      "last_category",
      categories.value[index] || "常用收藏",
    );
  }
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
  if (
    !window.confirm(
      `删除分类「${name}」？\n该分类下的项目记录会自动移回「常用收藏」，不会丢失。`,
    )
  ) {
    return;
  }
  try {
    await api.reassignCategory(name, "常用收藏");
    userCategories.value = userCategories.value.filter((c) => c !== name);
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
function selectedQuick() {
  if (quickSource.value === 1) {
    const candidate = webSearchCandidates.value[quickIndex.value];
    if (candidate) void runWebSearch(candidate);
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
  if (layout.value !== "grid" || event.deltaY === 0) return;
  const target = event.target instanceof HTMLElement ? event.target : null;
  const overIcon = Boolean(target?.closest(".app-icon"));
  if (!event.ctrlKey && !overIcon) return;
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
  window.clearTimeout(hoverCategoryTimer);
  hoverCategoryTimer = window.setTimeout(() => {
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
  unlistenTrayOpenMain: (() => void) | undefined;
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
      (quickSource.value === 0 || quickSource.value === 1)
    ) {
      selectedQuick();
    }
  } else if (shortcut === "move-selection-up" || shortcut === "move-selection-down") {
    const candidateCount =
      quickSource.value === 1
        ? webSearchCandidates.value.length
        : quickSource.value === 0
          ? quickResults.value.length
          : 0;
    if (screen.value === "quick" && candidateCount) {
      const direction = shortcut === "move-selection-down" ? 1 : -1;
      quickIndex.value =
        (quickIndex.value + direction + candidateCount) % candidateCount;
    }
  }
}
function keydown(e: KeyboardEvent) {
  if (recordShortcut(e)) return;
  if (e.key === "Escape" && contextMenu.value) {
    closeContextMenu();
    return;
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
  if (desktop && screen.value !== "quick" && isShortcut(e, shortcuts.value.mainWindow)) {
    e.preventDefault();
    void currentWindow.hide().catch(() => {});
    return;
  }
  if (desktop && screen.value === "quick" && isShortcut(e, shortcuts.value.mainWindow)) {
    e.preventDefault();
    showMainWindow();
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
  window.addEventListener("pointerdown", closeContextMenu);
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
          }
          else if (event.payload !== "quick-search") handleGlobalShortcut(event.payload);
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
        } else if (/^source-[0-3]$/.test(event.payload)) {
          const index = Number(event.payload.slice("source-".length));
          void emitTo("quick_search", "quick-search-source", index);
          void invoke("set_quick_search_active", { active: true });
          showQuickWindow();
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
    if (!isQuickWindow) {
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
  window.removeEventListener("pointerdown", closeContextMenu);
  window.removeEventListener("quick-search-shown", focusQuickInput);
  window.removeEventListener("quick-search-hidden", clearQuickSearchFocus);
  unlistenQuickSearchShortcut?.();
  unlistenQuickSearchShortcutError?.();
  unlistenQuickSearchFocus?.();
  unlistenTrayOpenMain?.();
  unlistenTheme?.();
  unlistenDrag?.();
  window.clearTimeout(toastTimer);
  window.clearTimeout(iconSizeSaveTimer);
  window.clearTimeout(launchAnimTimer);
  window.clearTimeout(hoverCategoryTimer);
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
          class="icon-button"
          title="主菜单"
          @pointerdown.stop
          @click="
            screen = 'settings';
            settingsTab = 0;
          "
        >
          <MoreHorizontal /></button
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
              'drop-target': dragOverActive && dragTargetCategoryIndex === i,
            }"
            :title="collapsed ? name : ''"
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
                  最近添加</button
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
                v-for="x in sortedItems"
                :key="x.id"
                class="item-tile"
                :class="{
                  selected: selectedItemId === x.id,
                  launching: launchingItemId === x.id,
                }"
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
                    v-if="makeIcon(x) === '网址'"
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
              <div v-for="cat in userCategories" :key="cat" class="setting-row">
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
                  <span>{{ cat }}</span>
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
            </div></template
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
            </div></template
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
              Everything
              本地索引和命令行执行尚未接入；网络搜索源可在「网络搜索」设置页管理，未接入的功能不会显示模拟的系统结果。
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
          <template v-else
            ><h2>{{ settingsPages[settingsTab] }}</h2>
            <p class="note">
              此页已在功能规划中，相关系统功能将在完成权限与安全验证后逐步接入；不会显示不可用的伪操作。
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
            >{{
              quickSource === 0 || quickSource === 2 ? quickResults.length : "—"
            }}
            项</span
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
          ><p class="empty-tip">
            Everything 本地文件搜索尚未接入；`/all`、`/f`、`/fo`
            会保留输入，但当前不会查询系统目录。
          </p>
          <div v-if="quickResults.length" class="quick-kind">
            <span>{{ quickResults[0]?.kind || "全部" }}</span><button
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
            v-for="(x, i) in quickResults.slice(0, quickExpanded ? 100 : 6)"
            :key="x.id"
            class="quick-result"
            :class="{ active: quickIndex === i }"
            @click="open(x)"
            @pointerenter="quickIndex = i"
            @contextmenu.prevent="remove(x)"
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
            ><small>{{ x.target }}</small></button
          ><button
            v-if="quickResults.length > 6"
            class="ghost-button"
            @click="quickExpanded = !quickExpanded"
          >
            {{ quickExpanded ? "收起" : "展开全部结果" }} <kbd>F3</kbd>
          </button>
          <p v-if="!quickResults.length" class="empty-tip">
            {{
              panelSearch
                ? "没有匹配项目"
                : "Everything 服务待接入；当前仅搜索闪启项目"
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
        <div v-else class="quick-notice">
          命令执行尚未开放，避免未经确认运行命令。
        </div>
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
        class="sheet"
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
            >网址<input
              v-model="addTarget"
              maxlength="4096"
              placeholder="https://example.com"
              @keydown.enter.prevent="saveItem" /></label
          ><label
            >所属分类<select v-model="itemCategory">
              <option v-for="c in userCategories" :key="c">
                {{ c }}
              </option>
            </select></label
          >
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
      <button @click="open(contextMenu.item); closeContextMenu()">
        <ArrowUpRight />打开
      </button>
      <button
        v-if="contextMenu.item.kind !== '网址'"
        @click="revealItemLocation(contextMenu.item)"
      >
        <FolderOpen />打开所在位置
      </button>
      <button @click="copyItemTarget(contextMenu.item)">
        <Files />{{ contextMenu.item.kind === "网址" ? "复制网址" : "复制路径" }}
      </button>
      <button @click="editItem(contextMenu.item)">
        <PenTool />编辑项目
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
        <Trash2 />移除启动记录
      </button>
    </div>
    <Transition
      ><div v-if="message" class="toast" role="status">
        {{ message }}
      </div></Transition
    >
  </div>
</template>
