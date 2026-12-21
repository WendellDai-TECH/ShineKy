<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import {
  computed,
  nextTick,
  onMounted,
  onUnmounted,
  ref,
  watch,
  type ComponentPublicInstance,
} from "vue";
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
  ShoppingBag,
  FolderArchive,
} from "lucide-vue-next";
import { api } from "./bridge";
import {
  t,
  uiLanguage,
  LANGUAGE_OPTIONS,
  setUiLanguage,
  detectSystemLanguage,
  formatMessage,
  translateCategory,
  isUiLanguage,
  type UiLanguage,
} from "./i18n";
import SpringSwitch from "./components/SpringSwitch.vue";
import StoreView from "./components/StoreView.vue";
import PocketFolder from "./components/PocketFolder.vue";
import ItemIcon from "./components/ItemIcon.vue";
import BackupPanel from "./components/BackupPanel.vue";
import FancySelect, { type FancyOption } from "./components/FancySelect.vue";
import type {
  DetectedBrowser,
  DialogInfo,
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
  Pocket,
  InstalledPackage,
  WithIconsCatalogInfo,
  WithIconsItem,
} from "./types";
import logo from "./assets/logo.png";
import { version as APP_VERSION } from "../package.json";
import {
  cellTranslate,
  insertionIndex,
  nextPressPhase,
  placeholderRect,
  shiftMap,
  type GridMetrics,
  type PressPhase,
} from "./useGridDrag";
const defaultUserCategories = [
  "常用收藏",
  "常用办公",
  "开发工具",
  "设计创作",
  "影音娱乐",
  "文件目录",
];
const languagePref = ref<UiLanguage | "system">("system");
/** ISO code shown on the right of each option (the lucian #448 layout). */
const LANG_CODES: Record<string, string> = {
  zh: "ZH",
  en: "EN",
  ja: "JA",
  ko: "KO",
  de: "DE",
  es: "ES",
  fr: "FR",
};
const languageOptions = computed<FancyOption[]>(() => [
  { value: "system", label: t.value.lang_system, badge: "OS" },
  ...LANGUAGE_OPTIONS.map((lang) => ({
    value: lang.code,
    label: lang.label,
    badge: LANG_CODES[lang.code] ?? lang.code.slice(0, 2).toUpperCase(),
  })),
]);
const currentLang = computed(() =>
  languagePref.value === "system" ? detectSystemLanguage() : languagePref.value,
);
async function applyLanguagePreference() {
  setUiLanguage(currentLang.value);
  document.documentElement.dataset.lang = currentLang.value;
}
async function changeLanguage(pref: UiLanguage | "system") {
  languagePref.value = pref;
  applyLanguagePreference();
  await api.settingsSet("ui_language", pref);
}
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
const categoryLabels = computed(() =>
  categories.value.map((name) => ({
    name,
    label: translateCategory(name),
  })),
);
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
const currentWindow = desktop
  ? getCurrentWindow()
  : ({ label: "main" } as unknown as ReturnType<typeof getCurrentWindow>);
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
  dialogJump: "Ctrl+G",
  dialogPanel: "Ctrl+Shift+G",
  preview: "Double Space",
};
type ShortcutAction = Exclude<keyof typeof defaultShortcuts, "sources">;
// Per-category interface preferences. Every field is optional: a category
// that has never been configured falls back to the global value, so turning
// this feature on never changes what the user already sees.
interface CategoryPrefs {
  layout?: "grid" | "list" | "cover";
  iconSize?: number;
  cardGap?: number;
  listRowHeight?: number;
  nameAlign?: "left" | "center";
  showIconChip?: boolean;
  coverFallback?: "classic" | "liquid";
  coverClassicColor?: string;
  coverRadius?: number;
  coverShowPath?: boolean;
  coverNameLines?: 1 | 2;
  sortBy?: "manual" | "name";
  openMode?: "dblclick" | "click";
  showCount?: boolean;
  emptyHint?: boolean;
  autoHideOnLaunch?: boolean;
  dblclickSpeed?: number;
  background?: string | null;
}
type CategoryTransition =
  | "none"
  | "ink"
  | "blinds"
  | "fold"
  | "iris"
  | "dissolve"
  | "stroke";
/**
 * Hover effect for a tile. Mutually exclusive, like the category transition:
 * a tile can glow under the cursor, slide its border out, or do nothing.
 */
type TileHoverEffect = "none" | "spotlight" | "edge-slide" | "spin-border";
type CategoryPrefsResolved = Required<Omit<CategoryPrefs, "background">> & {
  background: string | null;
};
const defaultCategoryPrefs: CategoryPrefsResolved = {
  layout: "grid",
  iconSize: 40,
  cardGap: 6,
  listRowHeight: 44,
  nameAlign: "center",
  showIconChip: true,
  coverFallback: "liquid",
  coverClassicColor: "#4365ed",
  coverRadius: 12,
  coverShowPath: true,
  coverNameLines: 2,
  sortBy: "manual",
  openMode: "dblclick",
  showCount: true,
  emptyHint: true,
  autoHideOnLaunch: false,
  dblclickSpeed: 500,
  background: null,
};
const installedPackages = ref<InstalledPackage[]>([]);
const pockets = ref<Pocket[]>([]);
const pocketMemberIds = ref<Set<number>>(new Set());
const pocketDrawerRef = ref<InstanceType<typeof PocketFolder> | null>(null);
const pocketCategoryIndex = ref<number | null>(null);
const drawerPocket = ref<Pocket | null>(null);
const pocketDialogOpen = ref(false);
const pocketDialogName = ref("");
const pocketDialogInput = ref<HTMLInputElement | null>(null);
const pocketDialogBusy = ref(false);
type Screen = "home" | "settings" | "quick" | "store";

const items = ref<LauncherItem[]>([]),
  selected = ref(0),
  quickIndex = ref(0),
  search = ref(""),
  panelSearch = ref(""),
  quickSource = ref(0),
  quickExpanded = ref(false),
  screen = ref<Screen>(
    desktop && getCurrentWindow().label === "quick_search" ? "quick" : "home",
  ),
  settingsTab = ref<number | null>(null),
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
  previewCloseOnBlur = ref(true),
  quickVisible = ref(false),
  quickShownAt = ref(0),
  shortcuts = ref({ ...defaultShortcuts }),
  shortcutRecording = ref<ShortcutAction | number | null>(null),
  message = ref(""),
  pinned = ref(false),
  catsVisible = ref(true),
  autostart = ref(false),
  startHidden = ref(false),
  rememberLastCategory = ref(false),
  hideMainOnLaunch = ref(false),
  dataDirPath = ref(""),
  invalidItems = ref<LauncherItem[] | null>(null),
  newCategoryName = ref(""),
  renamingCategory = ref<string | null>(null),
  renameCategoryInput = ref(""),
  sidebarNavRef = ref<HTMLElement | null>(null),
  sidebarPillY = ref(0),
  sidebarPillH = ref(38),
  sidebarPillReady = ref(false),
  contentStageRef = ref<HTMLElement | null>(null),
  inkTransition = ref<{
    id: number;
    y: number;
    radius: number;
    mode: CategoryTransition;
    originX: number;
    originY: number;
  } | null>(null),
  itemGridRef = ref<HTMLElement | null>(null),
  mainSearchBarRef = ref<HTMLElement | null>(null),
  mainSearchKeysRef = ref<HTMLElement | null>(null),
  mainSearchDown = ref(false),
  mainSearchHit = ref(false),
  mainSearchPop = ref(false),
  mainSearchModDown = ref(false),
  mainSearchKeyDown = ref(false),
  mainSearchKeyAsk = ref(false),
  mainSearchRipples = ref<{ id: number; x: number; y: number }[]>([]);

let mainSearchRippleSeq = 0;
let mainSearchModHeld = false;
let mainSearchPressed = false;
let mainSearchModAt = 0;
let mainSearchKeyAt = 0;
let mainSearchModTimer = 0;
let mainSearchKeyTimer = 0;
let mainSearchHitTimer = 0;
let mainSearchPopTimer = 0;
const mainSearchTimers = new Set<number>();

let spotlightRaf = 0;
let spotlightClientX = -9999;
let spotlightClientY = -9999;
let spotlightActive = false;
let inkSeq = 0;
let inkTimer = 0;

function triggerCategoryInkTransition(index: number) {
  const mode = categoryTransition.value;
  triggerCategoryTransition(index, mode);
}
function triggerCategoryTransition(
  index: number,
  mode: CategoryTransition,
  origin?: { x: number; y: number },
) {
  if (prefersReducedMotion()) {
    inkTransition.value = null;
    return;
  }
  const stage = contentStageRef.value;
  const nav = sidebarNavRef.value;
  if (!stage) return;
  const stageRect = stage.getBoundingClientRect();
  if (mode === "none") {
    inkTransition.value = null;
    return;
  }
  const btn = nav?.querySelector<HTMLElement>(`button.category[data-nav-index="${index}"]`);
  const y = btn
    ? Math.max(
        12,
        Math.min(
          stageRect.height - 12,
          btn.getBoundingClientRect().top + btn.getBoundingClientRect().height / 2 - stageRect.top,
        ),
      )
    : stageRect.height / 2;
  const maxDy = Math.max(y, stageRect.height - y);
  const radius = Math.ceil(Math.hypot(stageRect.width + 64, maxDy + 64));
  const originX = Math.max(0, Math.min(stageRect.width, origin?.x ?? 0));
  const originY = Math.max(
    0,
    Math.min(stageRect.height, origin?.y ?? y),
  );
  const originRadius = Math.ceil(
    Math.hypot(
      Math.max(originX, stageRect.width - originX),
      Math.max(originY, stageRect.height - originY),
    ) + 24,
  );
  const id = ++inkSeq;
  window.clearTimeout(inkTimer);
  inkTransition.value = null;
  void nextTick(() => {
    inkTransition.value = {
      id,
      y: Math.round(y),
      radius: mode === "iris" ? originRadius : radius,
      mode,
      originX: Math.round(originX),
      originY: Math.round(originY),
    };
    inkTimer = window.setTimeout(() => {
      if (inkTransition.value?.id === id) {
        inkTransition.value = null;
      }
    }, mode === "stroke" ? 900 : 740);
  });
}

function syncItemGridTileOffsets() {
  void nextTick(() => {
    requestAnimationFrame(() => {
      const grid = itemGridRef.value;
      if (!grid) return;
      const tiles = grid.querySelectorAll<HTMLElement>(".item-tile");
      for (const tile of tiles) {
        tile.style.setProperty("--ox", `${tile.offsetLeft}px`);
        tile.style.setProperty("--oy", `${tile.offsetTop}px`);
      }
    });
  });
}

function flushGridSpotlight() {
  spotlightRaf = 0;
  const grid = itemGridRef.value;
  if (!grid || !spotlightActive || tileHoverEffect.value !== "spotlight") return;
  const rect = grid.getBoundingClientRect();
  // Card borders are positioned relative to the grid.
  grid.style.setProperty("--gx", `${(spotlightClientX - rect.left).toFixed(1)}px`);
  grid.style.setProperty("--gy", `${(spotlightClientY - rect.top).toFixed(1)}px`);
  grid.style.setProperty("--spot-on", "1");
  // The ambient glow is painted on the scroll container, which is fixed to
  // the viewport, so it uses viewport coordinates directly.
  const stage = contentStageRef.value;
  if (stage) {
    stage.style.setProperty("--gx", `${spotlightClientX.toFixed(1)}px`);
    stage.style.setProperty("--gy", `${spotlightClientY.toFixed(1)}px`);
    stage.style.setProperty("--spot-on", "1");
  }
}

function onContentPointerMove(e: PointerEvent) {
  if (tileHoverEffect.value !== "spotlight") return;
  spotlightClientX = e.clientX;
  spotlightClientY = e.clientY;
  spotlightActive = true;
  if (!spotlightRaf) {
    spotlightRaf = requestAnimationFrame(flushGridSpotlight);
  }
}

/**
 * Pick the hover effect. The two legacy boolean keys are written as well so
 * an older build reading the same settings still understands the choice.
 */
function setTileHoverEffect(effect: TileHoverEffect) {
  tileHoverEffect.value = effect;
  void api.settingsSet("tile_hover_effect", effect);
  void api.settingsSet("cursor_spotlight", String(effect === "spotlight"));
  void api.settingsSet("card_edge_slide", String(effect === "edge-slide"));
  if (effect !== "spotlight") onContentPointerLeave();
}
function setMainAutoHideOnBlur(enabled: boolean) {
  mainAutoHideOnBlur.value = enabled;
  void api.settingsSet("main_auto_hide_on_blur", String(enabled));
}

function onContentScroll() {
  if (spotlightActive && !spotlightRaf) {
    spotlightRaf = requestAnimationFrame(flushGridSpotlight);
  }
  if (layout.value === "cover") {
    const stage = contentStageRef.value;
    if (stage) {
      stage.style.setProperty(
        "--cover-flow",
        `${Math.round((contentScrollTop() % 720) * 0.28)}px`,
      );
    }
  }
}
function contentScrollTop(): number {
  return (
    contentStageRef.value?.querySelector<HTMLElement>(".content")?.scrollTop ?? 0
  );
}

function onContentPointerLeave() {
  spotlightActive = false;
  if (spotlightRaf) {
    cancelAnimationFrame(spotlightRaf);
    spotlightRaf = 0;
  }
  const grid = itemGridRef.value;
  if (grid) {
    grid.style.setProperty("--spot-on", "0");
  }
  const stage = contentStageRef.value;
  if (stage) {
    stage.style.setProperty("--spot-on", "0");
  }
}

function onLiquidGlassMove(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  el.style.setProperty("--lg-x", `${(e.clientX - rect.left).toFixed(1)}px`);
  el.style.setProperty("--lg-y", `${(e.clientY - rect.top).toFixed(1)}px`);
  el.style.setProperty("--lg-on", "1");
}

function onLiquidGlassLeave(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null;
  if (!el) return;
  el.style.setProperty("--lg-on", "0");
}

function scheduleMainSearch(fn: () => void, ms: number) {
  const id = window.setTimeout(() => {
    mainSearchTimers.delete(id);
    fn();
  }, ms);
  mainSearchTimers.add(id);
  return id;
}

function prefersReducedMotion(): boolean {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function pressMainSearchCap(which: "mod" | "key") {
  if (which === "mod") {
    window.clearTimeout(mainSearchModTimer);
    mainSearchModDown.value = true;
    mainSearchModAt = performance.now();
  } else {
    window.clearTimeout(mainSearchKeyTimer);
    mainSearchKeyDown.value = true;
    mainSearchKeyAt = performance.now();
  }
}

function releaseMainSearchCap(which: "mod" | "key") {
  const at = which === "mod" ? mainSearchModAt : mainSearchKeyAt;
  const left = 150 - (performance.now() - at);
  const done = () => {
    if (which === "mod") mainSearchModDown.value = false;
    else mainSearchKeyDown.value = false;
  };
  if (which === "mod") {
    window.clearTimeout(mainSearchModTimer);
    if (left > 0) mainSearchModTimer = scheduleMainSearch(done, left);
    else done();
  } else {
    window.clearTimeout(mainSearchKeyTimer);
    if (left > 0) mainSearchKeyTimer = scheduleMainSearch(done, left);
    else done();
  }
}

function triggerMainSearchAnswer() {
  const bar = mainSearchBarRef.value;
  const keys = mainSearchKeysRef.value;
  if (bar && keys && !prefersReducedMotion()) {
    const br = bar.getBoundingClientRect();
    const kr = keys.getBoundingClientRect();
    const sc = br.width / (bar.offsetWidth || 1) || 1;
    const id = ++mainSearchRippleSeq;
    mainSearchRipples.value.push({
      id,
      x: (kr.left + kr.width / 2 - br.left) / sc,
      y: (kr.top + kr.height / 2 - br.top) / sc,
    });
    scheduleMainSearch(() => {
      mainSearchRipples.value = mainSearchRipples.value.filter((r) => r.id !== id);
    }, 800);
  }
  mainSearchPop.value = false;
  void nextTick(() => {
    if (bar) void bar.offsetWidth;
    mainSearchHit.value = true;
    mainSearchPop.value = true;
    window.clearTimeout(mainSearchHitTimer);
    window.clearTimeout(mainSearchPopTimer);
    mainSearchHitTimer = scheduleMainSearch(() => {
      mainSearchHit.value = false;
    }, 420);
    mainSearchPopTimer = scheduleMainSearch(() => {
      mainSearchPop.value = false;
    }, 600);
  });
}

function focusMainSearchWithChord(selectAll = true) {
  const rm = prefersReducedMotion();
  mainSearchKeyAsk.value = false;
  const wasHeld = mainSearchModDown.value;
  if (!wasHeld) pressMainSearchCap("mod");
  scheduleMainSearch(() => {
    pressMainSearchCap("key");
    triggerMainSearchAnswer();
    const input = document.querySelector<HTMLInputElement>("#main-search-input");
    if (input) {
      input.focus();
      if (selectAll) input.select();
    }
    scheduleMainSearch(() => {
      releaseMainSearchCap("key");
      if (!mainSearchModHeld) releaseMainSearchCap("mod");
    }, rm ? 110 : 170);
  }, wasHeld || rm ? 0 : 70);
}

function onMainSearchPointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest(".u471-clr")) return;
  mainSearchPressed = true;
  mainSearchDown.value = true;
  pressMainSearchCap("mod");
  const rm = prefersReducedMotion();
  scheduleMainSearch(() => {
    if (mainSearchPressed) pressMainSearchCap("key");
  }, rm ? 0 : 50);
}

function onMainSearchPointerRelease() {
  if (!mainSearchPressed) return;
  mainSearchPressed = false;
  mainSearchDown.value = false;
  releaseMainSearchCap("key");
  const rm = prefersReducedMotion();
  scheduleMainSearch(() => {
    if (!mainSearchModHeld) releaseMainSearchCap("mod");
  }, rm ? 0 : 40);
}

function onMainSearchClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null;
  if (target?.closest(".u471-clr")) return;
  const input = document.querySelector<HTMLInputElement>("#main-search-input");
  const alreadyFocused = Boolean(input && document.activeElement === input);
  if (e.detail === 0) {
    focusMainSearchWithChord(true);
  } else {
    triggerMainSearchAnswer();
    if (input && !alreadyFocused) input.focus();
  }
}

function clearMainSearch() {
  search.value = "";
  const input = document.querySelector<HTMLInputElement>("#main-search-input");
  input?.focus();
}

function resetMainSearchKeys() {
  mainSearchModHeld = false;
  mainSearchPressed = false;
  mainSearchDown.value = false;
  mainSearchKeyAsk.value = false;
  mainSearchModDown.value = false;
  mainSearchKeyDown.value = false;
}

function onMainSearchKeyUp(e: KeyboardEvent) {
  if (e.key === "Control" || e.key === "Meta" || e.key === "OS") {
    mainSearchModHeld = false;
    mainSearchKeyAsk.value = false;
    releaseMainSearchCap("mod");
  }
}

function updateSidebarPill(animate = true) {
  void nextTick(() => {
    const nav = sidebarNavRef.value;
    if (!nav) return;
    const activeBtn = nav.querySelector<HTMLElement>(
      `button.category[data-nav-index="${selected.value}"]`,
    );
    if (!activeBtn) return;
    if (!animate) sidebarPillReady.value = false;
    sidebarPillY.value = activeBtn.offsetTop;
    sidebarPillH.value = activeBtn.offsetHeight || 38;
    if (!sidebarPillReady.value) {
      requestAnimationFrame(() => {
        sidebarPillReady.value = true;
      });
    }
  });
}

function onSidebarCategoryKeydown(index: number, e: KeyboardEvent) {
  const nextIdx =
    e.key === "ArrowDown"
      ? index + 1
      : e.key === "ArrowUp"
        ? index - 1
        : null;
  if (nextIdx === null || nextIdx < 0 || nextIdx >= categories.value.length) {
    return;
  }
  e.preventDefault();
  const target = sidebarNavRef.value?.querySelector<HTMLElement>(
    `button.category[data-nav-index="${nextIdx}"]`,
  );
  target?.focus();
}

watch(
  [selected, categories, collapsed, screen, catsVisible, uiLanguage],
  () => {
    if (screen.value === "home" && catsVisible.value) {
      updateSidebarPill(sidebarPillReady.value);
    }
  },
  { flush: "post" },
);
const webEngines = ref<WebSearchEngine[]>([...defaultWebEngines]),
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
const moreMenuAnchor = ref<{ top: number; right: number } | null>(null);

function toggleMoreMenu(event: MouseEvent) {
  if (!moreMenuOpen.value) {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    moreMenuAnchor.value = {
      top: rect.bottom + 6,
      right: window.innerWidth - rect.right,
    };
  }
  moreMenuOpen.value = !moreMenuOpen.value;
}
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

function canUseMainSearchShortcut(): boolean {
  return (
    !isQuickWindow &&
    !isDialogPanelWindow &&
    screen.value === "home" &&
    !addDialogOpen.value &&
    !aboutDialogOpen.value &&
    !shortcutsHelpOpen.value &&
    !updateDialogOpen.value &&
    !removingItem.value &&
    !deletingCategory.value &&
    shortcutRecording.value === null
  );
}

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
    autoCheckUpdates.value ? t.value.toast_autocheck_on : t.value.toast_autocheck_off,
  );
}
async function setUpdateSource(next: UpdateSource, recheck = false) {
  updateSource.value = next;
  await api.settingsSet("update_source", next);
  const label =
    next === "gitee"
      ? "Gitee"
      : next === "github"
        ? "GitHub"
        : t.value.update_auto_full;
  toast(formatMessage(t.value.update_source_switched, { label }));
  if (recheck && desktop) {
    await checkUpdatesNow({ silent: true });
  }
}
async function checkUpdatesNow(options?: {
  openDialog?: boolean;
  silent?: boolean;
}) {
  if (!desktop) {
    if (!options?.silent) toast(t.value.update_desktop_only);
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
          ? formatMessage(t.value.toast_new_version, { version: res.latest_version })
          : formatMessage(t.value.toast_latest, { version: res.current_version }),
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
    message: t.value.update_preparing,
  };
  try {
    await api.downloadAndApplyUpdate({
      downloadUrl: info.exe_asset.download_url,
      expectedName: info.exe_asset.name,
      expectedSize: info.exe_asset.size,
      sha256Url: info.sha256_url,
    });
    toast(t.value.update_verified);
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    updateError.value = msg;
    toast(msg);
    updateDownloading.value = false;
  }
}
function closeTitlebarMenus(event?: Event) {
  closeContextMenu();
  // Clicking inside the overflow menu must not close it before the item's own
  // click handler runs; otherwise the menu unmounts on pointerdown and the
  // click lands on whatever is underneath.
  if (
    event?.target instanceof Element &&
    event.target.closest(".titlebar-more-menu, .titlebar-more-wrap")
  ) {
    return;
  }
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
    formatMessage(t.value.diag_app, { version: APP_VERSION }),
    t.value.diag_copyright,
    t.value.diag_license,
    formatMessage(t.value.diag_runtime, {
      env: desktop ? t.value.diag_runtime_desktop : t.value.diag_runtime_preview,
    }),
    formatMessage(t.value.diag_theme_skin, {
      theme: initialTheme.value,
      skin: skinLabel(skin.value),
      frost: frostedGlass.value ? t.value.on : t.value.off,
      opacity: windowOpacity.value,
    }),
    formatMessage(t.value.diag_stats, {
      items: items.value.length,
      categories: userCategories.value.length,
    }),
    formatMessage(t.value.diag_data_dir, {
      path: dataDirPath.value || t.value.diag_not_fetched,
    }),
    formatMessage(t.value.diag_hotkeys, {
      main: shortcuts.value.mainWindow,
      quick: shortcuts.value.quickSearch,
    }),
  ];
  try {
    await navigator.clipboard.writeText(lines.join("\n"));
    toast(t.value.diagnostics_copied);
  } catch {
    toast(t.value.clipboard_failed);
  }
}
function exitShineKy() {
  aboutDialogOpen.value = false;
  if (desktop) void api.exitApp();
  else toast(t.value.preview_cannot_quit);
}
const draggingItem = ref<LauncherItem | null>(null);
const draggingItemPos = ref({ x: 0, y: 0 });
const draggingItemTargetIndex = ref<number | null>(null);
const draggingItemOverId = ref<number | null>(null);
const draggingItemOverIndex = ref<number | null>(null);
const dragCandidate = ref<{
  item: LauncherItem;
  startX: number;
  startY: number;
  lastX: number;
  lastY: number;
  /** `performance.now()` when the pointer went down, for the hold timer. */
  startedAt: number;
} | null>(null);
/** Where the pointer sits inside the dragged tile, and the tile's footprint. */
const dragGrabOffset = { x: 0, y: 0 };
const dragTileSize = { w: 0, h: 0 };
/**
 * Collect-target debounce. Hovering an icon only turns it into a folder
 * preview after a short dwell, so passing over a row does not flicker every
 * tile into a folder on the way.
 */
const COLLECT_DWELL_MS = 260;
let collectDwellTimer = 0;
let collectDwellId: number | null = null;
/** The tile currently inside the collect zone (may still be dwelling). */
const dragCollectPendingId = ref<number | null>(null);
/** How far outside a tile the pointer may sit and still count as over it. */
const GAP_SLACK = 10;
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
const settingsPageKeys = [
  "tab_general",
  "tab_appearance",
  "tab_categories",
  "tab_items",
  "tab_quick_search",
  "tab_web_search",
  "tab_network",
  "tab_browser",
  "tab_env",
  "tab_backup",
  "tab_dialog_jump",
  "tab_dialog_panel",
] as const;
const settingsPages = computed(() =>
  settingsPageKeys.map((key) => t.value[key]),
);
const settingsScrollRef = ref<HTMLElement | null>(null);
const settingsActiveSection = ref(0);
const settingsSectionEls: (HTMLElement | null)[] = [];
let settingsScrollLockUntil = 0;
function setSettingsSectionRef(el: Element | ComponentPublicInstance | null, index: number) {
  settingsSectionEls[index] = el as HTMLElement | null;
}
function scrollToSettingsSection(index: number) {
  const scroller = settingsScrollRef.value;
  const target = settingsSectionEls[index];
  if (!scroller || !target) return;
  settingsActiveSection.value = index;
  // Hold the chosen section until the smooth scroll settles, then release.
  settingsScrollLockUntil = performance.now() + 700;
  const targetTop =
    target.getBoundingClientRect().top - scroller.getBoundingClientRect().top;
  scroller.scrollTo({ top: scroller.scrollTop + targetTop, behavior: "smooth" });
  window.clearTimeout(settingsScrollReleaseTimer);
  settingsScrollReleaseTimer = window.setTimeout(() => {
    settingsScrollLockUntil = 0;
  }, 720);
}
let settingsScrollReleaseTimer = 0;
function onSettingsScroll() {
  if (performance.now() < settingsScrollLockUntil) return;
  const scroller = settingsScrollRef.value;
  if (!scroller) return;
  const scrollTop = scroller.scrollTop;
  // A smooth scroll (from a nav click or programmatic scrollTo) animates the
  // position over several frames. Only settle the highlight once movement has
  // stopped, otherwise the spy lags one section behind during the animation.
  if (scrollTop !== lastSettingsScrollTop) {
    lastSettingsScrollTop = scrollTop;
    window.clearTimeout(settingsScrollSettleTimer);
    settingsScrollSettleTimer = window.setTimeout(onSettingsScroll, 120);
    return;
  }
  // At the very bottom the last section may not reach the top, so force it.
  if (scrollTop <= 0) {
    settingsActiveSection.value = 0;
    return;
  }
  if (scrollTop + scroller.clientHeight >= scroller.scrollHeight - 2) {
    settingsActiveSection.value = settingsPages.value.length - 1;
    return;
  }
  const scrollerTop = scroller.getBoundingClientRect().top;
  // The current section is the last one whose heading has reached the top
  // edge, so the highlight never runs ahead of the content.
  let active = 0;
  for (let i = 0; i < settingsSectionEls.length; i++) {
    const el = settingsSectionEls[i];
    if (!el) continue;
    const top = el.getBoundingClientRect().top - scrollerTop;
    if (top <= 1) active = i;
  }
  settingsActiveSection.value = active;
}
let lastSettingsScrollTop = -1;
let settingsScrollSettleTimer = 0;
const settingIcons = [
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
  ArrowUpRight,
  FolderOpen,
];
const initialTheme = ref<UiTheme>("system"),
  skin = ref("极光蓝"),
  corner = ref(65),
  windowOpacity = ref(100),
  tileHoverEffect = ref<TileHoverEffect>("spotlight"),
  mainAutoHideOnBlur = ref(false),
  frostedGlass = ref(false),
  gridIconSize = ref(40),
  perCategoryLayout = ref(false),
  coverFallbackStyle = ref<"classic" | "liquid">("liquid"),
  coverClassicColor = ref("#4365ed"),
  categoryTransition = ref<CategoryTransition>("ink"),
  appBackgroundImage = ref<string | null>(null),
  quickSearchBackgroundImage = ref<string | null>(null),
  categoryConfigOpen = ref<string | null>(null),
  categoryConfigTab = ref<"layout" | "cover" | "behavior">("layout"),
  categoryPrefs = ref<Record<string, CategoryPrefs>>({}),
  themeColors: [string, string][] = [
    ["#4365ed", "#22bbcf"],
    ["#8651dc", "#e48bbe"],
    ["#008977", "#72c985"],
    ["#c45524", "#ffb450"],
    ["#526073", "#95aabb"],
  ],
  skinNames = ["极光蓝", "鸢尾紫", "松石绿", "落日橙", "石墨灰"];
const skinNameKeys = [
  "skin_aurora",
  "skin_iris",
  "skin_teal",
  "skin_sunset",
  "skin_graphite",
] as const;
function skinLabel(name: string): string {
  const idx = skinNames.indexOf(name);
  return idx >= 0 ? t.value[skinNameKeys[idx]] : name;
}
const activeItem = computed(() =>
  items.value.filter(
    (x) =>
      !pocketMemberIds.value.has(x.id) &&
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
    await refreshPockets();
  } catch (e) {
    toast(formatMessage(t.value.toast_read_failed, { error: String(e) }));
  }
}
async function refreshPockets() {
  if (!desktop) return;
  try {
    pockets.value = await api.pocketList();
    const members = await api.pocketMemberIds();
    pocketMemberIds.value = new Set(members);
  } catch {
    pockets.value = [];
    pocketMemberIds.value = new Set();
  }
}
async function refreshInstalled() {
  if (!desktop) return;
  try {
    installedPackages.value = await api.storeInstalled();
  } catch {
    installedPackages.value = [];
  }
}
function pocketEntriesOf(x: LauncherItem) {
  const id = Number(x.target.replace("pocket://", ""));
  return pockets.value.find((p) => p.id === id)?.entries ?? [];
}
/**
 * The nine preview slots of a folder tile, padded with empty placeholders so a
 * folder with only two entries still renders a full 3×3 block.
 */
function pocketPreviewSlots(x: LauncherItem): (LauncherItem | null)[] {
  const entries = pocketEntriesOf(x).slice(0, 9);
  return Array.from({ length: 9 }, (_, i) => entries[i] ?? null);
}
/**
 * Icon for a folder preview cell. Tools use their own manifest icon just
 * like they do outside, so a folder shows what it actually contains.
 */
function pocketPreviewIcon(p: LauncherItem): string | null {
  return tileIcon(p);
}
function isPocket(x: LauncherItem) {
  return x.kind === "收纳格";
}
function isTool(x: LauncherItem) {
  return x.kind === "工具" && x.target.startsWith("skext://");
}
/**
 * The icon a tile should show. A user-set or manifest-declared icon wins over
 * the icon extracted from the file itself; tool manifests declare theirs in
 * `custom_icon`, so reading only `icon` would hide every tool icon.
 */
function tileIcon(x: LauncherItem): string | null {
  return x.custom_icon || x.icon || null;
}
/**
 * True once the dragged icon has dwelt on this (non-pocket) tile long enough
 * to confirm a collect. Until then the tile keeps its normal look, so passing
 * over a row does not flash every tile into a folder preview.
 */
function isPocketPreviewTarget(x: LauncherItem): boolean {
  return (
    Boolean(draggingItem.value) &&
    draggingItem.value?.id !== x.id &&
    dragOverCollectId.value === x.id &&
    !isPocket(x)
  );
}
/**
 * Translate a tile to the slot it occupies while the dragged one is out of
 * the flow. The shift is measured against the dragged tile's own position so
 * it works for the grid, list and cover layouts alike.
 */
function tileShiftStyle(x: LauncherItem, index: number): Record<string, string> {
  // The dragged tile follows the pointer instead of staying in its slot.
  if (draggingItem.value?.id === x.id) {
    return {
      // Keeps its slot in the grid so nothing slides into the gap; the
      // floating copy that follows the pointer is drawn separately.
      visibility: "hidden",
    };
  }
  const display = dragDisplayIndex.value.get(x.id);
  if (display === undefined) {
    return {};
  }
  if (display === index) return {};
  const m = gridMetrics.value;
  if (!m) return {};
  // Decompose into row/column steps: both indices are real grid slots, so
  // their column difference is what moves a tile sideways and the rows
  // follow. A plain `delta % cols` would send a leftward move to the
  // previous row instead of one slot left.
  const { x: dx, y: dy } = cellTranslate(m, index, display);
  if (!dx && !dy) return {};
  return {
    transform: `translate(${dx}px, ${dy}px)`,
    transition: "transform 0.22s cubic-bezier(0.2, 0.8, 0.2, 1)",
    zIndex: "2",
  };
}
/**
 * What the preview folder shows while hovering: the target icon and the icon
 * being dragged, i.e. exactly what the folder will contain once dropped.
 */
function pocketPreviewEntries(x: LauncherItem): LauncherItem[] {
  const dragged = draggingItem.value;
  return dragged && dragged.id !== x.id ? [x, dragged] : [x];
}
async function openPocket(x: LauncherItem) {
  const id = Number(x.target.replace("pocket://", ""));
  const pocket = pockets.value.find((p) => p.id === id);
  if (!pocket) {
    notifyError("收纳格不存在");
    return;
  }
  pocketCategoryIndex.value = selected.value;
  drawerPocket.value = pocket;
  // The folder grows out of the clicked tile; fall back to the viewport
  // centre when the tile is scrolled out of view.
  const tile = document.querySelector<HTMLElement>(`.item-grid .item-tile[data-pocket-id="${id}"]`);
  const rect = tile?.getBoundingClientRect();
  pocketDrawerRef.value?.openFolder(
    pocket,
    rect ?? new DOMRect(window.innerWidth / 2 - 31, window.innerHeight / 2 - 34, 62, 68),
  );
}
function closePocketDrawer() {
  pocketCategoryIndex.value = null;
}
function onPocketLaunch(item: LauncherItem) {
  triggerLaunch(item);
}
async function onPocketChanged() {
  await reload();
}
async function onPocketAddFromDialog(pocketId: number) {
  // Reuse the item editor; after it saves, move the new item into the pocket.
  addDialogOpen.value = true;
  addType.value = desktop ? "文件" : "网址";
  pendingPocketId.value = pocketId;
}
const pendingPocketId = ref<number | null>(null);
async function onPocketDissolve(pocketId: number, mode: "keep" | "delete") {
  try {
    const n = await api.pocketDissolve(pocketId, mode);
    pocketDrawerRef.value?.close();
    await reload();
    toast(formatMessage(t.value.pocket_dissolved, { count: n }));
  } catch (e) {
    notifyError(e);
  }
}
async function createPocketFromSelection(itemIds: number[]) {
  const name = window.prompt(t.value.pocket_name, t.value.pocket_name_placeholder);
  if (!name) return;
  try {
    await api.pocketCreate(name.trim(), categories.value[selected.value] ?? "常用收藏", itemIds);
    await reload();
    toast(formatMessage(t.value.pocket_created, { name: name.trim() }));
  } catch (e) {
    notifyError(e);
  }
}
function openPocketDialog() {
  pocketDialogName.value = "";
  pocketDialogOpen.value = true;
  nextTick(() => pocketDialogInput.value?.focus());
}
async function confirmPocketCreate() {
  const name = pocketDialogName.value.trim();
  if (!name || pocketDialogBusy.value) return;
  pocketDialogBusy.value = true;
  try {
    await api.pocketCreate(
      name,
      categories.value[selected.value] ?? "常用收藏",
      [],
    );
    pocketDialogOpen.value = false;
    await reload();
    toast(formatMessage(t.value.pocket_created, { name }));
  } catch (e) {
    notifyError(e);
  } finally {
    pocketDialogBusy.value = false;
  }
}
function isScreen(name: Screen): boolean {
  return (screen.value as Screen) === name;
}
async function installSkpackFromPath(path: string) {
  try {
    const result = await api.storeInstall(path, "import", null);
    if (result.needs_trust) {
      // Defer to the store view, which owns the trust dialog.
      pendingTrustPath.value = path;
      pendingTrustFp.value = result.fingerprint ?? "";
      void refreshInstalled();
      screen.value = "store";
      return;
    }
    await refreshInstalled();
    toast(`已安装 ${result.package.id}@${result.package.version}`);
  } catch (e) {
    notifyError(e);
  }
}
const pendingTrustPath = ref<string | null>(null);
const pendingTrustFp = ref("");
function openStore() {
  void refreshInstalled();
  screen.value = "store";
}
function launchTool(target: string) {
  // Tools open in their own window; the launcher stays on whatever it showed.
  api.openToolWindow(target).catch((e) => notifyError(e));
}
async function seedDemo() {
  if (!window.confirm(t.value.demo_confirm)) return;
  try {
    await api.addItem(
      t.value.demo_site_name,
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
  addCoverImage = ref<string | null>(null),
  addCoverCleared = ref(false),
  addRunAsAdmin = ref(false),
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
  toast(formatMessage(t.value.toast_loba_picked, { name: entry.name }));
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
    toast(t.value.toast_withicons_desktop);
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
  toast(formatMessage(t.value.toast_withicons_picked, { name: item.name, style: item.style }));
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
    return toast(t.value.toast_local_dir_desktop);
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
      toast(t.value.toast_dir_exists);
      return;
    }
    await persistLocalIconDirs([...localIconDirs.value, normalized]);
    toast(formatMessage(t.value.toast_dir_added, { path: folderDisplayName(normalized) }));
    await loadLocalIcons({ reset: true, forceRefresh: true });
  } catch (e) {
    notifyError(e);
  }
}
async function removeLocalIconDir(dir: string) {
  const next = localIconDirs.value.filter((d) => d !== dir);
  await persistLocalIconDirs(next);
  localIconSourceFilter.value = "全部";
  toast(formatMessage(t.value.toast_dir_removed, { path: folderDisplayName(dir) }));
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
      el.onerror = () => reject(new Error(t.value.image_decode_failed));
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
    toast(formatMessage(t.value.toast_local_icon_picked, { name: item.name }));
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
  if (curScreen === "settings" && typeof curTab === "number") {
    void nextTick(() => scrollToSettingsSection(curTab));
  }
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
        ? formatMessage(t.value.icons_extracted, { count: picked.length })
        : t.value.icon_custom_selected,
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
    return toast(t.value.url_required);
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
      toast(t.value.toast_site_meta);
    } else if (meta.title) {
      toast(t.value.toast_site_title_only);
    } else if (meta.favicons.length) {
      toast(t.value.toast_site_favicon);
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
  addCoverImage.value = null;
  addCoverCleared.value = false;
  addRunAsAdmin.value = false;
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
  addCoverImage.value = x.cover_image || null;
  addCoverCleared.value = false;
  addRunAsAdmin.value = Boolean(x.run_as_admin);
  addDialogOpen.value = true;
}
async function pickCoverImageFile() {
  try {
    const picked = await api.pickCoverImage();
    if (!picked) return;
    addCoverImage.value = picked;
    addCoverCleared.value = false;
    toast(t.value.cover_image_selected);
  } catch (e) {
    notifyError(e);
  }
}
function clearCoverImage() {
  addCoverImage.value = null;
  addCoverCleared.value = true;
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
  // Only ask when the user actually typed or picked something.
  if (addName.value.trim() || addTarget.value.trim() || addCoverImage.value) {
    if (!window.confirm(t.value.discard_changes)) return;
  }
  editingItemId.value = null;
  addType.value = desktop ? "文件" : "网址";
  addCoverImage.value = null;
  addCoverCleared.value = false;
  addRunAsAdmin.value = false;
  addDialogOpen.value = false;
}
async function saveItem() {
  const name = addName.value.trim(),
    target = addTarget.value.trim();
  if (!name) return toast(t.value.name_required);
  if (!target) return toast(t.value.target_required);
  if (
    addType.value === "网址" &&
    !(
      target.toLowerCase().startsWith("http://") ||
      target.toLowerCase().startsWith("https://")
    )
  )
    return toast(t.value.url_invalid);
  try {
    if (editingItemId.value !== null) {
      await api.updateItem(
        editingItemId.value,
        name,
        target,
        addType.value,
        itemCategory.value,
        addCustomIcon.value ?? "",
        addCoverImage.value ?? "",
        addCoverCleared.value,
        addRunAsAdmin.value,
      );
      toast(t.value.toast_item_updated);
    } else {
      const created = await api.addItem(
        name,
        target,
        addType.value,
        itemCategory.value,
        addCustomIcon.value,
        addCoverImage.value,
        addRunAsAdmin.value,
      );
      if (pendingPocketId.value != null) {
        await api.pocketAdd(pendingPocketId.value, created.id);
        pendingPocketId.value = null;
      }
      toast(t.value.toast_item_added);
    }
    await reload();
    editingItemId.value = null;
    addType.value = desktop ? "文件" : "网址";
    resetIconPickerState(null, null);
    addCoverImage.value = null;
    addCoverCleared.value = false;
    addRunAsAdmin.value = false;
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
    toast(formatMessage(t.value.toast_shortcut_created, { name: shortName }));
  } catch (e) {
    notifyError(e);
  }
}
async function sortCurrentCategoryByName() {
  closeContextMenu();
  if (categories.value[selected.value] === "最近使用") {
    sort.value = "name";
    toast(t.value.toast_sorted);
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
  toast(formatMessage(t.value.toast_cat_sorted, { name: translateCategory(cat) }));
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
    toast(x.kind === "网址" ? t.value.toast_url_copied : t.value.toast_path_copied);
  } catch {
    toast(t.value.clipboard_failed);
  }
}
function remove(x: LauncherItem) {
  // Open the confirm dialog first, then dismiss the menu in the same tick.
  // Reversing this order unmounts the menu before the state settles and the
  // dialog never appears.
  removingItem.value = x;
  closeContextMenu();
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
    toast(formatMessage(t.value.toast_item_removed, { name: target.name }));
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
function hitTestPocketTile(clientX: number, clientY: number): number | null {
  const tiles = document.querySelectorAll<HTMLElement>(".item-grid button.item-tile[data-pocket-id]");
  // Same slack as the tile hit test, so dropping into a folder is forgiving.
  const SNAP = 8;
  for (const tile of tiles) {
    const r = tile.getBoundingClientRect();
    if (clientX >= r.left - SNAP && clientX <= r.right + SNAP && clientY >= r.top - SNAP && clientY <= r.bottom + SNAP) {
      const id = Number(tile.dataset.pocketId);
      if (Number.isFinite(id)) return id;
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
  // Drop targets get a little slack so the user does not have to hit the
  // tile dead centre. The inset grows the box by a few pixels on each side.
  const SNAP = 8;
  for (let i = 0; i < tiles.length; i += 1) {
    const rect = tiles[i].getBoundingClientRect();
    if (
      clientX >= rect.left - SNAP &&
      clientX <= rect.right + SNAP &&
      clientY >= rect.top - SNAP &&
      clientY <= rect.bottom + SNAP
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
    toast(formatMessage(t.value.toast_reorder, { name: movingItem.name }));
  } catch (e) {
    notifyError(e);
  }
}
const draggingItemSourceIndex = computed(() => {
  if (!draggingItem.value) return -1;
  return sortedItems.value.findIndex((x) => x.id === draggingItem.value?.id);
});
/**
 * Geometry of the item grid, measured when a drag starts. Keeping it in a ref
 * means the placeholder, the shift and the hit test all agree on where the
 * cells are instead of each measuring the DOM separately.
 */
const gridMetrics = ref<GridMetrics | null>(null);
function measureGrid(): GridMetrics | null {
  const grid = itemGridRef.value;
  const first = grid?.querySelector<HTMLElement>(".item-tile");
  if (!grid || !first) return null;
  const gridRect = grid.getBoundingClientRect();
  const tileW = first.offsetWidth;
  const tileH = first.offsetHeight;
  const styles = getComputedStyle(first);
  const gap = parseFloat(styles.getPropertyValue("--cat-card-gap")) || 6;
  const cols = Math.max(1, Math.floor((grid.clientWidth + gap) / (tileW + gap)));
  return {
    cols,
    stepX: tileW + gap,
    stepY: tileH + gap,
    left: gridRect.left,
    top: gridRect.top,
    // The grid is padded 4px and pulled out by -4px, so cell 0 starts 4px
    // inside the border box.
    inset: 4,
    cellW: tileW,
    cellH: tileH,
  };
}
/**
 * Live drop index while dragging: where the dragged element would land if the
 * pointer were released now. Elements between the source and this index shift
 * by one slot to make room, which is what makes the grid feel like it yields.
 */
const dragDropIndex = ref<number | null>(null);
/** Set while the pointer is inside a tile's "collect me" zone. */
const dragOverCollectId = ref<number | null>(null);
/** Index each tile is displayed at after the shift, for the transform. */
const dragDisplayIndex = computed(() => {
  const map = new Map<number, number>();
  const list = sortedItems.value;
  const from = draggingItemSourceIndex.value;
  const to = dragDropIndex.value;
  if (from < 0 || to === null) return map;
  // The dragged tile keeps its slot (it is only hidden), so the neighbours
  // shift by one cell between the source and the insertion point.
  const shift = shiftMap({ from, to, count: list.length });
  list.forEach((item, i) => map.set(item.id, shift[i]));
  return map;
});
/**
 * Where the empty slot that the dragged tile will land in is drawn. It is the
 * gap the other tiles have made, so the user sees exactly what will happen
 * before releasing.
 */
const dragPlaceholderStyle = computed((): Record<string, string> => {
  const index = dragDropIndex.value;
  const m = gridMetrics.value;
  if (index === null || !m) return {};
  const rect = placeholderRect(m, index);
  return {
    left: `${m.inset + rect.left}px`,
    top: `${m.inset + rect.top}px`,
    width: `${rect.width}px`,
    height: `${rect.height}px`,
  };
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
    toast(formatMessage(t.value.toast_moved_cat, { name: item.name, category: translateCategory(targetCategory) }));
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
  dragCandidate.value = {
    item: x,
    startX: event.clientX,
    startY: event.clientY,
    lastX: event.clientX,
    lastY: event.clientY,
    startedAt: performance.now(),
  };
  dragPhase.value = "pressing";
  // Seed the hint position so the tooltip is already in the right place when
  // the hold elapses, rather than flashing in from the corner.
  draggingItemPos.value = { x: event.clientX, y: event.clientY };
  // The hold only *arms* the press; the icon is not lifted until the pointer
  // actually moves, so a long press that ends without movement is a click.
  window.clearTimeout(dragHoldTimer);
  dragHoldTimer = window.setTimeout(() => {
    if (!dragCandidate.value) return;
    dragPhase.value = nextPressPhase(
      dragPhase.value,
      { elapsedMs: DRAG_HOLD_MS, distancePx: 0 },
      DRAG_THRESHOLDS,
    ) ?? "pressing";
  }, DRAG_HOLD_MS);
  window.addEventListener("pointermove", onItemPointerMove);
  window.addEventListener("pointerup", onItemPointerUp);
  window.addEventListener("pointercancel", onItemPointerCancel);
}
/** How long a press must be held before it can turn into a drag. */
const DRAG_HOLD_MS = 550;
/** Movement (px) that counts as "the user is dragging", not a sloppy click. */
const DRAG_SLOP_PX = 8;
const DRAG_THRESHOLDS = { holdMs: DRAG_HOLD_MS, slopPx: DRAG_SLOP_PX };
let dragHoldTimer = 0;
/** The tile being pressed, in its current press phase. */
const dragPhase = ref<PressPhase>("pressing");
/**
 * The item the drag hint describes. While the press is merely armed the tile
 * has not been lifted yet, but the hint is already useful, so it shows from
 * the moment the hold elapses rather than only once the pointer moves.
 */
const dragHintItem = computed(
  () =>
    draggingItem.value ??
    (dragPhase.value === "armed" ? (dragCandidate.value?.item ?? null) : null),
);
/** Lift the icon off the grid and start following the pointer. */
function startDrag() {
  if (!dragCandidate.value || draggingItem.value) return;
  // Remember where inside the tile the press landed and how big the tile is,
  // so the fixed-position copy keeps its grip point and its footprint.
  const el = itemGridRef.value?.querySelector<HTMLElement>(
    `.item-tile[data-item-id="${dragCandidate.value.item.id}"]`,
  );
  const rect = el?.getBoundingClientRect();
  dragGrabOffset.x = rect ? dragCandidate.value.lastX - rect.left : 0;
  dragGrabOffset.y = rect ? dragCandidate.value.lastY - rect.top : 0;
  dragTileSize.w = rect?.width ?? 0;
  dragTileSize.h = rect?.height ?? 0;
  gridMetrics.value = measureGrid();
  dragPhase.value = "dragging";
  draggingItem.value = dragCandidate.value.item;
  draggingItemPos.value = { x: dragCandidate.value.lastX, y: dragCandidate.value.lastY };
}
/** End the press without dropping anything (cancelled or a plain click). */
function endPress() {
  window.clearTimeout(dragHoldTimer);
  cleanupItemDragListeners();
  dragCandidate.value = null;
  dragPhase.value = "pressing";
}
function onItemPointerMove(event: PointerEvent) {
  if (!dragCandidate.value) return;
  dragCandidate.value.lastX = event.clientX;
  dragCandidate.value.lastY = event.clientY;
  const dist = Math.hypot(
    event.clientX - dragCandidate.value.startX,
    event.clientY - dragCandidate.value.startY,
  );
  if (!draggingItem.value) {
    const next = nextPressPhase(
      dragPhase.value,
      { elapsedMs: performance.now() - dragCandidate.value.startedAt, distancePx: dist },
      DRAG_THRESHOLDS,
    );
    // null means the gesture was cancelled (moved before the hold elapsed).
    if (next === null) {
      endPress();
      return;
    }
    dragPhase.value = next;
    // Keep the hint glued to the pointer while armed, so it does not lag
    // behind when the drag finally starts.
    if (next === "armed") {
      draggingItemPos.value = { x: event.clientX, y: event.clientY };
    }
    if (next === "dragging") startDrag();
    return;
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
    dragDropIndex.value = null;
    cancelCollectDwell();
  } else {
    updateDragTarget(event.clientX, event.clientY);
  }
}

/**
 * Decide what the pointer is over: a gap between tiles (sort there) or the
 * centre of a tile (collect into it). A folder's whole body is a collect zone;
 * for a plain icon only the middle counts, so the edges still sort.
 */
/**
 * Decide what the pointer is over and update the preview.
 *
 * Everything here is computed from the grid's *original* cell layout, never
 * from the DOM. Reading tile rectangles back would create a feedback loop:
 * the placeholder moves → neighbours shift → a different tile is under the
 * pointer → a different placeholder → neighbours shift back. That loop is
 * what made tiles oscillate between their normal look and the folder preview.
 */
function updateDragTarget(clientX: number, clientY: number) {
  const active = draggingItem.value;
  draggingItemOverId.value = null;
  draggingItemOverIndex.value = null;
  if (!active) {
    dragDropIndex.value = null;
    return;
  }
  const m = gridMetrics.value ?? measureGrid();
  if (!m) return;
  gridMetrics.value = m;
  const list = sortedItems.value;
  const from = draggingItemSourceIndex.value;
  if (from < 0 || list.length === 0) {
    dragDropIndex.value = null;
    return;
  }
  const clamp = (value: number, min: number, max: number) =>
    value < min ? min : value > max ? max : value;

  // Pointer position in grid units. Col/row may be fractional and are not
  // clamped yet, so "how far into the cell" is available for hysteresis.
  const gx = (clientX - m.left - m.inset) / m.stepX;
  const gy = (clientY - m.top - m.inset) / m.stepY;
  const col = Math.floor(gx);
  const row = Math.floor(gy);
  // Outside the grid on any side: nothing to sort against, so the tile goes
  // back to its slot on release. Only the far right/bottom edges extend, so
  // dropping past the last tile still reads as "append to the end".
  const inGrid =
    gx >= -GAP_SLACK / m.stepX &&
    gy >= -GAP_SLACK / m.stepY &&
    gx <= m.cols + GAP_SLACK / m.stepX &&
    gy * m.cols <= list.length + m.cols;
  if (!inGrid) {
    cancelCollectDwell();
    dragDropIndex.value = null;
    return;
  }
  const c = clamp(Math.floor(gx), 0, m.cols - 1);
  const cellIndex = row * m.cols + c;
  const offset = { x: gx - c, y: gy - row };

  // A confirmed collect latches for as long as the pointer stays anywhere in
  // that cell. Without this, the next frame would fall through to the sort
  // branch, clear the preview and move the neighbours back, and the tile
  // would flip between its normal look and the folder preview every frame.
  if (dragOverCollectId.value !== null) {
    const latched = list[cellIndex];
    if (latched && latched.id === dragOverCollectId.value) {
      draggingItemOverId.value = latched.id;
      draggingItemOverIndex.value = cellIndex;
      return;
    }
  }

  // --- Collect zone -------------------------------------------------------
  // Which tile *originally* sits in this cell? The dragged tile keeps its
  // cell (it is only hidden), so this lookup is stable no matter how the
  // neighbours are currently shifted.
  const under = list[cellIndex];
  if (under && under.id !== active.id) {
    // The cell's inner box in viewport coordinates, derived from the metrics
    // rather than measured from a (possibly translated) element.
    const cx = m.left + m.inset + c * m.stepX;
    const cy = m.top + m.inset + row * m.stepY;
    const nx = (clientX - cx) / m.cellW;
    const ny = (clientY - cy) / m.cellH;
    const inCore = nx > 0.25 && nx < 0.75 && ny > 0.25 && ny < 0.75;
    // Once the folder preview is up it latches for the whole cell, so drifting
    // out of the core does not flicker the preview away.
    const holding =
      dragOverCollectId.value === under.id &&
      nx > 0.12 && nx < 0.88 && ny > 0.12 && ny < 0.88;
    const canCollect =
      !isPocket(active) && (isPocket(under) || inCore || holding);
    if (canCollect) {
      // Sorting must not run while a collect is pending or latched, otherwise
      // the neighbours shift and the tile under the pointer keeps changing,
      // which is exactly the icon ↔ folder oscillation.
      dragDropIndex.value = null;
      draggingItemOverIndex.value = null;
      startCollectDwell(under.id);
      draggingItemOverId.value = under.id;
      return;
    }
  }
  cancelCollectDwell();

  // --- Sort ---------------------------------------------------------------
  // The insertion point comes from the cell under the pointer, with
  // hysteresis on the within-cell position so the preview does not flip
  // sides while the pointer sits near a cell's middle.
  // Past the last tile the cell index runs off the end of the list; clamp so
  // the answer stays a valid gap (0..length).
  const to = insertionIndex(
    offset,
    clamp(cellIndex, 0, list.length - 1),
    dragDropIndex.value,
    from,
  );
  // Dropping back into the source's own gap is a no-op.
  dragDropIndex.value = to === from ? null : to;
  if (dragDropIndex.value === null) return;
  // The hovered tile is the one the gap sits in front of, in *display* terms,
  // so the hint names the neighbour the user is actually pointing at.
  const hovered = list[dragDropIndex.value];
  if (hovered) {
    draggingItemOverId.value = hovered.id;
    draggingItemOverIndex.value = dragDropIndex.value;
  }
}

/** Begin (or keep) the dwell that turns `id` into a folder preview. */
function startCollectDwell(id: number) {
  if (dragOverCollectId.value === id) return;
  // Already dwelling over this tile: let the timer run.
  if (dragCollectPendingId.value === id && collectDwellTimer) return;
  cancelCollectDwell();
  dragCollectPendingId.value = id;
  collectDwellId = id;
  collectDwellTimer = window.setTimeout(() => {
    if (collectDwellId !== id) return;
    dragOverCollectId.value = id;
    // Once the preview is up, sorting must not fight it.
    dragDropIndex.value = null;
    collectDwellTimer = 0;
  }, COLLECT_DWELL_MS);
}

/** Drop any pending dwell without triggering the preview. */
function cancelCollectDwell() {
  if (collectDwellTimer) {
    window.clearTimeout(collectDwellTimer);
    collectDwellTimer = 0;
  }
  collectDwellId = null;
  dragCollectPendingId.value = null;
  dragOverCollectId.value = null;
}
function onItemPointerUp(event: PointerEvent) {
  cleanupItemDragListeners();
  window.clearTimeout(dragHoldTimer);
  // A press that never reached the dragging phase is a click: leave the
  // click handler alone so it launches the item. Only a real drag suppresses
  // the click, which is what makes a long press without movement harmless.
  const wasDrag = dragPhase.value === "dragging";
  dragCandidate.value = null;
  dragPhase.value = "pressing";
  // Snapshot before clearing: a dwell that had not elapsed yet must not
  // collect, so only an already-confirmed preview counts.
  const collectId = dragOverCollectId.value;
  cancelCollectDwell();
  const active = draggingItem.value;
  const targetIdx = active
    ? hitTestUserCategoryIndex(event.clientX, event.clientY)
    : null;
  const dropIndex = dragDropIndex.value;
  draggingItem.value = null;
  draggingItemTargetIndex.value = null;
  draggingItemOverId.value = null;
  draggingItemOverIndex.value = null;
  dragDropIndex.value = null;
  if (active && wasDrag) {
    suppressNextItemClick = true;
    window.clearTimeout(suppressClickTimer);
    suppressClickTimer = window.setTimeout(() => {
      suppressNextItemClick = false;
    }, 100);
    // 1. Collect: released inside a tile's core.
    if (collectId !== null) {
      const target = sortedItems.value.find((x) => x.id === collectId);
      if (target && !isPocket(active)) {
        if (isPocket(target)) {
          void api.pocketAdd(collectId, active.id).then(reload).catch(notifyError);
        } else {
          void createPocketFromDrop(target, active);
        }
        return;
      }
    }
    // 2. Sort: released on a gap.
    if (dropIndex !== null) {
      void dropItemAt(active, dropIndex);
      return;
    }
    // 3. Blank area: fall through and just cancel.
    if (targetIdx !== null) {
      const targetCategory = userCategories.value[targetIdx];
      if (targetCategory && targetCategory !== active.category) {
        void moveItemToCategory(active, targetCategory);
      }
    }
  }
}

/** Move the dragged item to `index` in the current category's order. */
async function dropItemAt(item: LauncherItem, index: number) {
  if (categories.value[selected.value] === "最近使用") return;
  const current = sortedItems.value.filter((x) => x.id !== item.id);
  const clamped = Math.max(0, Math.min(index, current.length));
  current.splice(clamped, 0, item);
  if (sort.value !== "manual") sort.value = "manual";
  try {
    await api.reorderItems(current.map((x) => x.id));
    await reload();
  } catch (e) {
    notifyError(e);
  }
}

/** Turn a dropped-on icon plus the dragged icon into a new pocket. */
async function createPocketFromDrop(target: LauncherItem, dragged: LauncherItem) {
  try {
    const category = categories.value[selected.value] ?? target.category;
    const name = t.value.pocket_default_name;
    await api.pocketCreateAt(name, category, [target.id, dragged.id], target.id);
    await reload();
    toast(formatMessage(t.value.pocket_created, { name }));
  } catch (e) {
    notifyError(e);
  }
}
function onItemPointerCancel() {
  cleanupItemDragListeners();
  window.clearTimeout(dragHoldTimer);
  cancelCollectDwell();
  dragCandidate.value = null;
  dragPhase.value = "pressing";
  draggingItem.value = null;
  draggingItemTargetIndex.value = null;
  draggingItemOverId.value = null;
  draggingItemOverIndex.value = null;
  dragDropIndex.value = null;
  dragOverCollectId.value = null;
}
function open(x: LauncherItem) {
  triggerLaunch(x);
}
function onItemClick(x: LauncherItem) {
  if (suppressNextItemClick) return;
  selectedItemId.value = x.id;
  if (currentPrefs.value.openMode === "click") triggerLaunch(x);
}
function onItemDoubleClick(x: LauncherItem) {
  if (suppressNextItemClick) return;
  selectedItemId.value = x.id;
  triggerLaunch(x);
}
function triggerLaunch(x: LauncherItem) {
  const now = Date.now();
  if (lastLaunchedId === x.id && now - lastLaunchedAt < currentPrefs.value.dblclickSpeed)
    return;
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
  if (isTool(x)) {
    launchTool(x.target);
    return;
  }
  if (isPocket(x)) {
    openPocket(x);
    return;
  }
  try {
    await api.launchItem(x.id);
    if (screen.value === "quick") {
      hideQuick();
    } else {
      screen.value = "home";
      if (
        (perCategoryLayout.value
          ? currentPrefs.value.autoHideOnLaunch
          : hideMainOnLaunch.value) &&
        desktop
      ) {
        void currentWindow.hide().catch(() => {});
      }
    }
  } catch (e) {
    notifyError(e);
  }
}
function selectCategory(index: number, origin?: { x: number; y: number }) {
  if (suppressNextCategoryClick) return;
  const changed = selected.value !== index;
  selected.value = index;
  if (changed) applyCategoryLayoutPreference();
  if (changed) {
    triggerCategoryTransition(index, categoryTransition.value, origin);
  }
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
  toast(formatMessage(t.value.toast_cat_reorder, { name: translateCategory(moved) }));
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
    toast(autostart.value ? t.value.toast_autostart_on : t.value.toast_autostart_off);
  } catch (e) {
    notifyError(e);
  }
}
function toggleStartHidden() {
  startHidden.value = !startHidden.value;
  void api.settingsSet("start_hidden", String(startHidden.value));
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
  if (!name || name.length > 40) return toast(t.value.cat_name_invalid);
  if (name === "最近使用" || userCategories.value.includes(name)) {
    return toast(t.value.cat_exists);
  }
  userCategories.value = [...userCategories.value, name];
  newCategoryName.value = "";
  await saveUserCategories();
  toast(formatMessage(t.value.toast_cat_created, { name }));
}
function startRenameCategory(name: string) {
  renamingCategory.value = name;
  renameCategoryInput.value = name;
}
async function confirmRenameCategory(oldName: string) {
  const next = renameCategoryInput.value.trim();
  if (!next || next.length > 40) return toast(t.value.cat_name_invalid);
  if (next === oldName) {
    renamingCategory.value = null;
    return;
  }
  if (next === "最近使用" || userCategories.value.includes(next)) {
    return toast(t.value.cat_name_exists);
  }
  try {
    await api.renameCategory(oldName, next);
    userCategories.value = userCategories.value.map((c) =>
      c === oldName ? next : c,
    );
    await saveUserCategories();
    await reload();
    renamingCategory.value = null;
    toast(formatMessage(t.value.toast_cat_renamed, { name: next }));
  } catch (e) {
    notifyError(e);
  }
}
async function deleteCategory(name: string) {
  if (name === "常用收藏") return toast(t.value.cat_favorites_locked);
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
    toast(formatMessage(t.value.toast_cat_deleted, { name }));
  } catch (e) {
    notifyError(e);
  }
}
async function runInvalidItemCheck() {
  try {
    invalidItems.value = await api.checkInvalidItems();
    if (!invalidItems.value.length) {
      toast(t.value.check_all_valid);
    } else {
      toast(formatMessage(t.value.invalid_count, { count: invalidItems.value.length }));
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
    return toast(t.value.keyword_invalid);
  }
  if (!name) return toast(t.value.engine_name_required);
  if (
    !(
      urlTemplate.startsWith("http://") || urlTemplate.startsWith("https://")
    ) ||
    !urlTemplate.includes("{query}")
  ) {
    return toast(t.value.url_template_required);
  }
  if (webEngines.value.some((e) => e.keyword === keyword)) {
    return toast(t.value.keyword_exists);
  }
  webEngines.value = [...webEngines.value, { keyword, name, urlTemplate }];
  newEngineKeyword.value = "";
  newEngineName.value = "";
  newEngineUrl.value = "";
  await saveWebEngines();
  toast(formatMessage(t.value.engine_added, { name }));
}
async function removeWebEngine(keyword: string) {
  if (webEngines.value.length <= 1) return toast(t.value.engine_keep_one);
  webEngines.value = webEngines.value.filter((e) => e.keyword !== keyword);
  if (defaultWebEngine.value === keyword) {
    defaultWebEngine.value = webEngines.value[0].keyword;
  }
  await saveWebEngines();
  toast(t.value.engine_removed);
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
  proxyTestStatus.value = t.value.testing;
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
  toast(t.value.browser_saved);
}
async function pickCustomBrowser() {
  const picked = await api.chooseTarget("file");
  if (!picked) return;
  if (!picked.toLowerCase().endsWith(".exe")) {
    return toast(t.value.choose_browser_exe);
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
    return toast(t.value.env_name_invalid);
  }
  if (!value) return toast(t.value.env_value_required);
  const next = envVars.value.filter((item) => item.key !== key);
  next.push({ key, value });
  envVars.value = next;
  newEnvKey.value = "";
  newEnvValue.value = "";
  await saveEnvVars();
  toast(formatMessage(t.value.env_saved, { key }));
}
async function pickEnvFolder() {
  const p = await api.chooseFolder();
  if (p) newEnvValue.value = p;
}
async function removeEnvVar(key: string) {
  envVars.value = envVars.value.filter((item) => item.key !== key);
  await saveEnvVars();
  toast(formatMessage(t.value.env_removed, { key }));
}
async function openDataDirectory() {
  try {
    await api.openDataDir();
  } catch (e) {
    notifyError(e);
  }
}
async function onBackupRestored() {
  await reload();
  await syncSettings();
  await refreshInstalled();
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
    return toast(t.value.web_keyword_required);
  }
  try {
    await api.openWebUrl(candidate.url);
    hideQuick();
  } catch (e) {
    notifyError(e);
  }
}
function setQuickType(kindLabel: string) {
  const q = panelSearch.value.replace(/^\/(all|fo|f)\s*/i, "").trim();
  const isAll = kindLabel === t.value.everything_all;
  const isFolder = kindLabel === t.value.everything_folders;
  panelSearch.value = isAll ? `/all ${q}` : isFolder ? `/fo ${q}` : `/f ${q}`;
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
  if (!cmd) return toast(t.value.cmd_required);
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
      formatMessage(t.value.toast_terminal_ran, { shell: terminalShell.value === "powershell" ? "PowerShell" : "CMD" }),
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
  if (x.kind === "收纳格") return "收纳格";
  if (x.kind === "工具") return "工具";
  if (x.kind === "网址") return "网址";
  if (x.kind === "文件夹") return "文件夹";
  if (["exe", "lnk", "app", "msi"].includes(ext || "")) return "应用";
  if (["png", "jpg", "jpeg", "gif", "svg", "webp", "ico"].includes(ext || ""))
    return "图片";
  return "文件";
}
const sortedItems = computed(() => {
  const list = [...activeItem.value];
  const effectiveSort = perCategoryLayout.value
    ? currentPrefs.value.sortBy
    : sort.value;
  if (effectiveSort === "name") {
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
// ===== Dialog jump (文件夹跳转) =====
interface DialogJumpSettings {
  enabled: boolean;
  autoShow: boolean;
  scope: "favorites" | "all";
  panelRows: number;
  panelWidth: "auto" | number;
  recentFolders: number;
  includeSubfolders: boolean;
  autoJumpToCurrent: boolean;
  autoJumpOnOpen: boolean;
  defaultDir: string;
  elevatedHelper: boolean;
  dialogTypes: {
    standard: boolean;
    modern: boolean;
    classic: boolean;
    custom: boolean;
    archive: boolean;
  };
}
const defaultDialogJumpSettings: DialogJumpSettings = {
  enabled: true,
  autoShow: true,
  scope: "favorites",
  panelRows: 8,
  panelWidth: "auto",
  recentFolders: 10,
  includeSubfolders: true,
  autoJumpToCurrent: true,
  autoJumpOnOpen: false,
  defaultDir: "",
  elevatedHelper: false,
  dialogTypes: { standard: true, modern: true, classic: true, custom: true, archive: true },
};
const dialogJumpSettings = ref<DialogJumpSettings>({ ...defaultDialogJumpSettings });
const dialogFavorites = ref<string[]>([]);
/**
 * Recently used folders, newest first.
 *
 * Stored as `{ path, at }` pairs so the order reflects *when* a folder was
 * last jumped into rather than the order entries happened to be appended in.
 * The backend writes this on every successful jump, including the automatic
 * ones, so an auto-jump shows up here too.
 */
const dialogRecent = ref<string[]>([]);
const dialogRecentAt = ref<Map<string, number>>(new Map());
const dialogJumpEnabled = computed({
  get: () => dialogJumpSettings.value.enabled,
  set: (v) => { dialogJumpSettings.value.enabled = v; saveDialogJumpSettings(); },
});
const dialogAutoShow = computed({
  get: () => dialogJumpSettings.value.autoShow,
  set: (v) => { dialogJumpSettings.value.autoShow = v; saveDialogJumpSettings(); },
});
const dialogIncludeSub = computed({
  get: () => dialogJumpSettings.value.includeSubfolders,
  set: (v) => { dialogJumpSettings.value.includeSubfolders = v; saveDialogJumpSettings(); },
});
const dialogAutoCurrent = computed({
  get: () => dialogJumpSettings.value.autoJumpToCurrent,
  set: (v) => { dialogJumpSettings.value.autoJumpToCurrent = v; saveDialogJumpSettings(); },
});
const dialogAutoOnOpen = computed({
  get: () => dialogJumpSettings.value.autoJumpOnOpen,
  set: (v) => { dialogJumpSettings.value.autoJumpOnOpen = v; saveDialogJumpSettings(); },
});
const dialogElevatedHelper = computed({
  get: () => dialogJumpSettings.value.elevatedHelper,
  set: (v) => { dialogJumpSettings.value.elevatedHelper = v; saveDialogJumpSettings(); },
});
function dialogTypeEnabled(key: keyof DialogJumpSettings["dialogTypes"]) {
  return computed({
    get: () => dialogJumpSettings.value.dialogTypes[key],
    set: (v: boolean) => {
      dialogJumpSettings.value.dialogTypes[key] = v;
      saveDialogJumpSettings();
    },
  });
}
const dialogTypeStandard = dialogTypeEnabled("standard");
const dialogTypeModern = dialogTypeEnabled("modern");
const dialogTypeClassic = dialogTypeEnabled("classic");
const dialogTypeCustom = dialogTypeEnabled("custom");
const dialogTypeArchive = dialogTypeEnabled("archive");
function saveDialogJumpSettings() {
  void api.settingsSet("dialog_jump", JSON.stringify(dialogJumpSettings.value));
}
function saveDialogFavorites() {
  void api.settingsSet("dialog_favorites", JSON.stringify(dialogFavorites.value));
}
const newFavoritePath = ref("");
const newRecentCount = ref("10");
const newPanelRows = ref("8");
const newDefaultDir = ref("");
function addDialogFavorite(path?: string) {
  const p = (path ?? newFavoritePath.value).trim();
  if (!p) return toast(t.value.name_required);
  dialogFavorites.value = [p, ...dialogFavorites.value.filter((x) => x !== p)];
  newFavoritePath.value = "";
  saveDialogFavorites();
  toast(formatMessage(t.value.dp_added, { path: p }));
}
async function addDialogFavoriteViaPicker() {
  const dir = await api.chooseFolder();
  if (dir) addDialogFavorite(dir);
}
function removeDialogFavorite(path: string) {
  dialogFavorites.value = dialogFavorites.value.filter((x) => x !== path);
  saveDialogFavorites();
  toast(formatMessage(t.value.dp_removed, { path }));
}
function applyRecentFolders() {
  const n = Math.max(1, Math.min(50, Number(newRecentCount.value) || 10));
  newRecentCount.value = String(n);
  dialogJumpSettings.value.recentFolders = n;
  dialogRecent.value = dialogRecent.value.slice(0, n);
  saveDialogJumpSettings();
}
function applyPanelRows() {
  const n = Math.max(3, Math.min(20, Number(newPanelRows.value) || 8));
  newPanelRows.value = String(n);
  dialogJumpSettings.value.panelRows = n;
  saveDialogJumpSettings();
}
function applyDefaultDir() {
  dialogJumpSettings.value.defaultDir = newDefaultDir.value.trim();
  saveDialogJumpSettings();
}
async function pickDefaultDir() {
  const dir = await api.chooseFolder();
  if (dir) {
    newDefaultDir.value = dir;
    applyDefaultDir();
  }
}
const djStrategyRows = computed(() => [
  { label: t.value.dj_s_modern, desc: t.value.dj_s_modern_d },
  { label: t.value.dj_s_standard, desc: t.value.dj_s_standard_d },
  { label: t.value.dj_s_classic, desc: t.value.dj_s_classic_d },
  { label: t.value.dj_s_archive, desc: t.value.dj_s_archive_d },
  { label: t.value.dj_s_custom, desc: t.value.dj_s_custom_d },
]);
const isDialogPanelWindow = currentWindow.label === "dialog_panel";
// Nothing renders until settings and items are loaded, so the window never
// flashes in the default light theme or without content.
const appReady = ref(false);
const dialogPanelOpen = ref(false);
const dialogPanelJumpMode = ref(false);
const dialogPanelInfo = ref<DialogInfo | null>(null);
const dialogPanelPath = ref("");
const dialogPanelMessage = ref("");
const dialogPanelBusy = ref(false);
const dialogPanelSelectedIndex = ref(0);
const dialogQuickFolders = ref<string[]>([]);
/**
 * Folders found by the Everything-backed whole-disk search. Filled in as the
 * user types; cleared when the query is emptied.
 */
const dialogSearchedFolders = ref<string[]>([]);
let dialogFolderSearchTimer = 0;
let dialogFolderSearchSeq = 0;
const dialogPanelCandidates = computed(() => {
  const q = dialogPanelPath.value.trim().toLowerCase();
  const seen = new Set<string>();
  const base: string[] = [];
  for (const list of [
    dialogFavorites.value,
    dialogRecent.value,
    dialogQuickFolders.value,
    // Whole-disk results go last so pinned/recent folders keep winning when
    // they match too.
    dialogSearchedFolders.value,
  ]) {
    for (const raw of list) {
      const norm = raw.trim().replace(/[\\/]+$/, "");
      if (!norm) continue;
      const key = norm.toLowerCase();
      if (seen.has(key)) continue;
      seen.add(key);
      base.push(norm);
    }
  }
  if (!q) return base.slice(0, Math.max(3, dialogJumpSettings.value.panelRows));
  return base
    .filter((p) => p.toLowerCase().includes(q))
    .slice(0, Math.max(3, dialogJumpSettings.value.panelRows * 2));
});
function openDialogPanelPreview() {
  if (!desktop) return toast(t.value.update_desktop_only);
  void invoke("open_dialog_panel_preview");
}
async function refreshDialogPanelInfo() {
  dialogPanelInfo.value = await api.getDialogInfo();
}
async function refreshDialogQuickFolders() {
  try {
    dialogQuickFolders.value = await api.listDialogQuickFolders();
  } catch {
    // Keep existing candidates if query fails.
  }
}
/**
 * Search the whole disk for folders matching the current query.
 *
 * The panel's built-in candidates only cover open Explorer windows, launcher
 * folder items and three profile subfolders, so anything else on disk was
 * invisible. Everything closes that gap; when it is not running the panel
 * falls back to the built-in list, which is still correct, just narrower.
 */
async function runDialogFolderSearch(query: string) {
  const trimmed = query.trim();
  if (!trimmed) {
    dialogSearchedFolders.value = [];
    return;
  }
  const seq = ++dialogFolderSearchSeq;
  try {
    const folders = await api.searchDialogFolders(trimmed, 30);
    // A slower reply must not overwrite the results of a newer query.
    if (seq !== dialogFolderSearchSeq) return;
    dialogSearchedFolders.value = folders;
  } catch {
    if (seq === dialogFolderSearchSeq) dialogSearchedFolders.value = [];
  }
  dialogPanelSelectedIndex.value = 0;
}
watch(dialogPanelPath, (value) => {
  window.clearTimeout(dialogFolderSearchTimer);
  const trimmed = value.trim();
  if (!trimmed) {
    dialogSearchedFolders.value = [];
    return;
  }
  // Debounce: Everything is fast, but there is no reason to query on every
  // keystroke of a path the user is still typing.
  dialogFolderSearchTimer = window.setTimeout(() => {
    void runDialogFolderSearch(trimmed);
  }, 180);
});
async function performDialogJump(path: string) {
  if (!path.trim() || dialogPanelBusy.value) return;
  dialogPanelBusy.value = true;
  dialogPanelMessage.value = "";
  try {
    const res = await api.jumpDialogToFolder(path, dialogJumpSettings.value.elevatedHelper);
    if (res.ok) {
      const applied = res.appliedPath || path;
      dialogPanelMessage.value = formatMessage(t.value.dp_applied, { path: applied });
      // The backend records every successful jump (including the automatic
      // ones, which never pass through here), so read the list back rather
      // than writing our own copy — otherwise the two would fight.
      const appliedKey = applied.trim().replace(/[\\/]+$/, "").toLowerCase();
      const now = Date.now();
      dialogRecent.value = [
        applied,
        ...dialogRecent.value.filter((x) => x.toLowerCase() !== appliedKey),
      ].slice(0, dialogJumpSettings.value.recentFolders);
      dialogRecentAt.value = new Map(dialogRecentAt.value).set(appliedKey, now);
      if (res.requiresConfirmation) {
        setTimeout(() => { dialogPanelMessage.value = t.value.dp_confirm_needed; }, 1500);
      }
    } else {
      dialogPanelMessage.value = res.message;
    }
  } catch (e) {
    dialogPanelMessage.value = e instanceof Error ? e.message : String(e);
  } finally {
    dialogPanelBusy.value = false;
  }
}
async function closeDialogPanelWindow() {
  dialogPanelOpen.value = false;
  await api.closeDialogPanel();
}
function langSeparator(): string {
  return ["zh", "ja"].includes(uiLanguage.value) ? "，" : ", ";
}
function kindLabel(kind: string): string {
  if (kind === "文件") return t.value.kind_file;
  if (kind === "文件夹") return t.value.kind_folder;
  return t.value.kind_url;
}
function shortcutActionLabel(action: ShortcutAction): string {
  const map: Record<string, string> = {
    sourceNext: t.value.sc_act_sourceNext,
    sourcePrevious: t.value.sc_act_sourcePrevious,
    expandResults: t.value.sc_act_expandResults,
    closeQuick: t.value.sc_act_closeQuick,
    openSelected: t.value.sc_act_openSelected,
    moveSelectionUp: t.value.sc_act_moveSelectionUp,
    moveSelectionDown: t.value.sc_act_moveSelectionDown,
    dialogJump: t.value.sc_act_dialogJump,
    dialogPanel: t.value.sc_act_dialogPanel,
    preview: t.value.sc_act_preview,
  };
  return map[action] ?? action;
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
  document.body.dataset.skin = skinNames[k] || "极光蓝";
  document.body.classList.toggle("frosted", frostedGlass.value);
  document.body.dataset.tileHover = tileHoverEffect.value;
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
function applyCategoryVisualPrefs() {
  const p = currentPrefs.value;
  const root = document.documentElement.style;
  root.setProperty("--cat-card-gap", `${p.cardGap}px`);
  root.setProperty("--cat-list-row-height", `${p.listRowHeight}px`);
  root.setProperty("--cat-name-align", p.nameAlign);
  root.setProperty("--cat-cover-radius", `${p.coverRadius}px`);
  root.setProperty("--cat-cover-name-lines", String(p.coverNameLines));
  root.setProperty(
    "--cat-icon-chip",
    p.showIconChip ? "block" : "none",
  );
  root.setProperty(
    "--cat-cover-path-display",
    p.coverShowPath ? "block" : "none",
  );
}
function adjustGridIconSize(delta: number) {
  const next = Math.min(76, Math.max(28, Math.round(gridIconSize.value + delta)));
  if (next === gridIconSize.value) return;
  gridIconSize.value = next;
  applyGridIconSize();
  toast(formatMessage(t.value.toast_icon_size, { size: next }));
  saveGridIconSize(next);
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
  saveGridIconSize(gridIconSize.value, true);
}
function setLayout(v: "grid" | "list" | "cover") {
  layout.value = v;
  if (perCategoryLayout.value) {
    setCategoryPref(currentCategoryKey(), "layout", v);
  } else {
    unifiedLayout = v;
    void api.settingsSet("layout", v);
  }
}
function currentCategoryKey(): string {
  return categories.value[selected.value] || "常用收藏";
}
// Fallback for categories that have no per-category value yet. Without this,
// switching from a configured category to an unconfigured one would leave the
// previous category's layout on screen, which looked like "all categories
// changed together".
let unifiedLayout: "grid" | "list" | "cover" = "grid";
let unifiedIconSize = 40;
// Deterministic per-item hue so every auto cover keeps its own color
// across reloads, while the set of covers stays varied and saturated.
function coverHue(id: number): number {
  let h = (id * 2654435761) >>> 0;
  h ^= h >>> 15;
  h = Math.imul(h, 2246822519) >>> 0;
  h ^= h >>> 13;
  return h % 360;
}
// Precompute the two gradient stops for the classic cover. WebView2 drops
// color-mix() on pseudo-elements, so the mixing happens here instead.
function coverClassicStops(base: string): { light: string; dark: string } {
  const parse = (hex: string): [number, number, number] => {
    const m = hex.replace('#', '');
    const full = m.length === 3 ? m.split('').map((c) => c + c).join('') : m;
    const n = Number.parseInt(full, 16);
    if (!Number.isFinite(n) || full.length !== 6) return [67, 101, 237];
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  };
  const mix = (a: [number, number, number], b: [number, number, number], t: number) =>
    a.map((v, i) => Math.round(v + (b[i] - v) * t)) as [number, number, number];
  const rgb = (c: [number, number, number]) =>
    `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
  const src = parse(base);
  return {
    light: rgb(mix(src, [255, 255, 255], 0.32)),
    dark: rgb(mix(src, [34, 34, 34], 0.47)),
  };
}
const coverClassicStopsForCurrent = computed(() =>
  coverClassicStops(currentPrefs.value.coverClassicColor),
);
function saveGridIconSize(value: number, immediate = false) {
  const persist = () => {
    if (perCategoryLayout.value) {
      setCategoryPref(currentCategoryKey(), "iconSize", value);
    } else {
      unifiedIconSize = value;
      void api.settingsSet("grid_icon_size", String(value));
    }
  };
  window.clearTimeout(iconSizeSaveTimer);
  if (immediate) {
    persist();
    return;
  }
  iconSizeSaveTimer = window.setTimeout(persist, 220);
}
function applyCategoryLayoutPreference() {
  const prefs = currentPrefs.value;
  if (perCategoryLayout.value) {
    layout.value = prefs.layout;
    gridIconSize.value = Math.min(76, Math.max(28, Math.round(prefs.iconSize)));
    applyGridIconSize();
  }
  applyCategoryVisualPrefs();
}
function setPerCategoryLayout(enabled: boolean) {
  perCategoryLayout.value = enabled;
  void api.settingsSet("per_category_layout", String(enabled));
  if (enabled) {
    unifiedLayout = layout.value;
    unifiedIconSize = gridIconSize.value;
  } else {
    unifiedLayout = layout.value;
    unifiedIconSize = gridIconSize.value;
    void api.settingsSet("layout", layout.value);
    void api.settingsSet("grid_icon_size", String(gridIconSize.value));
  }
}
function setCoverFallbackStyle(style: "classic" | "liquid") {
  coverFallbackStyle.value = style;
  void api.settingsSet("cover_fallback_style", style);
}
function setCoverClassicColor(color: string) {
  coverClassicColor.value = color;
  void api.settingsSet("cover_classic_color", color);
}
function setCategoryTransition(mode: CategoryTransition) {
  categoryTransition.value = mode;
  void api.settingsSet("category_transition", mode);
}
async function pickAppBackground() {
  try {
    const picked = await api.pickCoverImage();
    if (!picked) return;
    appBackgroundImage.value = picked;
    void api.settingsSet("app_background", picked);
    toast(t.value.background_applied);
  } catch (e) {
    notifyError(e);
  }
}
function clearAppBackground() {
  appBackgroundImage.value = null;
  void api.settingsSet("app_background", "");
}
async function pickQuickSearchBackground() {
  try {
    const picked = await api.pickCoverImage();
    if (!picked) return;
    quickSearchBackgroundImage.value = picked;
    void api.settingsSet("quick_background", picked);
    toast(t.value.background_applied);
  } catch (e) {
    notifyError(e);
  }
}
function clearQuickSearchBackground() {
  quickSearchBackgroundImage.value = null;
  void api.settingsSet("quick_background", "");
}
async function pickCategoryBackground(categoryName: string) {
  try {
    const picked = await api.pickCoverImage();
    if (!picked) return;
    setCategoryPref(categoryName, "background", picked);
    toast(t.value.background_applied);
  } catch (e) {
    notifyError(e);
  }
}
function clearCategoryBackground(categoryName: string) {
  setCategoryPref(categoryName, "background", undefined);
}
// The main window shows the category background when the active category
// has one, otherwise the app-wide background.
const activeBackgroundImage = computed(
  () => currentPrefs.value.background ?? appBackgroundImage.value,
);
// Effective prefs for a category: its own overrides merged over the global
// fallbacks. Reading never mutates, so unconfigured categories stay clean.
function effectivePrefs(categoryName: string): CategoryPrefsResolved {
  const own = categoryPrefs.value[categoryName] ?? {};
  return {
    ...defaultCategoryPrefs,
    layout: unifiedLayout,
    iconSize: unifiedIconSize,
    coverFallback: coverFallbackStyle.value,
    coverClassicColor: coverClassicColor.value,
    sortBy: sort.value,
    openMode: openMode.value,
    showCount: true,
    emptyHint: true,
    autoHideOnLaunch: hideMainOnLaunch.value,
    ...own,
  };
}
const currentPrefs = computed(() =>
  effectivePrefs(categories.value[selected.value] || "常用收藏"),
);
function openCategoryConfig(categoryName: string) {
  categoryConfigOpen.value = categoryName;
  categoryConfigTab.value = "layout";
}
function closeCategoryConfig() {
  categoryConfigOpen.value = null;
}
function setCategoryPref<K extends keyof CategoryPrefs>(
  categoryName: string,
  key: K,
  value: CategoryPrefs[K],
) {
  const next = {
    ...categoryPrefs.value,
    [categoryName]: {
      ...(categoryPrefs.value[categoryName] ?? {}),
      [key]: value,
    },
  };
  categoryPrefs.value = next;
  void api.settingsSet("category_prefs", JSON.stringify(next));
  applyCategoryLayoutPreference();
}
function resetCategoryPrefs(categoryName: string) {
  const next = { ...categoryPrefs.value };
  delete next[categoryName];
  categoryPrefs.value = next;
  void api.settingsSet("category_prefs", JSON.stringify(next));
  applyCategoryLayoutPreference();
}
const currentCategoryUsesLiquidCover = computed(
  () => currentPrefs.value.coverFallback === "liquid",
);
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
      parts.push(formatMessage(t.value.toast_added, { count: res.added.length, category: translateCategory(targetCategory) }));
    }
    if (res.skipped_duplicates) {
      parts.push(formatMessage(t.value.toast_skipped, { count: res.skipped_duplicates }));
    }
    if (res.failed.length) {
      parts.push(formatMessage(t.value.toast_failed, { count: res.failed.length }));
    }
    toast(parts.join(langSeparator()) || t.value.toast_nothing_added);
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
  const target = e.target as HTMLElement | null;
  // Only drag from the titlebar's blank surface. Buttons and inputs stop
  // pointerdown propagation themselves, but this guard also protects any
  // future interactive child added to the header.
  if (
    e.button === 0 &&
    api.desktop &&
    !(target?.closest("button, a, input, select, textarea, [role='button']") ?? false)
  )
    void currentWindow
      .startDragging()
      .catch(() => {});
}
function hideMainWindowFromTitlebar() {
  if (!desktop) {
    screen.value = "home";
    return;
  }
  void invoke("hide_main_window").catch((error) => {
    void currentWindow.hide().catch((e) => notifyError(e ?? error));
  });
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
let modifierTapAt = 0;
let modifierTapKey = "";
function recordShortcut(event: KeyboardEvent) {
  if (shortcutRecording.value === null) return false;
  event.preventDefault();
  event.stopPropagation();
  if (event.key === "Backspace") {
    shortcutRecording.value = null;
    modifierTapAt = 0;
    modifierTapKey = "";
    if (desktop) void invoke("set_shortcut_recording", { recording: false });
    return true;
  }
  // A modifier or Space pressed twice within 420ms is recorded as
  // "Double <Key>", which lets an action be triggered by tapping it twice
  // instead of holding a chord.
  // Space is special: on its own it is a "Double Space" candidate, but with
  // a modifier held it is an ordinary key, so `Alt+Space` must reach the
  // chord path below instead of being swallowed as a bare tap.
  const isBareSpace =
    event.code === "Space" &&
    !event.ctrlKey &&
    !event.altKey &&
    !event.shiftKey &&
    !event.metaKey;
  if (["Alt", "Control", "Shift", "Meta"].includes(event.key) || isBareSpace) {
    const now = performance.now();
    if (event.repeat) return true;
    if (modifierTapKey === event.key && now - modifierTapAt < 420) {
      const modName =
        event.key === "Control"
          ? "Ctrl"
          : event.key === "Meta"
            ? "Win"
            : event.key === " "
              ? "Space"
              : event.key;
      commitShortcut(`Double ${modName}`);
      modifierTapAt = 0;
      modifierTapKey = "";
      return true;
    }
    modifierTapKey = event.key;
    modifierTapAt = now;
    return true;
  }
  modifierTapAt = 0;
  modifierTapKey = "";
  const key = event.code === "Space" ? "Space" : event.key.length === 1 ? event.key.toUpperCase() : event.key;
  const parts = [
    event.ctrlKey ? "Ctrl" : "",
    event.altKey ? "Alt" : "",
    event.shiftKey ? "Shift" : "",
    event.metaKey ? "Win" : "",
    key,
  ].filter(Boolean);
  commitShortcut(parts.join("+"));
  return true;
}
function commitShortcut(value: string) {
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
    ["preview", shortcuts.value.preview],
  ] as const;
  const existing = bindings
    .filter(([action]) => action !== shortcutRecording.value)
    .map(([, binding]) => binding);
  if (existing.includes(value)) {
    toast(t.value.toast_shortcut_taken);
    if (desktop) void invoke("set_shortcut_recording", { recording: false });
    shortcutRecording.value = null;
    return;
  }
  if (typeof shortcutRecording.value === "number") {
    const next = [...shortcuts.value.sources];
    next[shortcutRecording.value] = value;
    shortcuts.value = { ...shortcuts.value, sources: next };
  } else if (shortcutRecording.value !== null) {
    shortcuts.value = { ...shortcuts.value, [shortcutRecording.value]: value };
  }
  shortcutRecording.value = null;
  void persistShortcuts();
  if (desktop) void invoke("set_shortcut_recording", { recording: false });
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
function togglePreviewCloseOnBlur() {
  previewCloseOnBlur.value = !previewCloseOnBlur.value;
  void api.settingsSet("preview_close_on_blur", String(previewCloseOnBlur.value));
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
  if (isDialogPanelWindow && e.key === "Escape") {
    e.preventDefault();
    void closeDialogPanelWindow();
    return;
  }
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
    canUseMainSearchShortcut() &&
    (e.key === "Control" || e.key === "Meta") &&
    !e.repeat
  ) {
    const active = document.activeElement as HTMLElement | null;
    const typingElsewhere =
      active &&
      active.id !== "main-search-input" &&
      (active.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(active.tagName));
    if (!typingElsewhere) {
      mainSearchModHeld = true;
      pressMainSearchCap("mod");
      mainSearchKeyAsk.value = true;
    }
  }
  if (
    canUseMainSearchShortcut() &&
    (e.ctrlKey || e.metaKey) &&
    (e.key === "k" || e.key === "K") &&
    !e.altKey &&
    !e.shiftKey
  ) {
    e.preventDefault();
    if (!e.repeat) focusMainSearchWithChord(true);
    return;
  }
  if (
    canUseMainSearchShortcut() &&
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
      focusMainSearchWithChord(true);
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
  languagePref.value =
    conf.ui_language && isUiLanguage(conf.ui_language) ? conf.ui_language : "system";
  setUiLanguage(currentLang.value);
  initialTheme.value = (conf.theme as UiTheme) || "system";
  skin.value = conf.skin || "极光蓝";
  layout.value = (conf.layout as "grid" | "list" | "cover") || "grid";
  unifiedLayout = layout.value;
  sidebarSwitchMode.value =
    conf.sidebar_switch_mode === "hover" ? "hover" : "click";
  openMode.value = conf.open_mode === "click" ? "click" : "dblclick";
  closeQuickOnBlur.value = conf.close_quick_on_blur === "true";
  previewCloseOnBlur.value = conf.preview_close_on_blur !== "false";
  startHidden.value = conf.start_hidden === "true";
  autoCheckUpdates.value = conf.auto_check_updates !== "false";
  updateSource.value =
    conf.update_source === "gitee" || conf.update_source === "github"
      ? conf.update_source
      : "auto";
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
      dialogJump: saved?.dialogJump || defaultShortcuts.dialogJump,
      dialogPanel: saved?.dialogPanel || defaultShortcuts.dialogPanel,
      preview: saved?.preview || defaultShortcuts.preview,
    };
  } catch {
    shortcuts.value = { ...defaultShortcuts };
  }
  try {
    const savedDj = JSON.parse(conf.dialog_jump || "null") as Partial<DialogJumpSettings> | null;
    if (savedDj) {
      dialogJumpSettings.value = {
        ...defaultDialogJumpSettings,
        ...savedDj,
        dialogTypes: { ...defaultDialogJumpSettings.dialogTypes, ...(savedDj.dialogTypes || {}) },
      };
    }
    const favs = JSON.parse(conf.dialog_favorites || "null") as string[] | null;
    if (Array.isArray(favs)) dialogFavorites.value = favs.filter((x) => typeof x === "string" && x);
    // `dialog_recent` is either a plain array of paths (written by older
    // builds) or an array of `{ path, at }` pairs. Both are accepted, and the
    // result is sorted newest-first so the panel reads top-down by recency.
    const recentRaw = JSON.parse(conf.dialog_recent || "null") as unknown;
    if (Array.isArray(recentRaw)) {
      const now = Date.now();
      const entries = recentRaw
        .map((item) => {
          if (typeof item === "string") {
            return { path: item, at: now };
          }
          const record = item as { path?: unknown; at?: unknown } | null;
          const path = typeof record?.path === "string" ? record.path : "";
          const at = typeof record?.at === "number" ? record.at : now;
          return { path, at };
        })
        .filter((entry) => entry.path.trim())
        .sort((a, b) => b.at - a.at);
      const seen = new Set<string>();
      const paths: string[] = [];
      const stamps = new Map<string, number>();
      for (const entry of entries) {
        const normalized = entry.path.trim().replace(/[\\/]+$/, "");
        if (!normalized) continue;
        const key = normalized.toLowerCase();
        if (seen.has(key)) continue;
        seen.add(key);
        paths.push(normalized);
        stamps.set(key, entry.at);
      }
      dialogRecent.value = paths;
      dialogRecentAt.value = stamps;
    }
    newRecentCount.value = String(dialogJumpSettings.value.recentFolders);
    newPanelRows.value = String(dialogJumpSettings.value.panelRows);
    newDefaultDir.value = dialogJumpSettings.value.defaultDir;
  } catch {
    dialogJumpSettings.value = { ...defaultDialogJumpSettings };
  }
  const cr = Number(conf.corner);
  if (Number.isFinite(cr) && cr >= 0 && cr <= 100) corner.value = cr;
  const op = Number(conf.opacity);
  if (Number.isFinite(op) && op >= 35 && op <= 100) windowOpacity.value = op;
  frostedGlass.value = conf.frost === "true";
  // Prefer the new single key; fall back to the two legacy booleans so an
  // existing install keeps whatever it had before the setting was merged.
  tileHoverEffect.value =
    conf.tile_hover_effect === "none" ||
    conf.tile_hover_effect === "spotlight" ||
    conf.tile_hover_effect === "edge-slide" ||
    conf.tile_hover_effect === "spin-border"
      ? conf.tile_hover_effect
      : conf.card_edge_slide === "true"
        ? "edge-slide"
        : conf.cursor_spotlight === "false"
          ? "none"
          : "spotlight";
  mainAutoHideOnBlur.value = conf.main_auto_hide_on_blur === "true";
  const iconSz = Number(conf.grid_icon_size);
  if (Number.isFinite(iconSz) && iconSz >= 28 && iconSz <= 76) {
    gridIconSize.value = iconSz;
  }
  unifiedIconSize = gridIconSize.value;
  perCategoryLayout.value = conf.per_category_layout === "true";
  coverFallbackStyle.value =
    conf.cover_fallback_style === "classic" ? "classic" : "liquid";
  coverClassicColor.value = conf.cover_classic_color || "#4365ed";
  const savedTransition = conf.category_transition as CategoryTransition | undefined;
  categoryTransition.value = [
    "none",
    "ink",
    "blinds",
    "fold",
    "iris",
    "dissolve",
    "stroke",
  ].includes(savedTransition ?? "")
    ? (savedTransition as CategoryTransition)
    : "ink";
  appBackgroundImage.value = conf.app_background || null;
  quickSearchBackgroundImage.value = conf.quick_background || null;
  try {
    const savedPrefs = JSON.parse(
      conf.category_prefs || "null",
    ) as Record<string, CategoryPrefs> | null;
    if (savedPrefs && typeof savedPrefs === "object") {
      categoryPrefs.value = savedPrefs;
    }
  } catch {
    categoryPrefs.value = {};
  }
  // Migrate the earlier per-category keys into the unified prefs map.
  if (Object.keys(categoryPrefs.value).length === 0) {
    const migrated: Record<string, CategoryPrefs> = {};
    try {
      const oldLayouts = JSON.parse(
        conf.category_layouts || "null",
      ) as Record<string, "grid" | "list" | "cover"> | null;
      const oldSizes = JSON.parse(
        conf.category_icon_sizes || "null",
      ) as Record<string, number> | null;
      const oldLiquid = JSON.parse(
        conf.category_cover_liquid || "null",
      ) as Record<string, boolean> | null;
      for (const [name, value] of Object.entries(oldLayouts ?? {})) {
        migrated[name] = { ...migrated[name], layout: value };
      }
      for (const [name, value] of Object.entries(oldSizes ?? {})) {
        migrated[name] = { ...migrated[name], iconSize: value };
      }
      for (const [name, value] of Object.entries(oldLiquid ?? {})) {
        migrated[name] = {
          ...migrated[name],
          coverFallback: value ? "liquid" : "classic",
        };
      }
    } catch {
      // Ignore malformed legacy values and keep the empty prefs map.
    }
    if (Object.keys(migrated).length > 0) {
      categoryPrefs.value = migrated;
      void api.settingsSet("category_prefs", JSON.stringify(migrated));
    }
  }
  applyCategoryLayoutPreference();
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
async function setupDialogPanelListeners() {
  await listen<{ jumpMode: boolean; autoShown?: boolean; info: DialogInfo }>(
    "dialog-panel-open",
    ({ payload }) => {
      applyDialogPanelPayload(payload);
      void syncSettings();
      void refreshDialogQuickFolders();
    },
  );
  await listen("dialog-panel-dismiss", () => {
    dialogPanelOpen.value = false;
    dialogPanelMessage.value = "";
  });
  await listen("dialog-panel-settings-updated", () => {
    void syncSettings();
    void refreshDialogQuickFolders();
  });
  await listen("dialog-jump-status", (event) => {
    dialogPanelMessage.value = String(event.payload);
  });
  await refreshDialogQuickFolders();
  void refreshDialogPanelInfo();
}

function applyDialogPanelPayload(payload: {
  jumpMode: boolean;
  autoShown?: boolean;
  info: DialogInfo;
}) {
  dialogPanelJumpMode.value = payload.jumpMode;
  dialogPanelInfo.value = payload.info;
  dialogPanelPath.value = "";
  dialogPanelMessage.value = payload.info?.found
    ? ""
    : formatMessage(t.value.dp_no_dialog, { key: shortcutLabel(shortcuts.value.dialogPanel) });
  dialogPanelSelectedIndex.value = 0;
  dialogPanelOpen.value = true;
  if (!payload.autoShown) {
    setTimeout(() => document.getElementById("dialog-panel-input")?.focus(), 60);
  }
}

watch(
  [sortedItems, layout, gridIconSize, collapsed, screen, search, sort],
  () => {
    if (screen.value === "home") {
      syncItemGridTileOffsets();
    }
  },
  { flush: "post" },
);

let unlistenPocket: (() => void) | null = null;
onMounted(async () => {
  if (desktop) {
    listen<string>("pocket-open", ({ payload }) => {
      const id = Number(payload.replace("pocket://", ""));
      const x = items.value.find((i) => i.target === `pocket://${id}`);
      if (x) {
        screen.value = "home";
        void openPocket(x);
      }
    })
      .then((un) => (unlistenPocket = un))
      .catch(() => {});
    void refreshInstalled();
    // Warm the store catalog in the background so the first visit to the
    // store does not have to wait, and so a stale cache is refreshed by the
    // TTL without the user asking for it.
    void api.storeFetchCatalog(false).catch(() => {});
  }
  if (isDialogPanelWindow) {
    try {
      await syncSettings();
    } catch {
      // Settings are optional for the panel; keep going.
    }
    // The panel window is a dedicated surface: it returns before the shared
    // `appReady = true` below, so mark it ready here once the theme has been
    // applied. Otherwise the root `v-if="appReady"` never renders and the
    // docked panel stays blank.
    appReady.value = true;
    await setupDialogPanelListeners();
    return;
  }
  await reload();
  await syncSettings();
  updateSidebarPill(false);
  syncItemGridTileOffsets();
  // Honour "start in tray" now that the theme and items are loaded, so the
  // window is never hidden before it is ready to be shown.
  if (desktop && !isQuickWindow && !isDialogPanelWindow && startHidden.value) {
    await invoke("hide_main_window");
  }
  appReady.value = true;
  // The main window is created hidden (tauri.conf.json "visible": false) so
  // the OS never shows a blank, not-yet-painted window while the WebView is
  // still initialising — that is what Windows reports as "not responding"
  // right after launch. Reveal it only now that the first paint is ready;
  // when "start in tray" is on, it stays hidden until the user summons it.
  if (desktop && !isQuickWindow && !isDialogPanelWindow && !startHidden.value) {
    await nextTick();
    void invoke("reveal_main_window").catch(() => {
      void currentWindow.show().catch(() => {});
    });
  }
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
    if (!isQuickWindow && !isDialogPanelWindow) {
      void listen<number>("open-settings-tab", ({ payload }) => {
        quickVisible.value = false;
        floatingSearch.value = false;
        settingsTab.value = typeof payload === "number" ? payload : 11;
        screen.value = "settings";
      });
    }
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
          // `.skpack` files dropped anywhere are tool packages → install via the store.
          const packs = (event.payload.paths as string[]).filter((p) => p.toLowerCase().endsWith(".skpack"));
          const others = (event.payload.paths as string[]).filter((p) => !p.toLowerCase().endsWith(".skpack"));
          for (const pack of packs) void installSkpackFromPath(pack);
          if (others.length) void handleDroppedPaths(others, targetIndex);
        }
      });
    }
    if (isDialogPanelWindow) {
      await setupDialogPanelListeners();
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
  window.addEventListener("keyup", onMainSearchKeyUp);
  window.addEventListener("blur", resetMainSearchKeys);
  window.addEventListener("resize", syncItemGridTileOffsets);
});
onUnmounted(() => {
  window.removeEventListener("keydown", keydown);
  window.removeEventListener("keyup", onMainSearchKeyUp);
  window.removeEventListener("blur", resetMainSearchKeys);
  window.removeEventListener("resize", syncItemGridTileOffsets);
  if (spotlightRaf) cancelAnimationFrame(spotlightRaf);
  window.clearTimeout(inkTimer);
  for (const id of mainSearchTimers) window.clearTimeout(id);
  mainSearchTimers.clear();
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
    v-if="appReady"
    class="shell"
    :class="{
      'top-layout': false,
      'quick-shell': isQuickWindow,
    }"
  >
    <svg class="ink-filter-defs" aria-hidden="true" width="0" height="0" focusable="false">
      <defs>
        <filter id="shineky-ink-spread" x="-18%" y="-18%" width="136%" height="136%">
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.022"
            numOctaves="3"
            seed="7"
            result="inkNoise"
          />
          <feDisplacementMap
            in="SourceGraphic"
            in2="inkNoise"
            scale="20"
            xChannelSelector="R"
            yChannelSelector="G"
          />
        </filter>
        <filter
          id="shineky-cover-refraction"
          x="-14%"
          y="-14%"
          width="128%"
          height="128%"
        >
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.012 0.02"
            numOctaves="2"
            seed="11"
            result="coverNoise"
          />
          <feDisplacementMap
            in="SourceGraphic"
            in2="coverNoise"
            scale="12"
            xChannelSelector="R"
            yChannelSelector="G"
          />
        </filter>
        <filter id="shineky-tr-dissolve" x="-10%" y="-10%" width="120%" height="120%">
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.75"
            numOctaves="3"
            seed="23"
            result="dissolveNoise"
          />
          <feDisplacementMap
            in="SourceGraphic"
            in2="dissolveNoise"
            scale="46"
            xChannelSelector="R"
            yChannelSelector="G"
          />
        </filter>
      </defs>
    </svg>
    <div
      v-if="!isQuickWindow && !isDialogPanelWindow && screen === 'home'"
      class="window"
      :class="['layout-' + layout, { collapsed, 'drag-over': dragOverActive }]"
    >
      <div
        v-if="activeBackgroundImage"
        class="app-background-layer"
        aria-hidden="true"
      >
        <img :src="activeBackgroundImage" alt="" draggable="false" />
      </div>
      <div
        v-if="moreMenuOpen && moreMenuAnchor"
        class="titlebar-more-menu is-floating"
        :style="{
          top: moreMenuAnchor.top + 'px',
          right: moreMenuAnchor.right + 'px',
        }"
      >
        <button
          v-if="!showSettingsInTitlebar"
          @click="openSettingsFromTitlebar"
        >
          <Settings />{{ t.menu_settings }}
        </button>
        <button
          v-if="!showShortcutsInTitlebar"
          @click="openShortcutsHelp"
        >
          <Keyboard />{{ t.menu_shortcuts }}
        </button>
        <button v-if="!showAboutInTitlebar" @click="openAboutDialog">
          <Info />{{ t.menu_about }}
        </button>
      </div>
      <header class="titlebar" @pointerdown="moveWindow">
        <img :src="logo" alt="ShineKy" /><strong>ShineKy</strong
        ><small>{{ t.app_name }}</small>
        <div
          ref="mainSearchBarRef"
          class="window-search u471-b"
          :class="{
            'is-down': mainSearchDown,
            'is-hit': mainSearchHit,
            'is-pop': mainSearchPop,
          }"
          aria-keyshortcuts="Control+K Tab"
          @pointerdown.stop="onMainSearchPointerDown"
          @pointerup="onMainSearchPointerRelease"
          @pointerleave="onMainSearchPointerRelease"
          @pointercancel="onMainSearchPointerRelease"
          @click="onMainSearchClick"
        >
          <span
            v-for="rp in mainSearchRipples"
            :key="rp.id"
            class="u471-rp"
            :style="{ left: rp.x + 'px', top: rp.y + 'px' }"
            aria-hidden="true"
          />
          <Search class="u471-ic" aria-hidden="true" /><input
            id="main-search-input"
            v-model="search"
            class="u471-l"
            :placeholder="t.search_placeholder"
            @keydown.esc.stop="
              search = '';
              ($event.target as HTMLInputElement)?.blur();
            "
            @keydown.stop="
              if (($event.ctrlKey || $event.metaKey) && ($event.key === 'k' || $event.key === 'K')) {
                $event.preventDefault();
                focusMainSearchWithChord(true);
              }
            "
          /><button
            v-if="search"
            type="button"
            class="u471-clr"
            :title="t.clear"
            @pointerdown.stop
            @click.stop="clearMainSearch"
          >
            <X /></button
          ><span ref="mainSearchKeysRef" class="u471-ks" aria-hidden="true"
            ><kbd class="u471-k is-wide" :class="{ 'is-down': mainSearchModDown }"
              ><span class="u471-t">Ctrl</span></kbd
            ><kbd
              class="u471-k"
              :class="{ 'is-down': mainSearchKeyDown, 'is-ask': mainSearchKeyAsk }"
              ><span class="u471-t">K</span></kbd
            ></span
          >
        </div>
        <button
          class="icon-button"
          :class="{ active: pinned }"
           :title="t.title_pin"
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
           :title="t.title_minimize"
          @pointerdown.stop
          @click="desktop && getCurrentWindow().minimize()"
        >
          <Minimize2 /></button
        ><button
          v-if="showSettingsInTitlebar"
          class="icon-button"
          :title="t.title_settings"
          @pointerdown.stop
          @click="openSettingsFromTitlebar"
        >
          <Settings /></button
        ><button
          v-if="showShortcutsInTitlebar"
          class="icon-button"
          :title="t.title_shortcuts"
          @pointerdown.stop
          @click="openShortcutsHelp"
        >
          <Keyboard /></button
        ><button
          v-if="showAboutInTitlebar"
          class="icon-button"
          :title="t.title_about"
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
            :title="t.title_more"
            @click="toggleMoreMenu"
          >
            <MoreHorizontal />
          </button>
        </div
        ><button
          class="icon-button close-button"
          :title="t.title_close"
          @pointerdown.stop
          @click="hideMainWindowFromTitlebar"
        >
          <X />
        </button>
      </header>
      <div class="main-body">
        <div
          v-if="catsVisible"
          class="sidebar-shell u417"
          :class="{ 'is-rail': collapsed }"
        >
          <aside
            id="shineky-sidebar"
            class="sidebar u417-sb"
            :class="{ compact: collapsed }"
            :aria-label="t.my_categories"
          >
            <div class="sidebar-heading u417-hd">
              <span class="u417-lb">{{ t.my_categories }}</span
              ><button
                class="side-add"
                :title="t.new_category"
                @click="
                  screen = 'settings';
                  settingsTab = 2;
                "
              >
                <Plus />
              </button>
            </div>
            <div ref="sidebarNavRef" class="u417-nav">
              <div
                class="u417-pl"
                :class="{ ready: sidebarPillReady }"
                :style="{
                  '--py': sidebarPillY + 'px',
                  '--ph': sidebarPillH + 'px',
                }"
                aria-hidden="true"
              />
              <button
                v-for="(name, i) in categories"
                :key="name"
                class="category u417-it"
                :data-nav-index="i"
                :data-category-index="i < userCategories.length ? i : undefined"
                :aria-current="selected === i ? 'page' : undefined"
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
                      ? formatMessage(t.category_drag_with_name, { name: translateCategory(name) })
                      : t.category_drag_hint
                    : collapsed
                      ? translateCategory(name)
                      : ''
                "
                @pointerdown="onSidebarCategoryPointerDown(i, $event)"
                @click="
                  selectCategory(i, {
                    x: $event.clientX,
                    y: $event.clientY,
                  })
                "
                @keydown="onSidebarCategoryKeydown(i, $event)"
                @pointerenter="onCategoryHover(i)"
                @pointerleave="cancelCategoryHover"
              >
                <component :is="iconForCategory(name)" /><span class="u417-lb">{{
                  translateCategory(name)
                }}</span>
              </button>
            </div>
          </aside>
          <button
            class="u417-tg"
            type="button"
            aria-controls="shineky-sidebar"
            :aria-expanded="!collapsed"
            :aria-label="collapsed ? t.sidebar_expand : t.sidebar_collapse_label"
            :title="collapsed ? t.sidebar_expand : t.sidebar_collapse"
            @click="collapsed = !collapsed"
          >
            <ChevronLeft aria-hidden="true" />
          </button>
        </div>
        <div ref="contentStageRef" class="content-stage">
          <div
            v-if="inkTransition"
            :key="inkTransition.id"
            class="category-transition-layer"
            :class="'tr-' + inkTransition.mode"
            :style="{
              '--ink-y': inkTransition.y + 'px',
              '--ink-r': inkTransition.radius + 'px',
              '--tr-x': inkTransition.originX + 'px',
              '--tr-y': inkTransition.originY + 'px',
            }"
            aria-hidden="true"
          >
            <template v-if="inkTransition.mode === 'ink'">
              <span class="ink-spread-blob" />
            </template>
            <template v-else-if="inkTransition.mode === 'blinds'">
              <span
                v-for="i in 9"
                :key="i"
                class="tr-blind"
                :style="{ '--blind-i': i }"
              />
            </template>
            <template v-else-if="inkTransition.mode === 'fold'">
              <span class="tr-fold-pane tr-fold-a" />
              <span class="tr-fold-pane tr-fold-b" />
            </template>
            <template v-else-if="inkTransition.mode === 'iris'">
              <span class="tr-iris-ring" />
            </template>
            <template v-else-if="inkTransition.mode === 'dissolve'">
              <span class="tr-dissolve-noise" />
            </template>
            <template v-else-if="inkTransition.mode === 'stroke'">
              <svg
                class="tr-stroke-svg"
                viewBox="0 0 100 100"
                preserveAspectRatio="none"
              >
                <path
                  class="tr-stroke-path"
                  d="M -8 18 C 22 4, 38 34, 62 20 S 96 10, 108 26"
                  pathLength="100"
                />
              </svg>
              <span class="tr-stroke-fill" />
            </template>
          </div>
          <section
            class="content"
            :class="[
              inkTransition ? 'is-transitioning' : '',
              inkTransition ? 'tr-c-' + inkTransition.mode : '',
            ]"
            :style="
              inkTransition
                ? {
                    '--ink-y': inkTransition.y + 'px',
                    '--ink-r': inkTransition.radius + 'px',
                    '--tr-x': inkTransition.originX + 'px',
                    '--tr-y': inkTransition.originY + 'px',
                  }
                : undefined
            "
            @wheel="onGridWheel"
            @pointermove="onContentPointerMove"
            @pointerleave="onContentPointerLeave"
            @scroll="onContentScroll"
          >
          <div v-if="dragOverActive" class="drop-overlay" aria-live="polite">
            <div class="drop-overlay-card">
              <Plus />
              <strong>{{ formatMessage(t.drop_release, { name: translateCategory(dropTargetCategoryName) }) }}</strong>
              <span>{{ t.drop_supported }}</span>
            </div>
          </div>
          <div class="content-heading">
            <h1>{{ translateCategory(categories[selected]) }}</h1>
            <div class="view-tools">
              <button
                :class="{ active: layout === 'grid' }"
                :title="t.layout_grid"
                @click="setLayout('grid')"
              >
                <LayoutGrid /></button
              ><button
                :class="{ active: layout === 'list' }"
                :title="t.layout_list"
                @click="setLayout('list')"
              >
                <List /></button
              ><button
                :class="{ active: layout === 'cover' }"
                :title="t.layout_cover"
                @click="setLayout('cover')"
              >
                <PanelsTopLeft /></button
              ><button
                :title="t.item_settings"
                @click="openCategoryConfig(categories[selected])"
              >
                <Settings /></button
              ><button
                :title="t.pocket_new"
                @click="openPocketDialog"
              >
                <FolderArchive /></button
              ><button
                class="primary-button liquid-glass-btn"
                @pointermove="onLiquidGlassMove"
                @pointerleave="onLiquidGlassLeave"
                @click="add"
              >
                <Plus />{{ t.add_item }}
              </button>
            </div>
          </div>
          <div v-if="items.length === 0" class="empty">
            <div class="empty-icon"><Plus /></div>
            <strong>{{ t.empty_title }}</strong
            ><span
              >{{ t.empty_body }}</span
            ><button
              class="primary-button liquid-glass-btn"
              @pointermove="onLiquidGlassMove"
              @pointerleave="onLiquidGlassLeave"
              @click="add"
            >
              <Plus />{{ t.add_item }}</button
            ><button v-if="!desktop" class="ghost-button" @click="seedDemo">
              {{ t.add_demo }}
            </button>
          </div>
          <template v-else-if="activeItem.length"
            ><div class="group-heading">
              <span v-if="currentPrefs.showCount">{{
                formatMessage(t.category_count, {
                  category: translateCategory(categories[selected]),
                  count: activeItem.length,
                })
              }}</span>
              <span v-else>{{
                translateCategory(categories[selected])
              }}</span>
              <div class="sort-tools">
                <button
                  :class="{ active: sort === 'manual' }"
                  @click="sort = 'manual'"
                >
                  {{ t.custom_order }}</button
                ><button
                  :class="{ active: sort === 'name' }"
                  @click="sort = 'name'"
                >
                  {{ t.sort_name }}
                </button>
              </div>
              <button
                class="icon-button"
                :title="t.list_hint"
                @click="toast(t.list_hint)"
              >
                <MoreHorizontal />
              </button>
            </div>
            <div
              ref="itemGridRef"
              class="item-grid"
              :class="{ list: layout === 'list', cover: layout === 'cover' }"
            >
              <div
                v-if="dragDropIndex !== null"
                class="drag-placeholder"
                :style="dragPlaceholderStyle"
                aria-hidden="true"
              />
              <button
                v-for="(x, itemIdx) in sortedItems"
                :key="x.id"
                class="item-tile u420-t"
                :data-item-id="x.id"
                :data-pocket-id="isPocket(x) ? x.target.replace('pocket://', '') : undefined"
                :data-kind="makeIcon(x)"
                :data-display-index="dragDisplayIndex.get(x.id) ?? itemIdx"
                :data-cover="
                  x.cover_image
                    ? 'custom'
 : currentCategoryUsesLiquidCover
                      ? 'liquid'
                      : 'classic'
                "
                :style="
                  {
                    ...(layout === 'cover'
                      ? {
                        '--cover-h': String(coverHue(x.id)),
                        '--cover-h2': String((coverHue(x.id) + 42) % 360),
                        '--cover-h3': String((coverHue(x.id) + 180) % 360),
                        '--cover-classic': currentPrefs.coverClassicColor,
                        '--cover-classic-light':
                          coverClassicStopsForCurrent.light,
                        '--cover-classic-dark':
                          coverClassicStopsForCurrent.dark,
                      }
                      : {}),
                    ...tileShiftStyle(x, itemIdx),
                  }
                "
                :class="{
                  'is-pocket': isPocket(x),
                  // An existing folder lights up when the dragged icon is over
                  // it, so it is clear the drop will go inside.
                  'is-pocket-receiving':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    dragOverCollectId === x.id &&
                    isPocket(x),
                  // Dragging an icon onto a plain tile turns that tile into a
                  // folder preview once the dwell confirms, so the user can see
                  // where the drop lands without every passed tile flashing.
                  'is-pocket-preview':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    dragOverCollectId === x.id &&
                    !isPocket(x),
                  'is-tool': isTool(x),
                  selected: selectedItemId === x.id,
                  launching: launchingItemId === x.id,
                  'dragging-source': draggingItem?.id === x.id,
                  'drag-armed':
                    dragPhase === 'armed' && dragCandidate?.item.id === x.id,
                  'item-reorder-before':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    draggingItemOverId === x.id &&
                    !isPocket(x) &&
                    draggingItemSourceIndex > itemIdx,
                  'item-reorder-after':
                    Boolean(draggingItem) &&
                    draggingItem?.id !== x.id &&
                    draggingItemOverId === x.id &&
                    !isPocket(x) &&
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
                  v-if="layout === 'cover' && x.cover_image"
                  class="cover-custom-image"
                  aria-hidden="true"
                  ><img :src="x.cover_image" :alt="''" draggable="false"
                /></span>
                <span
                  v-if="
                    layout === 'cover' &&
                    !x.cover_image &&
                    currentCategoryUsesLiquidCover
                  "
                  class="cover-liquid-glass"
                  aria-hidden="true"
                >
                  <span class="cover-liquid-blob cover-liquid-blob-a" />
                  <span class="cover-liquid-blob cover-liquid-blob-b" />
                  <span class="cover-liquid-blob cover-liquid-blob-c" />
                  <span class="cover-liquid-refraction"
                    ><span class="cover-liquid-refraction-field"
                  /></span>
                  <span class="cover-liquid-grain" />
                </span>
                <span
                  v-if="
                    layout === 'cover' &&
                    !x.cover_image &&
                    !currentCategoryUsesLiquidCover
                  "
                  class="cover-classic-gradient"
                  aria-hidden="true"
                />
                <span
                  class="app-icon"
                  :class="{ 'has-native-icon': Boolean(tileIcon(x)) }"
                  ><span
                    v-if="isPocketPreviewTarget(x)"
                    class="pocket-thumb is-preview"
                    ><i v-for="p in pocketPreviewEntries(x)" :key="p.id"
                      ><ItemIcon v-if="tileIcon(p)" :icon="tileIcon(p)" /><b v-else>{{ p.name.charAt(0) }}</b></i
                    ></span
                  ><ItemIcon
                    v-else-if="tileIcon(x)"
                    :icon="tileIcon(x)"
                    :alt="x.name"
                  /><span v-else-if="isPocket(x)" class="pocket-thumb"
                    ><i
                      v-for="(p, slot) in pocketPreviewSlots(x)"
                      :key="p?.id ?? `empty-${slot}`"
                      :data-preview-id="p?.id"
                      :class="{ 'is-empty': !p }"
                      ><template v-if="p"
                        ><ItemIcon v-if="pocketPreviewIcon(p)" :icon="pocketPreviewIcon(p)" /><Package v-else-if="isTool(p)" /><Globe v-else-if="makeIcon(p) === '网址'" /><Folder v-else-if="makeIcon(p) === '文件夹'" /><AppWindow v-else-if="makeIcon(p) === '应用'" /><NotebookPen v-else-if="makeIcon(p) === '图片'" /><Files v-else /></template
                      ></i
                    ></span
                  ><Package v-else-if="isTool(x)" class="tool-glyph" /><Globe v-else-if="makeIcon(x) === '网址'" /><Folder
                    v-else-if="makeIcon(x) === '文件夹'" /><AppWindow
                    v-else-if="makeIcon(x) === '应用'" /><NotebookPen
                    v-else-if="makeIcon(x) === '图片'" /><Files
                    v-else /><ArrowUpRight
                    v-if="makeIcon(x) === '网址' && !tileIcon(x)"
                    class="external" /></span
                ><strong>{{ x.name }}</strong
                ><span v-if="layout !== 'grid'" class="item-path">{{
                  x.target
                }}</span>
              </button>
            </div>
          </template
          >
          <div v-else class="empty-wrap">
            <div v-if="currentPrefs.emptyHint" class="empty">
              {{ t.no_match }}
              <p>{{ t.no_match_body }}</p>
              <button
                class="primary-button liquid-glass-btn"
                @pointermove="onLiquidGlassMove"
                @pointerleave="onLiquidGlassLeave"
                @click="add"
              >
                <Plus />{{ t.add_item }}
              </button>
            </div>
          </div>
          </section>
        </div>
      </div>
      <footer>
        <button
          class="footer-toggle footer-store"
          :class="{ active: isScreen('store') }"
          :title="t.store_title"
          @click="openStore"
        >
          <ShoppingBag />{{ t.store_title }}</button
        ><button class="footer-search" @click="showQuick">
          <Search />{{ t.quick_search }}<kbd>{{
            shortcutLabel(shortcuts.quickSearch)
          }}</kbd></button
        ><span class="push" /><span class="theme-label"
          >{{ skinLabel(skin) }} ·
          {{
            initialTheme === "system"
              ? t.theme_system
              : initialTheme === "dark"
                ? t.theme_dark
                : t.theme_light
          }}</span
        ><button
          class="icon-button"
          :title="t.appearance_settings"
          @click="
            screen = 'settings';
            settingsTab = 1;
          "
        >
          <Settings /></button
        ><span class="version">{{ formatMessage(t.version_local, { version: APP_VERSION }) }}</span>
        <button
          v-if="updateInfo?.has_update"
          type="button"
          class="update-pill-badge"
          @click="openUpdateDialog"
        >
          {{ formatMessage(t.update_found_badge, { version: updateInfo.latest_version }) }}
        </button>
      </footer>
    </div>
    <template v-if="!isQuickWindow && !isDialogPanelWindow && screen === 'home'">
    <PocketFolder
      ref="pocketDrawerRef"
      :pocket="drawerPocket"
      :categories="userCategories"
      @close="closePocketDrawer"
      @launch="onPocketLaunch"
      @add="onPocketAddFromDialog"
      @changed="onPocketChanged"
      @dissolve="onPocketDissolve"
      @remove="(pid, iid) => api.pocketRemove(pid, iid).then(reload)"
      @move-out="(pid, iid, cat) => api.pocketMoveOut(pid, iid, cat).then(reload)"
    />
    </template>
    <div v-if="!isQuickWindow && !isDialogPanelWindow && screen === 'store'" class="window store-window">
      <StoreView
        :installed="installedPackages"
        :categories="userCategories"
        :pending-trust-path="pendingTrustPath"
        :pending-trust-fp="pendingTrustFp"
        @back="screen = 'home'"
        @changed="reload().then(refreshInstalled)"
        @launch-tool="launchTool"
      />
    </div>
    <div v-else-if="!isQuickWindow && !isDialogPanelWindow && screen === 'settings'" class="window settings-window">
      <header class="settings-header">
        <img :src="logo" /><strong>{{ t.settings_title }}</strong>
        <div class="push" />
        <button class="icon-button" :title="t.back" @click="screen = 'home'">
          <X />
        </button>
      </header>
      <div class="settings-body">
        <aside class="settings-nav">
          <button
            v-for="(n, i) in settingsPages"
            :key="n"
            :class="{ active: settingsActiveSection === i }"
            @click="scrollToSettingsSection(i)"
          >
            <component :is="settingIcons[i]" />{{ n }}
          </button>
        </aside>
        <section ref="settingsScrollRef" class="settings-content" @scroll="onSettingsScroll">
          <section
            v-for="(n, i) in settingsPages"
            :key="n"
            :ref="el => setSettingsSectionRef(el, i)"
            class="settings-section"
            :data-section="i"
          >
          <h1>{{ n }}</h1>
          <template v-if="i === 0"
            ><h2>{{ t.sec_language }}</h2>
            <div class="setting-card">
              <div class="setting-row language-row">
                <span>
                  {{ t.ui_language }}
                  <small class="setting-hint">{{ t.ui_language_desc }}</small>
                </span>
                <FancySelect
                  class="language-select"
                  :options="languageOptions"
                  :model-value="languagePref"
                  block
                  @update:model-value="changeLanguage($event as UiLanguage | 'system')"
                />
              </div>
            </div>
            <h2>{{ t.sec_launch_tray }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.autostart }}</span>
                <SpringSwitch
                  :checked="autostart"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.autostart"
                  @toggle="toggleAutostart"
                />
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.start_hidden
                  }}<small>{{ t.start_hidden_hint }}</small></span
                >
                <SpringSwitch
                  :checked="startHidden"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.start_hidden"
                  @toggle="toggleStartHidden"
                />
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.main_auto_hide_on_blur
                  }}<small>{{ t.main_auto_hide_on_blur_desc }}</small></span
                >
                <SpringSwitch
                  :checked="mainAutoHideOnBlur"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.main_auto_hide_on_blur"
                  @toggle="setMainAutoHideOnBlur"
                />
              </div>
            </div>
            <h2>{{ t.sec_update }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.auto_check }}</span>
                <SpringSwitch
                  :checked="autoCheckUpdates"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.auto_check"
                  @toggle="toggleAutoCheckUpdates"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.update_source }}</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: updateSource === 'auto' }"
                    @click="setUpdateSource('auto')"
                  >
                    {{ t.update_auto }}</button
                  ><button
                    :class="{ active: updateSource === 'gitee' }"
                    @click="setUpdateSource('gitee')"
                  >
                    Gitee</button
                  ><button
                    :class="{ active: updateSource === 'github' }"
                    @click="setUpdateSource('github')"
                  >
                    GitHub
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>
                  {{ formatMessage(t.current_version, { version: APP_VERSION }) }}
                  <template v-if="updateInfo?.has_update">
                    · {{ formatMessage(t.update_available, { version: updateInfo.latest_version }) }}
                  </template>
                  <template v-else-if="updateInfo">
                    · {{ t.latest_installed }}
                  </template>
                </span>
                <div class="row-actions">
                  <button
                    type="button"
                    class="text-button"
                    @click="openUpdateDialog"
                  >
                    {{ t.release_notes }}
                  </button>
                  <button
                    type="button"
                    class="shortcut-button"
                    :disabled="updateChecking"
                    @click="checkUpdatesNow({ openDialog: true })"
                  >
                    {{ updateChecking ? t.checking : t.check_update }}
                  </button>
                </div>
              </div>
            </div></template
          >
          <template v-else-if="i === 1"
            ><h2>{{ t.sec_skin }}</h2>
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
                /><span>{{ skinLabel(n) }}</span
                ><Check v-if="skin === n" />
              </button>
            </div>
            <h2>{{ t.sec_color_mode }}</h2>
            <div class="mode-row">
              <button
                :class="{ active: initialTheme === 'light' }"
                @click="setTheme('light')"
              >
                <Sun />{{ t.light }}</button
              ><button
                :class="{ active: initialTheme === 'dark' }"
                @click="setTheme('dark')"
              >
                <Moon />{{ t.dark }}</button
              ><button
                :class="{ active: initialTheme === 'system' }"
                @click="setTheme('system')"
              >
                <Monitor />{{ t.follow_system }}
              </button>
            </div>
            <h2>{{ t.sec_window_look }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.window_corner }}</span>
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
                <span>{{ t.window_opacity }}</span>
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
                <span>{{ t.frosted_glass }}</span>
                <SpringSwitch
                  :checked="frostedGlass"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.frosted_glass"
                  @toggle="toggleFrostedGlass"
                />
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.tile_hover_label
                  }}<small>{{ t.tile_hover_desc }}</small></span
                >
               </div>
               <div class="setting-row">
                 <div class="transition-pick-grid is-full">
                   <button
                     v-for="opt in [
                       { v: 'none', label: t.tile_hover_none, tip: t.tile_hover_none_tip },
                       { v: 'spotlight', label: t.cursor_spotlight, tip: t.cursor_spotlight_desc },
                       { v: 'edge-slide', label: t.card_edge_slide, tip: t.card_edge_slide_desc },
                        { v: 'spin-border', label: t.tile_hover_spin, tip: t.tile_hover_spin_tip },
                     ]"
                     :key="opt.v"
                     type="button"
                     class="transition-pick"
                     :class="{ active: tileHoverEffect === opt.v }"
                     :title="opt.tip"
                     @click="setTileHoverEffect(opt.v as TileHoverEffect)"
                   >
                     {{ opt.label }}
                   </button>
                 </div>
              </div>
              <div class="setting-row">
                <span>{{ t.custom_titlebar }}</span><span>{{ t.custom_titlebar_desc }}</span>
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.cat_transition_label
                  }}<small>{{ t.cat_transition_desc }}</small></span
                >
              </div>
              <div class="setting-row">
                <div class="transition-pick-grid is-full">
                  <button
                    v-for="opt in [
                      { v: 'none', label: t.cat_transition_none, tip: t.cat_transition_none_tip },
                      { v: 'ink', label: t.cat_transition_ink, tip: t.cat_transition_ink_tip },
                      { v: 'blinds', label: t.cat_transition_blinds, tip: t.cat_transition_blinds_tip },
                      { v: 'fold', label: t.cat_transition_fold, tip: t.cat_transition_fold_tip },
                      { v: 'iris', label: t.cat_transition_iris, tip: t.cat_transition_iris_tip },
                      { v: 'dissolve', label: t.cat_transition_dissolve, tip: t.cat_transition_dissolve_tip },
                      { v: 'stroke', label: t.cat_transition_stroke, tip: t.cat_transition_stroke_tip },
                    ]"
                    :key="opt.v"
                    type="button"
                    class="transition-pick"
                    :class="{ active: categoryTransition === opt.v }"
                    :title="opt.tip"
                    @click="setCategoryTransition(opt.v as CategoryTransition)"
                  >
                    {{ opt.label }}
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.app_background
                  }}<small>{{ t.app_background_desc }}</small></span
                >
                <div class="background-picker-actions">
                  <button class="text-button" @click="pickAppBackground">
                    {{ t.background_pick }}
                  </button>
                  <button
                    v-if="appBackgroundImage"
                    class="text-button"
                    @click="clearAppBackground"
                  >
                    {{ t.background_clear }}
                  </button>
                </div>
              </div>
              <div v-if="appBackgroundImage" class="setting-row">
                <span />
                <div class="background-thumb">
                  <img
                    :src="appBackgroundImage"
                    :alt="t.app_background"
                    draggable="false"
                  />
                </div>
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.quick_background
                  }}<small>{{ t.app_background_desc }}</small></span
                >
                <div class="background-picker-actions">
                  <button class="text-button" @click="pickQuickSearchBackground">
                    {{ t.background_pick }}
                  </button>
                  <button
                    v-if="quickSearchBackgroundImage"
                    class="text-button"
                    @click="clearQuickSearchBackground"
                  >
                    {{ t.background_clear }}
                  </button>
                </div>
              </div>
              <div v-if="quickSearchBackgroundImage" class="setting-row">
                <span />
                <div class="background-thumb">
                  <img
                    :src="quickSearchBackgroundImage"
                    :alt="t.quick_background"
                    draggable="false"
                  />
                </div>
              </div>
            </div></template
          >
          <template v-else-if="i === 2"
            ><h2>{{ t.sec_sidebar }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.layout }}</span><span>{{ t.layout_left_a }}</span>
              </div>
              <div class="setting-row">
                <span>{{ t.display_mode }}</span
                ><button
                  class="text-button"
                  @click="
                    collapsed = !collapsed;
                    screen = 'home';
                  "
                >
                  {{ collapsed ? t.icons_only : t.icons_names }} · {{ t.live_preview }}
                </button>
              </div>
              <div class="setting-row">
                <span>{{ t.sidebar_switch }}</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: sidebarSwitchMode === 'click' }"
                    @click="setSidebarSwitchMode('click')"
                  >
                    {{ t.switch_click }}</button
                  ><button
                    :class="{ active: sidebarSwitchMode === 'hover' }"
                    @click="setSidebarSwitchMode('hover')"
                  >
                    {{ t.switch_hover }}
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>{{ t.remember_category }}</span>
                <SpringSwitch
                  :checked="rememberLastCategory"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.remember_category"
                  @toggle="toggleRememberLastCategory"
                />
              </div>
            </div>
            <h2>{{ t.sec_category_manage }}</h2>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newCategoryName"
                  maxlength="40"
                  :placeholder="t.new_category_placeholder"
                  @keydown.enter.prevent="addCategory"
                />
                <button class="primary-button" @click="addCategory">
                  <Plus />{{ t.create_category }}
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
                      {{ t.save }}
                    </button>
                    <button
                      class="text-button muted-btn"
                      @click="renamingCategory = null"
                    >
                      {{ t.cancel }}
                    </button>
                  </div>
                </template>
                <template v-else>
                  <span class="category-manage-label"
                    ><span class="drag-handle" :title="t.drag_reorder">⋮⋮</span
                    >{{ translateCategory(cat) }}</span
                  >
                  <div class="row-actions">
                    <button
                      class="icon-button category-config-btn"
                      :title="t.category_config"
                      :aria-label="t.category_config + ' · ' + translateCategory(cat)"
                      @pointerdown.stop
                      @click.stop="openCategoryConfig(cat)"
                    >
                      <Settings />
                    </button>
                    <button
                      class="text-button"
                      @click="startRenameCategory(cat)"
                    >
                      {{ t.category_rename }}
                    </button>
                    <button
                      v-if="cat !== '常用收藏'"
                      class="text-button danger-btn"
                      @click="deleteCategory(cat)"
                    >
                      {{ t.category_delete }}
                    </button>
                  </div>
                </template>
              </div>
            </div>
            <p class="note">
              {{ t.category_tip }}
            </p></template
          >
          <template v-else-if="i === 3"
            ><h2>{{ t.sec_item_layout }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.per_category_layout
                  }}<small>{{ t.per_category_layout_desc }}</small></span
                >
                <SpringSwitch
                  :checked="perCategoryLayout"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.per_category_layout"
                  @toggle="setPerCategoryLayout"
                />
              </div>
            </div>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.arrangement }}</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: layout === 'grid' }"
                    @click="setLayout('grid')"
                  >
                    <LayoutGrid />{{ t.layout_grid }}</button
                  ><button
                    :class="{ active: layout === 'list' }"
                    @click="setLayout('list')"
                  >
                    <List />{{ t.layout_list }}</button
                  ><button
                    :class="{ active: layout === 'cover' }"
                    @click="setLayout('cover')"
                  >
                    <PanelsTopLeft />{{ t.layout_cover }}
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>{{ t.grid_icon_size }}</span>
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
                <span class="stack-cell"
                  >{{ t.cover_fallback_style
                  }}<small>{{ t.cover_fallback_style_desc }}</small></span
                >
                <div class="mode-row small">
                  <button
                    :class="{ active: coverFallbackStyle === 'classic' }"
                    @click="setCoverFallbackStyle('classic')"
                  >
                    {{ t.cover_style_classic }}</button
                  ><button
                    :class="{ active: coverFallbackStyle === 'liquid' }"
                    @click="setCoverFallbackStyle('liquid')"
                  >
                    {{ t.cover_style_liquid }}</button
                  >
                </div>
              </div>
              <div v-if="coverFallbackStyle === 'classic'" class="setting-row">
                <span>{{ t.cover_classic_color }}</span>
                <div class="range-row">
                  <input
                    v-model="coverClassicColor"
                    type="color"
                    class="cover-color-input"
                    @input="setCoverClassicColor(coverClassicColor)"
                  /><span class="cover-color-hex">{{ coverClassicColor }}</span>
                </div>
              </div>
              <div class="setting-row">
                <span>{{ t.open_with }}</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: openMode === 'dblclick' }"
                    @click="setOpenMode('dblclick')"
                  >
                    {{ t.open_dblclick }}</button
                  ><button
                    :class="{ active: openMode === 'click' }"
                    @click="setOpenMode('click')"
                  >
                    {{ t.open_click }}
                  </button>
                </div>
              </div>
              <div class="setting-row">
                <span>{{ t.hide_after_launch }}</span>
                <SpringSwitch
                  :checked="hideMainOnLaunch"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.hide_after_launch"
                  @toggle="toggleHideMainOnLaunch"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.invalid_check }}</span>
                <button class="shortcut-button" @click="runInvalidItemCheck">
                  {{ t.check_now }}
                </button>
              </div>
            </div>
            <div v-if="invalidItems !== null" class="setting-card sub-card">
              <div v-if="!invalidItems.length" class="setting-row">
                <span>{{ t.check_result }}</span><span>{{ t.all_valid }}</span>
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
            <h2>{{ t.sec_local_icon_dirs }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.icon_dirs_configured }}</span>
                <div class="row-actions">
                  <button
                    v-if="localIconDirs.length"
                    class="text-button"
                    @click="loadLocalIcons({ reset: true, forceRefresh: true })"
                  >
                    {{ t.rescan }}
                  </button>
                  <button class="primary-button" @click="addLocalIconDir">
                    <FolderOpen />{{ t.add_dir }}
                  </button>
                </div>
              </div>
              <div v-if="!localIconDirs.length" class="setting-row">
                <span>{{ t.no_icon_dirs }}</span>
                <span class="muted-text">{{ t.icon_formats }}</span>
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
                    >{{ t.dir_missing }}</span
                  >
                  <button class="text-button" @click="openLocalIconDir(dir)">
                    {{ t.open }}
                  </button>
                  <button
                    class="text-button danger-btn"
                    @click="removeLocalIconDir(dir)"
                  >
                    {{ t.remove }}
                  </button>
                </div>
              </div>
              <div v-if="localIconDirs.length && localIconTotal > 0" class="setting-row">
                <span>{{ t.indexed_icons }}</span>
                <span>{{ formatMessage(t.indexed_total, { count: localIconTotal }) }}</span>
              </div>
            </div>
            <p class="note">
              {{ t.icon_dirs_tip }}
            </p></template
          >
          <template v-else-if="i === 4"
            ><h2>{{ t.sec_quick_search }}</h2>
            <p class="note">{{ t.shortcut_record_hint }}</p>
            <h2>{{ t.sc_group_window }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span class="stack-cell"
                  >{{ t.toggle_main
                  }}<small>{{ t.toggle_main_hint }}</small></span
                >
                <button
                  class="shortcut-button"
                  @click="beginShortcutRecording('mainWindow')"
                  @keydown="recordShortcut"
                >
                  {{
                    shortcutRecording === "mainWindow"
                      ? t.press_key
                      : shortcutLabel(shortcuts.mainWindow)
                  }}
                </button>
              </div>
              <div class="setting-row">
                <span>{{ t.quick_toggle }}</span><button
                  class="shortcut-button"
                  @click="beginShortcutRecording('quickSearch')"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === "quickSearch"
                    ? t.press_key
                    : shortcutLabel(shortcuts.quickSearch)
                }}</button>
              </div>
              <div class="setting-row">
                <span>{{ t.close_on_blur }}</span>
                <SpringSwitch
                  :checked="closeQuickOnBlur"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.close_on_blur"
                  @toggle="toggleCloseQuickOnBlur"
                />
              </div>
            </div>
            <h2>{{ t.sc_group_sources }}</h2>
            <div class="setting-card">
              <div
                v-for="name in ([
                  'sourceNext',
                  'sourcePrevious',
                ] as ShortcutAction[])"
                :key="name"
                class="setting-row"
              >
                <span>{{ shortcutActionLabel(name as ShortcutAction) }}</span><button class="shortcut-button"
                  @click="beginShortcutRecording(name as ShortcutAction)"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === name
                    ? t.press_key
                    : shortcutLabel(shortcuts[name as ShortcutAction])
                }}</button>
              </div>
              <div
                v-for="(name, index) in [t.tab_items, t.tab_web, t.tab_everything, t.tab_terminal]"
                :key="index"
                class="setting-row"
              >
                <span>{{ name }}</span><button
                  class="shortcut-button"
                  @click="beginShortcutRecording(index)"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === index
                    ? t.press_key
                    : shortcutLabel(shortcuts.sources[index])
                }}</button>
              </div>
            </div>
            <h2>{{ t.sc_group_results }}</h2>
            <div class="setting-card">
              <div
                v-for="name in ([
                  'expandResults',
                  'closeQuick',
                  'openSelected',
                  'moveSelectionUp',
                  'moveSelectionDown',
                ] as ShortcutAction[])"
                :key="name"
                class="setting-row"
              >
                <span>{{ shortcutActionLabel(name as ShortcutAction) }}</span><button class="shortcut-button"
                  @click="beginShortcutRecording(name as ShortcutAction)"
                  @keydown="recordShortcut"
                >{{
                  shortcutRecording === name
                    ? t.press_key
                    : shortcutLabel(shortcuts[name as ShortcutAction])
                }}</button>
              </div>
              <div class="setting-row">
                <span>{{ t.everything_filters }}</span
                ><span
                  ><kbd>/all</kbd> {{ t.everything_all }} · <kbd>/f</kbd> {{ t.everything_files }} ·
                  <kbd>/fo</kbd> {{ t.everything_folders }}</span
                >
              </div>
            </div>
            <h2>{{ t.sc_group_dialog }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.sc_act_dialogJump }}</span>
                <button
                  class="shortcut-button"
                  @click="beginShortcutRecording('dialogJump')"
                  @keydown="recordShortcut"
                >
                  {{
                    shortcutRecording === "dialogJump"
                      ? t.press_key
                      : shortcutLabel(shortcuts.dialogJump)
                  }}
                </button>
              </div>
              <div class="setting-row">
                <span>{{ t.sc_act_dialogPanel }}</span>
                <button
                  class="shortcut-button"
                  @click="beginShortcutRecording('dialogPanel')"
                  @keydown="recordShortcut"
                >
                  {{
                    shortcutRecording === "dialogPanel"
                      ? t.press_key
                      : shortcutLabel(shortcuts.dialogPanel)
                  }}
                </button>
              </div>
            </div>
            <h2>{{ t.sc_group_preview }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span
                  ><strong>{{ t.sc_act_preview }}</strong
                  ><small class="setting-hint">{{ t.sc_preview_hint }}</small></span
                >
                <button
                  class="shortcut-button"
                  @click="beginShortcutRecording('preview')"
                  @keydown="recordShortcut"
                >
                  {{
                    shortcutRecording === "preview"
                      ? t.press_key
                      : shortcutLabel(shortcuts.preview)
                  }}
                </button>
              </div>
              <div class="setting-row">
                <span
                  ><strong>{{ t.preview_close_on_blur }}</strong
                  ><small class="setting-hint">{{ t.preview_close_on_blur_desc }}</small></span
                >
                <SpringSwitch
                  :checked="previewCloseOnBlur"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.preview_close_on_blur"
                  @toggle="togglePreviewCloseOnBlur"
                />
              </div>
            </div>
            <p class="note">
              {{ t.quick_setting_tip }}
            </p></template
          >
          <template v-else-if="i === 5"
            ><h2>{{ t.sec_web_engines }}</h2>
            <p class="note">
              {{ t.web_engines_tip }}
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
                    {{ defaultWebEngine === engine.keyword ? t.is_default : t.set_default }}
                  </button>
                  <button
                    class="text-button danger-btn"
                    @click="removeWebEngine(engine.keyword)"
                  >
                    {{ t.category_delete }}
                  </button>
                </div>
              </div>
            </div>
            <h2>{{ t.add_search_engine }}</h2>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newEngineKeyword"
                  class="kw-input"
                  maxlength="16"
                  :placeholder="t.keyword_placeholder"
                />
                <input
                  v-model="newEngineName"
                  class="name-input"
                  maxlength="30"
                  :placeholder="t.engine_name_placeholder"
                />
                <input
                  v-model="newEngineUrl"
                  :placeholder="t.search_url_placeholder"
                  @keydown.enter.prevent="addWebEngine"
                />
                <button class="primary-button" @click="addWebEngine">
                  <Plus />{{ t.add }}
                </button>
              </div>
            </div></template
          >
          <template v-else-if="i === 6"
            ><h2>{{ t.sec_proxy }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.connection_mode }}</span>
                <div class="mode-row small">
                  <button
                    :class="{ active: proxyConfig.mode === 'system' }"
                    @click="
                      proxyConfig.mode = 'system';
                      saveProxyConfig();
                    "
                  >
                    {{ t.proxy_system }}</button
                  ><button
                    :class="{ active: proxyConfig.mode === 'direct' }"
                    @click="
                      proxyConfig.mode = 'direct';
                      saveProxyConfig();
                    "
                  >
                    {{ t.proxy_none }}</button
                  ><button
                    :class="{ active: proxyConfig.mode === 'manual' }"
                    @click="
                      proxyConfig.mode = 'manual';
                      saveProxyConfig();
                    "
                  >
                    {{ t.proxy_manual }}
                  </button>
                </div>
              </div>
              <template v-if="proxyConfig.mode === 'manual'">
                <div class="setting-row">
                  <span>{{ t.proxy_host }}</span>
                  <input
                    v-model="proxyConfig.host"
                    class="inline-input"
                    placeholder="127.0.0.1"
                    @change="saveProxyConfig"
                  />
                </div>
                <div class="setting-row">
                  <span>{{ t.proxy_port }}</span>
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
                  <span>{{ t.proxy_username }}</span>
                  <input
                    v-model="proxyConfig.username"
                    class="inline-input"
                    :placeholder="t.proxy_username_placeholder"
                    @change="saveProxyConfig"
                  />
                </div>
              </template>
              <div class="setting-row">
                <span>{{ t.connection_test }}</span>
                <div class="row-actions">
                  <span v-if="proxyTestStatus" class="status-hint">{{
                    proxyTestStatus
                  }}</span>
                  <button class="shortcut-button" @click="runProxyTest">
                    {{ t.test_connection }}
                  </button>
                </div>
              </div>
            </div></template
          >
          <template v-else-if="i === 7"
            ><h2>{{ t.sec_default_browser }}</h2>
            <p class="note">
              {{ t.default_browser_tip }}
            </p>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.system_browser }}</span>
                <button
                  class="switch-button"
                  :aria-pressed="defaultBrowser === 'system'"
                  @click="setDefaultBrowser('system')"
                >
                  {{ defaultBrowser === "system" ? t.in_use : t.select }}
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
                  {{ defaultBrowser === browser.path ? t.in_use : t.select }}
                </button>
              </div>
              <div class="setting-row">
                <span class="stack-cell"
                  ><strong>{{ t.custom_browser }}</strong
                  ><small
                    v-if="
                      defaultBrowser !== 'system' &&
                      !detectedBrowsers.some((b) => b.path === defaultBrowser)
                    "
                    >{{ defaultBrowser }}</small
                  ></span
                >
                <button class="shortcut-button" @click="pickCustomBrowser">
                  {{ t.choose_program }}
                </button>
              </div>
            </div></template
          >
          <template v-else-if="i === 8"
            ><h2>{{ t.sec_env_vars }}</h2>
            <p class="note">
              {{ t.env_tip }}
            </p>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input
                  v-model="newEnvKey"
                  class="kw-input"
                  maxlength="32"
                  :placeholder="t.env_name_placeholder"
                />
                <input
                  v-model="newEnvValue"
                  :placeholder="t.env_value_placeholder"
                  @keydown.enter.prevent="addEnvVar"
                />
                <button
                  v-if="desktop"
                  class="shortcut-button"
                  @click="pickEnvFolder"
                >
                  {{ t.choose_dir }}
                </button>
                <button class="primary-button" @click="addEnvVar">
                  <Plus />{{ t.add }}
                </button>
              </div>
              <div v-if="!envVars.length" class="setting-row">
                <span>{{ t.no_env_vars }}</span
                ><span>{{ t.use_system_env }}</span>
              </div>
              <div v-for="env in envVars" :key="env.key" class="setting-row">
                <span class="stack-cell"
                  ><kbd>%{{ env.key }}%</kbd><small>{{ env.value }}</small></span
                >
                <button
                  class="text-button danger-btn"
                  @click="removeEnvVar(env.key)"
                >
                  {{ t.category_delete }}
                </button>
              </div>
            </div></template
          >
          <template v-else-if="i === 9"
            ><h2>{{ t.sec_backup }}</h2>
            <BackupPanel :data-dir-path="dataDirPath" @restored="onBackupRestored" @open-data-dir="openDataDirectory" />
            </template
          >
          <template v-else-if="i === 10"
            ><h2>{{ t.sec_dialog_jump }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.dj_standard }}</span>
                <SpringSwitch
                  :checked="dialogTypeStandard"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_standard"
                  @toggle="dialogTypeStandard = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dj_modern }}</span>
                <SpringSwitch
                  :checked="dialogTypeModern"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_modern"
                  @toggle="dialogTypeModern = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dj_classic }}</span>
                <SpringSwitch
                  :checked="dialogTypeClassic"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_classic"
                  @toggle="dialogTypeClassic = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dj_custom }}</span>
                <SpringSwitch
                  :checked="dialogTypeCustom"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_custom"
                  @toggle="dialogTypeCustom = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dj_archive }}</span>
                <SpringSwitch
                  :checked="dialogTypeArchive"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_archive"
                  @toggle="dialogTypeArchive = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dj_admin }}</span>
                <SpringSwitch
                  :checked="dialogElevatedHelper"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dj_admin"
                  @toggle="dialogElevatedHelper = $event"
                />
              </div>
            </div>
            <div class="setting-card sub-card">
              <div class="setting-row">
                <span class="dj-admin-title">{{ t.dj_admin_helper }} · {{ t.dj_admin_info }}</span>
              </div>
              <p class="note">{{ t.dj_admin_body }}</p>
              <p class="note">{{ t.dj_admin_boundary }}</p>
            </div>
            <h2>{{ t.dj_strategy_title }}</h2>
            <div class="setting-card">
              <div v-for="row in djStrategyRows" :key="row.label" class="setting-row">
                <span><strong>{{ row.label }}</strong><small class="setting-hint">{{ row.desc }}</small></span>
              </div>
            </div>
            <div class="setting-card sub-card">
              <div class="setting-row">
                <span>{{ t.dp_demo }}</span>
                <button class="primary-button" @click="openDialogPanelPreview">
                  {{ t.dp_demo_btn }}
                </button>
              </div>
            </div></template
          >
          <template v-else-if="i === 11"
            ><h2>{{ t.sec_dialog_panel }}</h2>
            <div class="setting-card">
              <div class="setting-row">
                <span>{{ t.dp_enable }}</span>
                <SpringSwitch
                  :checked="dialogJumpEnabled"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dp_enable"
                  @toggle="dialogJumpEnabled = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_auto_show }}</span>
                <SpringSwitch
                  :checked="dialogAutoShow"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dp_auto_show"
                  @toggle="dialogAutoShow = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_scope }}</span>
                <div class="mode-row small">
                  <button :class="{ active: dialogJumpSettings.scope === 'favorites' }" @click="dialogJumpSettings.scope = 'favorites'; saveDialogJumpSettings()">
                    {{ t.dp_scope_fav }}</button
                  ><button :class="{ active: dialogJumpSettings.scope === 'all' }" @click="dialogJumpSettings.scope = 'all'; saveDialogJumpSettings()">
                    {{ t.dp_scope_all }}
                  </button>
                </div>
              </div>
              <div class="setting-row inline-form-row">
                <span>{{ t.dp_rows }}</span>
                <input v-model="newPanelRows" class="dj-number-input" type="number" min="3" max="20" @change="applyPanelRows" />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_width }}</span>
                <div class="mode-row small">
                  <button :class="{ active: dialogJumpSettings.panelWidth === 'auto' }" @click="dialogJumpSettings.panelWidth = 'auto'; saveDialogJumpSettings()">
                    {{ t.dp_width_auto }}</button
                  ><button :class="{ active: dialogJumpSettings.panelWidth !== 'auto' }" @click="dialogJumpSettings.panelWidth = 480; saveDialogJumpSettings()">
                    {{ t.dp_width_custom }}
                  </button>
                </div>
              </div>
              <div class="setting-row inline-form-row">
                <span>{{ t.dp_recent }}</span>
                <input v-model="newRecentCount" class="dj-number-input" type="number" min="1" max="50" @change="applyRecentFolders" />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_include_sub }}</span>
                <SpringSwitch
                  :checked="dialogIncludeSub"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dp_include_sub"
                  @toggle="dialogIncludeSub = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_auto_current }}</span>
                <SpringSwitch
                  :checked="dialogAutoCurrent"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dp_auto_current"
                  @toggle="dialogAutoCurrent = $event"
                />
              </div>
              <div class="setting-row">
                <span>{{ t.dp_auto_on_open }}</span>
                <SpringSwitch
                  :checked="dialogAutoOnOpen"
                  :on-label="t.on"
                  :off-label="t.off"
                  :aria-label="t.dp_auto_on_open"
                  @toggle="dialogAutoOnOpen = $event"
                />
              </div>
            </div>
            <h2>{{ t.dp_fav_title }}</h2>
            <div class="setting-card">
              <div class="setting-row inline-form-row">
                <input v-model="newFavoritePath" :placeholder="t.dp_default_dir" @keydown.enter.prevent="addDialogFavorite()" />
                <button class="text-button" @click="addDialogFavoriteViaPicker">{{ t.choose_dir }}</button>
                <button class="primary-button" @click="addDialogFavorite()">{{ t.add }}</button>
              </div>
              <div v-for="fav in dialogFavorites" :key="fav" class="setting-row">
                <span class="path-ellipsis" :title="fav">{{ fav }}</span>
                <button class="text-button danger-btn" @click="removeDialogFavorite(fav)">{{ t.remove }}</button>
              </div>
              <div v-if="!dialogFavorites.length" class="setting-row">
                <span class="muted-text">{{ t.dp_no_match }}</span>
              </div>
            </div>
            <div class="setting-card sub-card">
              <div class="setting-row inline-form-row">
                <span>{{ t.dp_default_dir }}</span>
                <input v-model="newDefaultDir" :placeholder="t.dp_default_dir" @change="applyDefaultDir" />
                <button class="text-button" @click="pickDefaultDir">{{ t.choose_dir }}</button>
              </div>
            </div>
            <p class="note">{{ t.dp_hint }}</p>
            <div class="setting-card sub-card">
              <div class="setting-row">
                <span>{{ t.dp_demo }}</span>
                <button class="primary-button" @click="openDialogPanelPreview">
                  {{ t.dp_demo_btn }}
                </button>
              </div>
            </div></template
          >
          </section>
        </section>
      </div>
      <footer>
        <span>{{ t.first_run_title }}</span><span class="push" /><button
          class="primary-button"
          @click="screen = 'home'"
        >
          {{ t.done }}
        </button>
      </footer>
    </div>
    <div v-else-if="(isQuickWindow || screen === 'quick') && !isDialogPanelWindow" class="quick-backdrop" @click.self="onQuickBackdropClick">
      <div class="window quick-window" @pointerdown.stop>
      <div
        v-if="quickSearchBackgroundImage"
        class="app-background-layer"
        aria-hidden="true"
      >
        <img :src="quickSearchBackgroundImage" alt="" draggable="false" />
      </div>
      <header class="quick-header">
        <img :src="logo" /><strong>{{ t.quick_title }}</strong><span class="push" /><button
          class="icon-button"
          :title="t.quick_help"
          @click="showQuickSettings"
        >
          <HelpCircle /></button
        ><button
          class="icon-button"
          :title="t.switch_to_full"
          @click="showMainWindow"
        >
          <PanelsTopLeft />
        </button><button
          class="icon-button"
          :title="t.close_quick"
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
                ? t.quick_ph_launcher
                : quickSource === 2
                  ? t.quick_ph_everything
                  : quickSource === 1
                    ? t.quick_ph_web
                    : t.quick_ph_terminal
            "
          /><span v-if="quickSource === 2" class="parameter-help"
            >/all {{ t.everything_all }} · /f {{ t.everything_files }} · /fo {{ t.everything_folders }}</span
          >
        </div>
        <div class="quick-tabs">
          <button
            v-for="(n, i) in [t.tab_items, t.tab_web, t.tab_everything, t.tab_terminal]"
            :class="{ active: quickSource === i }"
            :title="shortcutLabel(shortcuts.sources[i])"
            @keydown="recordShortcut"
            @click="quickSource = i"
            @contextmenu.prevent="beginShortcutRecording(i)"
          >
            {{ shortcutRecording === i ? t.press_key : n }}</button><span class="quick-count push"
            ><template v-if="quickSource === 0">{{ formatMessage(t.count_items, { count: quickResults.length }) }}</template
            ><template v-else-if="quickSource === 2">{{
              everythingTotal > everythingItems.length
                ? formatMessage(t.count_of_total, { shown: everythingItems.length, total: everythingTotal })
                : formatMessage(t.count_items, { count: everythingItems.length })
            }}</template
            ><template v-else-if="quickSource === 1">{{
              formatMessage(t.count_sources, { count: webSearchCandidates.length })
            }}</template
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
              :class="{ 'has-native-icon': Boolean(tileIcon(x)) }"
              ><ItemIcon
                v-if="tileIcon(x)"
                :icon="tileIcon(x)"
                :alt="x.name"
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
              items.length ? t.no_match : t.no_items_quick
            }}
          </p></template
        ><template v-else-if="quickSource === 2"
          ><div class="quick-kind">
            <span>{{
              everythingLoading
                ? t.everything_searching
                : everythingAvailable
                  ? t.everything_index
                  : t.everything_disconnected
            }}</span><button
              :class="{ active: panelSearch.startsWith('/all') }"
              @click="setQuickType(t.everything_all)"
            >
              /all</button
            ><button
              :class="{ active: panelSearch.startsWith('/f ') }"
              @click="setQuickType(t.everything_files)"
            >
              /f</button
            ><button
              :class="{ active: panelSearch.startsWith('/fo') }"
              @click="setQuickType(t.everything_folders)"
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
            {{ quickExpanded ? t.collapse : t.expand_all }} <kbd>F3</kbd>
          </button>
          <p v-if="!everythingItems.length && !everythingLoading" class="empty-tip">
            {{
              everythingMessage
                ? everythingMessage
                : panelSearch.replace(/^\/(all|fo|f)\s*/i, "").trim()
                  ? t.everything_not_found
                  : t.everything_ready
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
            <small>{{ t.everything_prefix }} {{ engine.keyword }}</small>
          </button>
          <p v-if="!panelSearch.trim()" class="empty-tip">
            {{ t.web_tab_hint }}
          </p>
        </template>
        <template v-else>
          <div class="quick-kind">
            <span>{{ t.terminal_title }}</span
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
              {{ terminalKeepOpen ? t.terminal_keep : t.terminal_autoclose }}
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
                ? formatMessage(t.terminal_shell_run, { shell: terminalShell === "powershell" ? "PowerShell" : "CMD" })
                : t.terminal_recent
            }}</small>
          </button>
          <p v-if="!terminalCandidates.length" class="empty-tip">
            {{ t.terminal_hint }}
          </p>
        </template>
      </section>
      <footer>
        <kbd>{{ shortcutLabel(shortcuts.moveSelectionUp) }} / {{ shortcutLabel(shortcuts.moveSelectionDown) }} {{ t.footer_select }}</kbd><kbd>{{ shortcutLabel(shortcuts.openSelected) }} {{ t.footer_open }}</kbd><kbd>{{ shortcutLabel(shortcuts.sourceNext) }} {{ t.footer_switch }}</kbd
        ><kbd>{{ shortcutLabel(shortcuts.closeQuick) }} {{ t.footer_close }}</kbd><span class="push" /><button
          @click="showQuickSettings"
        >
          {{ t.settings }}
        </button>
      </footer>
      </div>
    </div>
    <div v-if="addDialogOpen" class="modal-backdrop">
      <section
        class="sheet item-editor-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="add-title"
        @keydown.esc="closeAdd"
      >
        <form @submit.prevent="saveItem">
          <div class="sheet-body">
          <header class="sheet-head">
            <strong id="add-title">{{
              editingItemId !== null ? t.editor_edit : t.editor_add
            }}</strong
            ><button
              type="button"
              class="icon-button"
              :aria-label="t.close"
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
              {{ kindLabel(kind) }}
            </button>
          </div>
          <label
            >{{ t.display_name }}<input
              v-model="addName"
              maxlength="180"
              :placeholder="t.display_name_placeholder"
              autocomplete="off"
          /></label>
          <p v-if="!desktop && addType !== '网址'" class="note">
            {{ t.browser_no_local }}
          </p>
          <label v-if="addType !== '网址'"
            >{{ addType === "文件夹" ? t.folder_path : t.file_path }}
            <div class="actions">
              <input
                v-model="addTarget"
                maxlength="4096"
                :placeholder="t.target_placeholder"
              /><button type="button" class="primary-button" @click="addBrowse">
                {{ t.choose }}
              </button>
            </div></label
          ><label v-else
            >{{ t.url }}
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
                {{ fetchingSiteMeta ? t.fetching : t.fetch_meta }}
              </button>
            </div>
            <button
              v-if="fetchedSiteTitle && fetchedSiteTitle !== addName.trim()"
              type="button"
              class="text-button title-suggestion"
              @click="addName = fetchedSiteTitle"
            >
              {{ formatMessage(t.use_page_title, { title: fetchedSiteTitle }) }}
            </button></label
          ><label
            >{{ t.item_category }}<select v-model="itemCategory">
              <option v-for="c in userCategories" :key="c" :value="c">
                {{ translateCategory(c) }}
              </option>
            </select></label
          >
          <div class="icon-picker-box">
            <div class="icon-picker-head">
              <span class="icon-preview-box" :class="{ 'has-native-icon': Boolean(addPreviewIcon) }">
                <img
                  v-if="addPreviewIcon"
                  :src="addPreviewIcon"
                  :alt="t.icon_preview"
                  class="native-icon"
                  draggable="false"
                />
                <Globe v-else-if="addType === '网址'" />
                <Folder v-else-if="addType === '文件夹'" />
                <Files v-else />
              </span>
              <div class="icon-picker-meta">
                <strong>{{ t.item_icon }}</strong>
                <span>{{
                  addCustomIcon
                    ? t.icon_custom_in_use
                    : addType === "网址"
                      ? t.icon_default_url
                      : addType === "文件夹"
                        ? t.icon_default_folder
                        : t.icon_default_extracted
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
                {{ t.restore_default }}
              </button>
            </div>
            <div class="icon-picker-actions">
              <button
                type="button"
                :class="{ active: lobePickerOpen }"
                @click="toggleLobePicker"
              >
                {{ t.lobe_library }}
              </button>
              <button
                v-if="desktop"
                type="button"
                :class="{ active: withIconsPickerOpen }"
                @click="toggleWithIconsPicker"
              >
                {{ t.withicons_library }}
              </button>
              <button
                v-if="desktop"
                type="button"
                :class="{ active: localIconPickerOpen }"
                @click="toggleLocalIconPicker"
              >
                {{ t.local_icon_library }}
              </button>
              <button
                v-if="desktop"
                type="button"
                @click="pickCustomIconFile"
              >
                {{ t.custom_icon_file }}
              </button>
            </div>
            <div v-if="localIconPickerOpen" class="lobe-picker-panel">
              <div v-if="!localIconDirs.length" class="local-icon-empty">
                <p>
                  {{ t.local_lib_not_configured }}
                </p>
                <button
                  type="button"
                  class="primary-button"
                  @click="addLocalIconDir"
                >
                  <FolderOpen />{{ t.choose_icon_folder }}
                </button>
              </div>
              <template v-else>
                <div class="lobe-picker-bar">
                  <div class="local-icon-bar-top">
                    <input
                      v-model="localIconSearch"
                       :placeholder="t.search_local_icon"
                      class="lobe-search-input"
                      @keydown.enter.prevent
                    />
                    <button
                      type="button"
                      class="text-button"
                      :title="t.add_more_dirs"
                      @click="addLocalIconDir"
                    >
                      + {{ t.choose_dir }}
                    </button>
                    <button
                      type="button"
                      class="text-button"
                      :title="t.rescan_dirs"
                      @click="loadLocalIcons({ reset: true, forceRefresh: true })"
                    >
                      {{ t.refresh }}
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
                      {{ t.all }}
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
                  {{ formatMessage(t.some_dirs_unavailable, { dirs: localIconMissingDirs.map(folderDisplayName).join(", ") }) }}
                </div>
                <div v-if="localIconLoading" class="icon-picker-tip">
                  {{ t.scanning_icons }}
                </div>
                <div
                  v-else-if="!localIconItems.length"
                  class="icon-picker-tip"
                >
                  {{
                    localIconSearch.trim()
                      ? t.local_no_match
                      : t.local_no_icons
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
                      {{ t.showing }} {{ localIconItems.length }} / {{ localIconMatched }}
                      {{ formatMessage(t.matched_of_total, { total: localIconTotal }) }}
                    </span>
                    <button
                      v-if="localIconHasMore"
                      type="button"
                      class="text-button"
                      :disabled="localIconLoadingMore"
                      @click="loadLocalIcons({ reset: false, forceRefresh: false })"
                    >
                      {{ localIconLoadingMore ? t.loading : t.load_more }}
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
                     :placeholder="t.search_withicons"
                    class="lobe-search-input"
                    @keydown.enter.prevent
                  />
                  <select
                    v-model="withIconsCategory"
                    class="withicons-select"
                    :title="t.filter_by_category"
                  >
                    <option value="全部">
                      {{ t.all_categories }} ({{ withIconsMeta?.total_icons || 1200 }})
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
                    :title="t.switch_styles"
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
                    {{ t.style_auto_card }}
                  </button>
                  <button
                    type="button"
                    :class="{ active: withIconsMonoMode === 'dark' }"
                    @click="withIconsMonoMode = 'dark'"
                  >
                    {{ t.style_dark_badge }}
                  </button>
                  <button
                    type="button"
                    :class="{ active: withIconsMonoMode === 'transparent' }"
                    @click="withIconsMonoMode = 'transparent'"
                  >
                    {{ t.style_plain }}
                  </button>
                </div>
              </div>
              <div v-if="withIconsLoading" class="icon-picker-tip">
                {{ formatMessage(t.loading_withicons, { style: withIconsCurrentStyleLabel }) }}
              </div>
              <div v-else-if="!withIconsItems.length" class="icon-picker-tip">
                {{ t.withicons_no_match }}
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
                    {{ t.showing }} {{ withIconsItems.length }} / {{ withIconsMatched }}
                    {{ formatMessage(t.withicons_matched, { style: withIconsCurrentStyleLabel, styles: withIconsMeta?.total_styles || 34, variants: withIconsMeta?.total_variants || 40800 }) }}
                  </span>
                  <button
                    v-if="withIconsHasMore"
                    type="button"
                    class="text-button"
                    :disabled="withIconsLoadingMore"
                    @click="loadWithIcons({ reset: false })"
                  >
                    {{ withIconsLoadingMore ? t.loading : t.load_more }}
                  </button>
                </div>
              </template>
            </div>
            <div v-if="lobePickerOpen" class="lobe-picker-panel">
              <div class="lobe-picker-bar">
                <input
                  v-model="lobeSearch"
                   :placeholder="t.search_lobe"
                  class="lobe-search-input"
                  @keydown.enter.prevent
                />
                <div class="lobe-style-tabs">
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'auto' }"
                    @click="lobeStyle = 'auto'"
                  >
                    {{ t.style_auto_card }}
                  </button>
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'dark' }"
                    @click="lobeStyle = 'dark'"
                  >
                    {{ t.style_dark_badge }}
                  </button>
                  <button
                    type="button"
                    :class="{ active: lobeStyle === 'transparent' }"
                    @click="lobeStyle = 'transparent'"
                  >
                    {{ t.style_plain }}
                  </button>
                </div>
              </div>
              <div v-if="lobeIconsLoading" class="icon-picker-tip">
                {{ t.loading_lobe }}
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
                    {{ formatMessage(t.lobe_matched, { count: totalLobeMatches }) }}
                  </span>
                  <button
                    v-if="!lobeSearch.trim() && !lobeShowAll && totalLobeMatches > 48"
                    type="button"
                    class="text-button"
                    @click="lobeShowAll = true"
                  >
                    {{ formatMessage(t.expand_all_n, { count: totalLobeMatches }) }}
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
                {{ t.all }} ({{ allIconCandidates.length }})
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
              {{ t.extracting_icons }}
            </div>
            <div
              v-else-if="filteredIconCandidates.length || addType === '网址' || addType === '文件夹'"
              class="icon-grid-picker"
            >
              <button
                type="button"
                class="icon-swatch"
                :class="{ active: !addCustomIcon }"
:title="t.use_app_icon"
                @click="
                  addCustomIcon = null;
                  localIconSelectedPath = null;
                "
              >
                <Globe v-if="addType === '网址'" />
                <Folder v-else-if="addType === '文件夹'" />
                <Files v-else />
                <small>{{ t.default }}</small>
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
                <span>{{ t.text_badge }}</span>
                <input
                  v-model="badgeText"
                  maxlength="4"
                  :placeholder="t.badge_text_placeholder"
                  class="badge-text-input"
                  @input="onBadgeTextInput"
                />
                <input
                  v-model="badgeColor"
                  type="color"
                  class="badge-color-input"
:title="t.badge_color"
                  @input="applyGeneratedBadgeIcon()"
                />
                <button
                  type="button"
                  class="text-button"
                  @click="applyGeneratedBadgeIcon()"
                >
                  {{ t.apply_badge }}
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
          <div class="cover-picker">
            <div class="cover-picker-head">
              <strong>{{ t.cover_image }}</strong>
              <small>{{ t.cover_image_desc }}</small>
            </div>
            <div class="cover-picker-body">
              <div
                class="cover-preview"
                :class="{ 'has-image': Boolean(addCoverImage) }"
              >
                <img
                  v-if="addCoverImage"
                  :src="addCoverImage"
                  :alt="t.cover_image"
                  draggable="false"
                />
                <span v-else>{{ t.layout_cover }}</span>
              </div>
              <div class="cover-picker-actions">
                <button
                  type="button"
                  class="text-button"
                  :disabled="!desktop"
                  @click="pickCoverImageFile"
                >
                  {{ t.cover_pick }}
                </button>
                <button
                  v-if="addCoverImage"
                  type="button"
                  class="text-button"
                  @click="clearCoverImage"
                >
                  {{ t.cover_remove }}
                </button>
              </div>
            </div>
          </div>
          <div v-if="addType === '文件'" class="setting-row run-admin-row">
            <span class="stack-cell"
              >{{ t.run_as_admin_label
              }}<small>{{ t.run_as_admin_desc }}</small></span
            >
            <SpringSwitch
              :checked="addRunAsAdmin"
              :on-label="t.on"
              :off-label="t.off"
              :aria-label="t.run_as_admin_label"
              @toggle="addRunAsAdmin = $event"
            />
          </div>
          <p>{{ t.remove_safe_note }}</p>
          </div>
          <div class="sheet-foot">
            <div class="foot-left">
              <button type="button" @click="closeAdd">{{ t.cancel }}</button>
            </div>
            <div class="foot-right">
            <button class="primary-button" type="submit">
              {{ editingItemId !== null ? t.save_changes : t.save_item }}
            </button>
            </div>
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
        <Shield />{{ t.ctx_run_admin }}
      </button>
      <button
        v-if="contextMenu.item.kind === '文件'"
        @click="openItemWithDialog(contextMenu.item)"
      >
        <ExternalLink />{{ t.ctx_open_with }}
      </button>
      <button
        v-if="contextMenu.item.kind !== '网址'"
        @click="revealItemLocation(contextMenu.item)"
      >
        <FolderOpen />{{ t.ctx_open_location }}
      </button>
      <button
        v-if="contextMenu.item.kind !== '网址'"
        @click="openItemExplorerMenu(contextMenu.item)"
      >
        <MoreHorizontal />{{ t.ctx_explorer_menu }}
      </button>
      <button @click="copyItemTarget(contextMenu.item)">
        <Copy />{{
          contextMenu.item.kind === "网址" ? t.ctx_copy_url : t.ctx_copy_path
        }}
      </button>
      <button @click="createItemDesktopShortcut(contextMenu.item)">
        <Link2 />{{ t.ctx_desktop_shortcut }}
      </button>
      <hr />
      <button
        @click="
          closeContextMenu();
          add();
        "
      >
        <Plus />{{ t.ctx_new_item }}
      </button>
      <button @click="sortCurrentCategoryByName">
        <ArrowDownAZ />{{ t.ctx_sort_name }}
      </button>
      <button @click="editItem(contextMenu.item)">
        <PenTool />{{ t.ctx_edit }}
      </button>
      <button @click="editItem(contextMenu.item)">
        <Layers />{{ t.ctx_change_icon }}
      </button>
      <hr />
      <button
        class="danger-item"
        @click="remove(contextMenu.item)"
      >
        <Trash2 />{{ t.delete }}
      </button>
    </div>
    <div
      v-if="pocketDialogOpen"
      class="modal-backdrop"
      @click.self="pocketDialogOpen = false"
    >
      <form
        class="sheet pocket-sheet"
        role="dialog"
        aria-modal="true"
        @submit.prevent="confirmPocketCreate"
        @keydown.esc="pocketDialogOpen = false"
      >
        <header class="sheet-head">
          <strong>{{ t.pocket_new }}</strong>
          <button
            class="icon-button"
            type="button"
            @click="pocketDialogOpen = false"
          >
            <X />
          </button>
        </header>
        <div class="sheet-body">
          <label>
            <span>{{ t.pocket_name }}</span>
            <input
              ref="pocketDialogInput"
              v-model="pocketDialogName"
              maxlength="40"
              :placeholder="t.pocket_name_placeholder"
            />
          </label>
          <p class="pocket-sheet-hint">
            {{ formatMessage(t.pocket_created_in, { name: translateCategory(categories[selected]) }) }}
          </p>
        </div>
        <footer class="sheet-foot">
          <div class="foot-right">
            <button type="button" class="ghost-button" @click="pocketDialogOpen = false">
              {{ t.cancel }}
            </button>
            <button type="submit" class="primary-button" :disabled="!pocketDialogName.trim() || pocketDialogBusy">
              {{ t.pocket_create }}
            </button>
          </div>
        </footer>
      </form>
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
          <strong id="about-title">{{ t.about_title }}</strong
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
              <strong>{{ t.app_title }}</strong>
              <span class="about-ver">{{ formatMessage(t.about_portable, { version: APP_VERSION }) }}</span>
            </div>
            <p class="about-sub">
              {{ t.about_tagline }}
            </p>
            <span class="about-copy"
              >{{ t.about_copyright }}</span
            >
          </div>
          <button
            type="button"
            class="about-action-btn"
            @click="exitShineKy"
          >
            <Power />{{ t.quit_app }}
          </button>
        </div>
        <div class="about-section-title">{{ t.about_section_project }}</div>
        <div class="about-list">
          <div class="about-card">
            <div class="about-card-row">
              <RefreshCw class="about-card-icon" />
              <div class="about-card-body">
                <strong>
                  {{ t.online_update }}
                  <span v-if="updateInfo?.has_update" class="update-inline-tag">
                    {{ formatMessage(t.new_version, { version: updateInfo.latest_version }) }}
                  </span>
                </strong>
                <span>{{
                  updateInfo?.has_update
                    ? formatMessage(t.about_update_available, { version: updateInfo.latest_version })
                    : updateInfo
                      ? formatMessage(t.about_update_latest, { version: updateInfo.current_version })
                      : t.about_update_none
                }}</span>
              </div>
              <div class="about-card-actions">
                <button
                  type="button"
                  class="about-action-btn"
                  @click="openUpdateDialog"
                >
                  {{ t.release_notes }}
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  :disabled="updateChecking"
                  @click="checkUpdatesNow({ openDialog: true })"
                >
                  {{ updateChecking ? t.checking : t.check_update }}
                </button>
              </div>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <FileText class="about-card-icon" />
              <div class="about-card-body">
                <strong>{{ t.about_diagnostics }}</strong>
                <span>{{ t.about_diagnostics_desc }}</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="copyDiagnosticInfo"
              >
                <Copy />{{ t.copy_diagnostics }}
              </button>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <FolderOpen class="about-card-icon" />
              <div class="about-card-body">
                <strong>{{ t.about_privacy }}</strong>
                <span>{{ t.about_privacy_desc }}</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="openDataDirectory"
              >
                {{ t.open_data_dir }}
              </button>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <Shield class="about-card-icon" />
              <div class="about-card-body">
                <strong>{{ t.about_license }}</strong>
                <span>{{ t.about_license_desc }}</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="aboutLicenseExpanded = !aboutLicenseExpanded"
              >
                {{ aboutLicenseExpanded ? t.hide_license : t.view_license }}
              </button>
            </div>
            <div v-if="aboutLicenseExpanded" class="about-detail-box">
              <p>{{ t.license_p1 }}</p>
              <p>{{ t.license_p2 }}</p>
              <p>{{ t.license_p3 }}</p>
              <div class="about-license-links">
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://github.com/WendellDai-TECH/ShineKy/blob/main/LICENSE')"
                >
                  <ExternalLink />{{ t.view_gpl }}
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://github.com/WendellDai-TECH/ShineKy')"
                >
                  <ExternalLink />GitHub
                </button>
                <button
                  type="button"
                  class="about-action-btn"
                  @click="api.openWebUrl('https://gitee.com/SmartVision/ShineKy')"
                >
                  <ExternalLink />Gitee
                </button>
              </div>
            </div>
          </div>
          <div class="about-card">
            <div class="about-card-row">
              <Package class="about-card-icon" />
              <div class="about-card-body">
                <strong>{{ t.about_third_party }}</strong>
                <span>{{ t.about_third_party_desc }}</span>
              </div>
              <button
                type="button"
                class="about-action-btn"
                @click="aboutThirdPartyExpanded = !aboutThirdPartyExpanded"
              >
                {{ aboutThirdPartyExpanded ? t.hide_list : t.view_licenses }}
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
            <strong id="shortcuts-help-title">{{ t.shortcuts_title }}</strong>
            <span>{{ t.shortcuts_sub }}</span>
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
              <Search /><span>{{ t.sc_search }}</span>
            </div>
            <div class="keycap-row"><kbd>Tab</kbd></div>
            <small>{{ t.sc_search_desc }}</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <LayoutGrid /><span>{{ t.sc_zoom }}</span>
            </div>
            <div class="keycap-row"><kbd>Ctrl</kbd><span>+</span><kbd>{{ t.sc_wheel }}</kbd></div>
            <small>{{ t.sc_zoom_desc }}</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <Trash2 /><span>{{ t.sc_remove }}</span>
            </div>
            <div class="keycap-row"><kbd>Delete</kbd></div>
            <small>{{ t.sc_remove_desc }}</small>
          </div>
          <div class="shortcut-info-card">
            <div class="shortcut-card-title">
              <PanelsTopLeft /><span>{{ t.sc_quick }}</span>
              <span class="global-tag">{{ t.global }}</span>
            </div>
            <div class="keycap-row">
              <template
                v-for="(k, idx) in splitShortcutKeys(shortcuts.quickSearch)"
                :key="`qs-${idx}`"
              >
                <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
              </template>
            </div>
            <small>{{ t.sc_quick_desc }}</small>
          </div>
        </div>
        <div class="shortcut-info-card wide">
          <div class="shortcut-card-title">
            <Command /><span>{{ t.sc_main }}</span>
            <span class="global-tag">{{ t.global }}</span>
          </div>
          <div class="keycap-row">
            <template
              v-for="(k, idx) in splitShortcutKeys(shortcuts.mainWindow)"
              :key="`mw-${idx}`"
            >
              <span v-if="idx > 0">+</span><kbd>{{ k }}</kbd>
            </template>
          </div>
          <small>{{ t.sc_main_desc }}</small>
        </div>
        <div class="shortcuts-section">
          <div class="shortcuts-section-head">
            <strong>{{ t.sc_source_direct }}</strong>
            <span class="keycap-row inline">
              <kbd>{{ t.global }}</kbd>
            </span>
          </div>
          <div class="source-shortcut-grid">
            <div
              v-for="(label, idx) in [t.tab_items, t.tab_web, t.tab_everything, t.tab_terminal]"
              :key="idx"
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
            <span>{{ t.sc_next_prev }}</span>
          </div>
        </div>
        <div class="shortcuts-accordion">
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.quick = !shortcutsHelpSections.quick"
            >
              <span>{{ t.sc_in_quick }}</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.quick }"
              />
            </button>
            <div v-if="shortcutsHelpSections.quick" class="accordion-body">
              <div><kbd>{{ shortcutLabel(shortcuts.moveSelectionUp) }}</kbd> / <kbd>{{ shortcutLabel(shortcuts.moveSelectionDown) }}</kbd> {{ t.sc_select_move }}</div>
              <div><kbd>{{ shortcutLabel(shortcuts.openSelected) }}</kbd> {{ t.sc_open_action }}</div>
              <div><kbd>{{ shortcutLabel(shortcuts.expandResults) }}</kbd> {{ t.sc_expand_everything }} (<code>/all</code>、<code>/f</code>、<code>/fo</code>)</div>
              <div><kbd>{{ shortcutLabel(shortcuts.closeQuick) }}</kbd> {{ t.sc_close_quick_win }}</div>
            </div>
          </div>
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.drag = !shortcutsHelpSections.drag"
            >
              <span>{{ t.sc_drag_title }}</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.drag }"
              />
            </button>
            <div v-if="shortcutsHelpSections.drag" class="accordion-body">
              <div>{{ t.sc_drag_1 }}</div>
              <div>{{ t.sc_drag_2 }}</div>
              <div>{{ t.sc_drag_3 }}</div>
            </div>
          </div>
          <div class="accordion-item">
            <button
              type="button"
              class="accordion-trigger"
              @click="shortcutsHelpSections.menu = !shortcutsHelpSections.menu"
            >
              <span>{{ t.sc_ctx_title }}</span>
              <ChevronDown
                :class="{ rotated: shortcutsHelpSections.menu }"
              />
            </button>
            <div v-if="shortcutsHelpSections.menu" class="accordion-body">
              <div>{{ t.sc_ctx_desc }}</div>
            </div>
          </div>
        </div>
        <footer class="shortcuts-footer">
          <span><kbd>Esc</kbd> {{ t.sc_esc_close }}</span>
          <div class="shortcuts-footer-actions">
            <button
              type="button"
              @click="
                shortcutsHelpOpen = false;
                screen = 'settings';
                settingsTab = 4;
              "
            >
              {{ t.customize_shortcuts }}
            </button>
            <button
              type="button"
              class="primary-button"
              @click="shortcutsHelpOpen = false"
            >
              {{ t.close }}
            </button>
          </div>
        </footer>
      </section>
    </div>
    <div
      v-if="categoryConfigOpen"
      class="modal-backdrop"
    >
      <section
        class="sheet category-config-sheet"
        role="dialog"
        aria-modal="true"
        :aria-label="t.catcfg_cfg"
        @keydown.esc="closeCategoryConfig"
      >
        <header class="sheet-head">
          <strong
            >{{ t.catcfg_cfg }} ·
            {{ translateCategory(categoryConfigOpen) }}</strong
          >
          <button
            class="icon-button"
            :title="t.cancel"
            @click="closeCategoryConfig"
          >
            <X />
          </button>
        </header>
        <p class="note">{{ t.catcfg_cfgDesc }}</p>
        <div class="mode-row small category-config-tabs">
          <button
            v-for="tab in [
              { v: 'layout', label: t.catcfg_tabLayout },
              { v: 'cover', label: t.catcfg_tabCover },
              { v: 'behavior', label: t.catcfg_tabBehavior },
            ]"
            :key="tab.v"
            :class="{ active: categoryConfigTab === tab.v }"
            @click="categoryConfigTab = tab.v as typeof categoryConfigTab"
          >
            {{ tab.label }}
          </button>
        </div>
        <div class="category-config-body">
          <template v-if="categoryConfigTab === 'layout'">
            <div class="setting-row">
              <span>{{ t.arrangement }}</span>
              <div class="mode-row small">
                <button
                  v-for="opt in [
                    { v: 'grid', label: t.layout_grid },
                    { v: 'list', label: t.layout_list },
                    { v: 'cover', label: t.layout_cover },
                  ]"
                  :key="opt.v"
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).layout === opt.v,
                  }"
                  @click="
                    setCategoryPref(
                      categoryConfigOpen,
                      'layout',
                      opt.v as 'grid' | 'list' | 'cover',
                    )
                  "
                >
                  {{ opt.label }}
                </button>
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.grid_icon_size }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).iconSize"
                  type="range"
                  min="28"
                  max="76"
                  step="2"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'iconSize',
                      Number(($event.target as HTMLInputElement).value),
                    )
                  "
                /><span
                  >{{ effectivePrefs(categoryConfigOpen).iconSize }}px</span
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_cardGap }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).cardGap"
                  type="range"
                  min="0"
                  max="24"
                  step="1"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'cardGap',
                      Number(($event.target as HTMLInputElement).value),
                    )
                  "
                /><span
                  >{{ effectivePrefs(categoryConfigOpen).cardGap }}px</span
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_rowHeight }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).listRowHeight"
                  type="range"
                  min="32"
                  max="72"
                  step="2"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'listRowHeight',
                      Number(($event.target as HTMLInputElement).value),
                    )
                  "
                /><span
                  >{{ effectivePrefs(categoryConfigOpen).listRowHeight }}px</span
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_nameAlign }}</span>
              <div class="mode-row small">
                <button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).nameAlign === 'left',
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'nameAlign', 'left')
                  "
                >
                  {{ t.catcfg_alignLeft }}</button
                ><button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).nameAlign ===
                      'center',
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'nameAlign', 'center')
                  "
                >
                  {{ t.catcfg_alignCenter }}</button
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_iconChip }}</span>
              <SpringSwitch
                :checked="effectivePrefs(categoryConfigOpen).showIconChip"
                :on-label="t.on"
                :off-label="t.off"
                :aria-label="t.catcfg_iconChip"
                @toggle="
                  setCategoryPref(
                    categoryConfigOpen,
                    'showIconChip',
                    $event,
                  )
                "
              />
            </div>
          </template>
          <template v-else-if="categoryConfigTab === 'cover'">
            <div class="setting-row">
              <span>{{ t.cover_fallback_style }}</span>
              <div class="mode-row small">
                <button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).coverFallback ===
                      'classic',
                  }"
                  @click="
                    setCategoryPref(
                      categoryConfigOpen,
                      'coverFallback',
                      'classic',
                    )
                  "
                >
                  {{ t.cover_style_classic }}</button
                ><button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).coverFallback ===
                      'liquid',
                  }"
                  @click="
                    setCategoryPref(
                      categoryConfigOpen,
                      'coverFallback',
                      'liquid',
                    )
                  "
                >
                  {{ t.cover_style_liquid }}</button
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_coverColor }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).coverClassicColor"
                  type="color"
                  class="cover-color-input"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'coverClassicColor',
                      ($event.target as HTMLInputElement).value,
                    )
                  "
                /><span class="cover-color-hex">{{
                  effectivePrefs(categoryConfigOpen).coverClassicColor
                }}</span>
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_coverRadius }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).coverRadius"
                  type="range"
                  min="0"
                  max="24"
                  step="1"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'coverRadius',
                      Number(($event.target as HTMLInputElement).value),
                    )
                  "
                /><span
                  >{{ effectivePrefs(categoryConfigOpen).coverRadius }}px</span
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_coverPath }}</span>
              <SpringSwitch
                :checked="effectivePrefs(categoryConfigOpen).coverShowPath"
                :on-label="t.on"
                :off-label="t.off"
                :aria-label="t.catcfg_coverPath"
                @toggle="
                  setCategoryPref(
                    categoryConfigOpen,
                    'coverShowPath',
                    $event,
                  )
                "
              />
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_nameLines }}</span>
              <div class="mode-row small">
                <button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).coverNameLines === 1,
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'coverNameLines', 1)
                  "
                >
                  {{ t.catcfg_oneLine }}</button
                ><button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).coverNameLines === 2,
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'coverNameLines', 2)
                  "
                >
                  {{ t.catcfg_twoLine }}</button
                >
              </div>
            </div>
            <div class="setting-row">
              <span class="stack-cell"
                >{{ t.category_background
                }}<small>{{ t.category_background_desc }}</small></span
              >
              <div class="background-picker-actions">
                <button
                  class="text-button"
                  @click="pickCategoryBackground(categoryConfigOpen)"
                >
                  {{ t.background_pick }}
                </button>
                <button
                  v-if="effectivePrefs(categoryConfigOpen).background"
                  class="text-button"
                  @click="clearCategoryBackground(categoryConfigOpen)"
                >
                  {{ t.background_clear }}
                </button>
              </div>
            </div>
            <div
              v-if="effectivePrefs(categoryConfigOpen).background"
              class="setting-row"
            >
              <span />
              <div class="background-thumb">
                <img
                  :src="
                    effectivePrefs(categoryConfigOpen).background || undefined
                  "
                  :alt="t.category_background"
                  draggable="false"
                />
              </div>
            </div>
          </template>
          <template v-else>
            <div class="setting-row">
              <span>{{ t.catcfg_defaultSort }}</span>
              <div class="mode-row small">
                <button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).sortBy === 'manual',
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'sortBy', 'manual')
                  "
                >
                  {{ t.catcfg_sortManual }}</button
                ><button
                  :class="{
                    active: effectivePrefs(categoryConfigOpen).sortBy === 'name',
                  }"
                  @click="setCategoryPref(categoryConfigOpen, 'sortBy', 'name')"
                >
                  {{ t.catcfg_sortName }}</button
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_openMode }}</span>
              <div class="mode-row small">
                <button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).openMode ===
                      'dblclick',
                  }"
                  @click="
                    setCategoryPref(
                      categoryConfigOpen,
                      'openMode',
                      'dblclick',
                    )
                  "
                >
                  {{ t.open_dblclick }}</button
                ><button
                  :class="{
                    active:
                      effectivePrefs(categoryConfigOpen).openMode === 'click',
                  }"
                  @click="
                    setCategoryPref(categoryConfigOpen, 'openMode', 'click')
                  "
                >
                  {{ t.open_click }}</button
                >
              </div>
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_showCount }}</span>
              <SpringSwitch
                :checked="effectivePrefs(categoryConfigOpen).showCount"
                :on-label="t.on"
                :off-label="t.off"
                :aria-label="t.catcfg_showCount"
                @toggle="
                  setCategoryPref(categoryConfigOpen, 'showCount', $event)
                "
              />
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_emptyHint }}</span>
              <SpringSwitch
                :checked="effectivePrefs(categoryConfigOpen).emptyHint"
                :on-label="t.on"
                :off-label="t.off"
                :aria-label="t.catcfg_emptyHint"
                @toggle="
                  setCategoryPref(categoryConfigOpen, 'emptyHint', $event)
                "
              />
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_autoHide }}</span>
              <SpringSwitch
                :checked="effectivePrefs(categoryConfigOpen).autoHideOnLaunch"
                :on-label="t.on"
                :off-label="t.off"
                :aria-label="t.catcfg_autoHide"
                @toggle="
                  setCategoryPref(
                    categoryConfigOpen,
                    'autoHideOnLaunch',
                    $event,
                  )
                "
              />
            </div>
            <div class="setting-row">
              <span>{{ t.catcfg_dblclick }}</span>
              <div class="range-row">
                <input
                  :value="effectivePrefs(categoryConfigOpen).dblclickSpeed"
                  type="range"
                  min="200"
                  max="1000"
                  step="50"
                  @input="
                    setCategoryPref(
                      categoryConfigOpen,
                      'dblclickSpeed',
                      Number(($event.target as HTMLInputElement).value),
                    )
                  "
                /><span
                  >{{ effectivePrefs(categoryConfigOpen).dblclickSpeed }}ms</span
                >
              </div>
            </div>
          </template>
        </div>
        <div class="sheet-foot">
          <div class="foot-left">
            <button
              type="button"
              @click="resetCategoryPrefs(categoryConfigOpen)"
            >
              {{ t.catcfg_reset }}
            </button>
          </div>
          <div class="foot-right">
          <button
            class="primary-button"
            type="button"
            @click="closeCategoryConfig"
          >
            {{ t.save }}
          </button>
          </div>
        </div>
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
          <strong id="remove-title">{{ t.remove_confirm_title }}</strong
          ><button
            class="icon-button"
            type="button"
            @click="cancelRemoveItem"
          >
            <X />
          </button>
        </header>
        <p class="confirm-copy">
          {{ formatMessage(t.remove_confirm_body, { name: removingItem.name }) }}
        </p>
        <div class="sheet-foot">
          <div class="foot-left">
            <button type="button" @click="cancelRemoveItem">{{ t.cancel }}</button>
          </div>
          <div class="foot-right">
          <button
            class="danger-button"
            type="button"
            @click="confirmRemoveItem"
          >
            {{ t.confirm_remove }}
          </button>
          </div>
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
          <strong id="delete-cat-title">{{ t.delete_cat_title }}</strong
          ><button
            class="icon-button"
            type="button"
            @click="cancelDeleteCategory"
          >
            <X />
          </button>
        </header>
        <p class="confirm-copy">
          {{ formatMessage(t.delete_cat_body, { name: translateCategory(deletingCategory), favorites: t.category_favorites }) }}
        </p>
        <div class="sheet-foot">
          <div class="foot-left">
            <button type="button" @click="cancelDeleteCategory">{{ t.cancel }}</button>
          </div>
          <div class="foot-right">
          <button
            class="danger-button"
            type="button"
            @click="confirmDeleteCategory"
          >
            {{ t.confirm_delete }}
          </button>
          </div>
        </div>
      </section>
    </div>
    <div
      v-if="dragHintItem"
      class="drag-ghost"
      :style="{
        left: draggingItemPos.x + 14 + 'px',
        top: draggingItemPos.y + 14 + 'px',
      }"
    >
      <strong>{{ dragHintItem.name }}</strong>
      <span
        v-if="
          draggingItemTargetIndex !== null &&
          userCategories[draggingItemTargetIndex] &&
          userCategories[draggingItemTargetIndex] !== dragHintItem.category
        "
      >
        {{ formatMessage(t.move_to, { name: translateCategory(userCategories[draggingItemTargetIndex]) }) }}
      </span>
      <span
        v-else-if="
          draggingItemOverId !== null &&
          draggingItemOverId !== dragHintItem.id &&
          draggingItemOverName
        "
      >
        {{ formatMessage(draggingItemOverIndex !== null && draggingItemSourceIndex > draggingItemOverIndex ? t.move_before : t.move_after, { name: draggingItemOverName }) }}
      </span>
      <span v-else>{{ t.drag_reorder_hint }}</span>
    </div>
    <!-- Floating copy of the dragged tile: the real one stays in the grid
         (hidden) so its slot is preserved, this one follows the pointer. -->
    <div
      v-if="draggingItem"
      class="drag-float"
      :style="{
        left: draggingItemPos.x - dragGrabOffset.x + 'px',
        top: draggingItemPos.y - dragGrabOffset.y + 'px',
        width: dragTileSize.w + 'px',
        height: dragTileSize.h + 'px',
      }"
    >
      <span class="app-icon drag-float-icon" :class="{ 'is-pocket-block': isPocket(draggingItem) }">
        <span v-if="isPocket(draggingItem)" class="pocket-thumb"
          ><i v-for="(p, slot) in pocketPreviewSlots(draggingItem)" :key="p?.id ?? `empty-${slot}`" :class="{ 'is-empty': !p }"
            ><template v-if="p"
              ><ItemIcon v-if="pocketPreviewIcon(p)" :icon="pocketPreviewIcon(p)" /><Package v-else-if="isTool(p)" /><Globe v-else-if="makeIcon(p) === '网址'" /><Folder v-else-if="makeIcon(p) === '文件夹'" /><AppWindow v-else-if="makeIcon(p) === '应用'" /><NotebookPen v-else-if="makeIcon(p) === '图片'" /><Files v-else /></template
            ></i
          ></span
        ><ItemIcon v-else-if="tileIcon(draggingItem)" :icon="tileIcon(draggingItem)" :alt="draggingItem.name" />
        <Package v-else-if="isTool(draggingItem)" class="tool-glyph" />
        <Globe v-else-if="makeIcon(draggingItem) === '网址'" />
        <Folder v-else-if="makeIcon(draggingItem) === '文件夹'" />
        <AppWindow v-else-if="makeIcon(draggingItem) === '应用'" />
        <Files v-else />
      </span>
      <strong>{{ draggingItem.name }}</strong>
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
        {{ formatMessage(reorderingCategory.fromIndex > reorderingCategoryTargetIndex ? t.move_before : t.move_after, { name: translateCategory(userCategories[reorderingCategoryTargetIndex]) }) }}
      </span>
      <span v-else>{{ t.cat_reorder_hint }}</span>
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
          <strong id="update-dialog-title">{{ t.update_dialog_title }}</strong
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
                {{ formatMessage(t.current_short, { version: updateInfo?.current_version || APP_VERSION }) }}
                <template v-if="updateInfo">
                  → {{ formatMessage(t.latest_short, { version: updateInfo.latest_version }) }}
                </template>
              </strong>
              <span
                class="update-status-pill"
                :class="{ 'has-new': updateInfo?.has_update }"
              >
                {{
                  updateChecking
                    ? t.checking_dots
                    : updateInfo?.has_update
                      ? t.new_version_found
                      : updateInfo
                        ? t.up_to_date
                        : t.not_fetched
                }}
              </span>
            </div>
            <span v-if="activeReleaseEntry?.published_at" class="update-date">
              {{ formatMessage(t.publish_date, { date: formatReleaseDate(activeReleaseEntry.published_at) }) }}
              <template v-if="updateInfo?.source_label">
                · {{ formatMessage(t.source_label, { source: updateInfo.source_label, ms: updateInfo.latency_ms }) }}
              </template>
              <template v-if="updateInfo?.exe_asset && updateInfo.exe_asset.size > 0">
                · {{ formatMessage(t.portable_size, { size: formatFileSizeMb(updateInfo.exe_asset.size) }) }}
              </template>
              <template v-if="updateInfo?.sha256_url">
                · {{ t.sha_supported }}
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
              <RefreshCw />{{ updateChecking ? t.checking : t.recheck }}
            </button>
            <button
              v-if="updateInfo?.has_update && updateInfo.exe_asset"
              type="button"
              class="primary-button"
              :disabled="updateDownloading"
              @click="startDownloadAndApplyUpdate"
            >
              <Download />{{ updateDownloading ? t.updating : t.download_update }}
            </button>
            <button
              v-if="updateInfo?.html_url"
              type="button"
              class="about-action-btn"
              @click="api.openWebUrl(updateInfo.html_url)"
            >
              <ExternalLink />{{ t.release_page }}
            </button>
          </div>
        </div>
        <div class="update-source-bar">
          <span>{{ t.update_source }}</span>
          <div class="lobe-style-tabs">
            <button
              type="button"
              :class="{ active: updateSource === 'auto' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('auto', true)"
            >
              {{ t.update_auto_full }}
            </button>
            <button
              type="button"
              :class="{ active: updateSource === 'gitee' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('gitee', true)"
            >
              Gitee
            </button>
            <button
              type="button"
              :class="{ active: updateSource === 'github' }"
              :disabled="updateChecking || updateDownloading"
              @click="setUpdateSource('github', true)"
            >
              GitHub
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
            <template v-if="rel.is_current">{{ t.current_tag }}</template>
          </button>
        </div>
        <div class="release-notes-box">
          <div v-if="updateChecking && !updateInfo" class="icon-picker-tip">
            {{ t.loading_notes }}
          </div>
          <div v-else-if="!activeReleaseBlocks.length" class="icon-picker-tip">
            {{ t.no_notes }}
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
          {{ t.update_data_safe }}
        </div>
      </section>
    </div>
    <div
      v-if="isDialogPanelWindow"
      class="dialog-panel-shell"
      @keydown.esc="closeDialogPanelWindow"
    >
      <header class="dialog-panel-head">
        <FolderOpen class="dialog-panel-icon" />
        <strong>{{ t.dp_title }}</strong>
        <span v-if="dialogPanelInfo?.found" class="dialog-panel-strategy">
          {{ formatMessage(t.dp_strategy, { strategy: dialogPanelInfo.strategy }) }}
        </span>
        <span class="push" />
        <button class="icon-button" :title="t.dp_close" @click="closeDialogPanelWindow">
          <X />
        </button>
      </header>
      <div class="dialog-panel-search">
        <Search />
        <input
          id="dialog-panel-input"
          v-model="dialogPanelPath"
          :placeholder="t.dp_search_ph"
          @keydown.enter.prevent="performDialogJump(dialogPanelCandidates[dialogPanelSelectedIndex] || dialogPanelPath)"
          @keydown.down.prevent="dialogPanelSelectedIndex = Math.min(dialogPanelSelectedIndex + 1, dialogPanelCandidates.length - 1)"
          @keydown.up.prevent="dialogPanelSelectedIndex = Math.max(dialogPanelSelectedIndex - 1, 0)"
        />
        <button class="text-button" :title="t.dp_add_fav" @click="addDialogFavorite(dialogPanelPath)">
          <Plus />
        </button>
      </div>
      <div class="dialog-panel-list">
        <button
          v-for="(p, i) in dialogPanelCandidates"
          :key="p"
          type="button"
          class="dialog-panel-item"
          :class="{ active: i === dialogPanelSelectedIndex }"
          :title="p"
          @pointerenter="dialogPanelSelectedIndex = i"
          @click="performDialogJump(p)"
          @contextmenu.prevent="removeDialogFavorite(p)"
        >
          <Folder />
          <span>{{ p.split(/[\\/]/).filter(Boolean).pop() || p }}</span>
          <small>{{ p }}</small>
        </button>
        <p v-if="!dialogPanelCandidates.length" class="dialog-panel-empty">
          {{ t.dp_no_match }}
        </p>
      </div>
      <p v-if="dialogPanelMessage" class="dialog-panel-message" role="status">
        {{ dialogPanelMessage }}
      </p>
      <footer class="dialog-panel-foot">
        <span><kbd>Enter</kbd> {{ t.footer_open }}</span>
        <span><kbd>Esc</kbd> {{ t.dp_close }}</span>
        <span class="push" />
        <button class="text-button" @click="desktop ? invoke('open_dialog_panel_settings') : (screen = 'settings', settingsTab = 11)">
          {{ t.dp_settings }}
        </button>
      </footer>
    </div>
    <Transition
      ><div v-if="message" class="toast" role="status">
        {{ message }}
      </div></Transition
    >
  </div>
</template>
