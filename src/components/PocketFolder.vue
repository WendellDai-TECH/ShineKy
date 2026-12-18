<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Plus, Search, LayoutGrid, List, X, FolderOpen } from "lucide-vue-next";
import { api } from "../bridge";
import { formatMessage, t, translateCategory } from "../i18n";
import type { LauncherItem, Pocket } from "../types";
import ItemIcon from "./ItemIcon.vue";

/**
 * 收纳格（iOS 文件夹式）：
 * - 点击面板上的收纳格图标 → 展开层从图标位置放大出现，背景模糊压暗
 * - 展开层顶部是搜索栏 + 右侧「仅图标」切换；下方是图标网格
 * - 点击图标：收起后再启动；点击外部 / Esc：收起
 */
const props = defineProps<{
  pocket: Pocket | null;
  categories: string[];
}>();
const emit = defineEmits<{
  (e: "close"): void;
  (e: "launch", item: LauncherItem): void;
  (e: "add", pocketId: number): void;
  (e: "remove", pocketId: number, itemId: number): void;
  (e: "move-out", pocketId: number, itemId: number, category: string): void;
  (e: "dissolve", pocketId: number, mode: "keep" | "delete"): void;
  (e: "changed"): void;
}>();

const open = ref(false);
const closing = ref(false);
const search = ref("");
const iconsOnly = ref(localStorage.getItem("shineky.pocket.iconsOnly") === "1");
const activeIndex = ref(0);
const searchInput = ref<HTMLInputElement | null>(null);
/**
 * The closed pocket tile, captured on open. Only the tile's position matters
 * for the reveal: the sheet scales up from that point (`transform-origin` is
 * expressed as a percentage of the sheet, so no layout measurement is needed
 * and the first painted frame is already correct).
 */
const tilePoint = ref({ x: 0, y: 0 });
/** The closed tile itself: the origin for icons that have no preview cell. */
const tileRect = ref({ x: 0, y: 0, w: 0, h: 0 });
/**
 * Per-icon FLIP: entry id → the on-screen rect of its preview cell on the
 * closed tile, captured before the folder opens. After the sheet mounts each
 * icon is translated+scaled from its own cell to its slot, with a stagger so
 * they appear to fly out of the folder one after another.
 */
const flyFrom = ref<Map<number, { x: number; y: number; w: number; h: number }>>(new Map());
/** entry id → CSS transform that places the icon on its preview cell. */
const flyTransforms = ref<Map<number, string>>(new Map());
let suppressClickUntil = 0;

const entries = computed(() => props.pocket?.entries ?? []);
const filtered = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return entries.value;
  return entries.value.filter(
    (x) => x.name.toLowerCase().includes(q) || x.target.toLowerCase().includes(q),
  );
});

function openFolder(pocket: Pocket, tile: DOMRect) {
  // Capture the preview cells while the tile is still on screen.
  const cells = new Map<number, { x: number; y: number; w: number; h: number }>();
  for (const cell of document.querySelectorAll<HTMLElement>(".pocket-thumb i[data-preview-id]")) {
    const id = Number(cell.dataset.previewId);
    if (!Number.isFinite(id)) continue;
    const r = cell.getBoundingClientRect();
    if (r.width && r.height) cells.set(id, { x: r.left, y: r.top, w: r.width, h: r.height });
  }
  flyFrom.value = cells;
  flyTransforms.value = new Map();
  tileRect.value = { x: tile.left, y: tile.top, w: tile.width, h: tile.height };
  open.value = true;
  closing.value = false;
  search.value = "";
  activeIndex.value = 0;
  // The sheet is centred and sized `min(860px, 100% - 56px)` ×
  // `min(640px, 100% - 56px)`, so the tile's centre can be expressed as a
  // percentage of the sheet's own box without measuring anything.
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const sw = Math.min(860, vw - 56);
  const sh = Math.min(640, vh - 56);
  const cx = tile.left + tile.width / 2;
  const cy = tile.top + tile.height / 2;
  tilePoint.value = {
    x: ((cx - (vw - sw) / 2) / sw) * 100,
    y: ((cy - (vh - sh) / 2) / sh) * 100,
  };
  nextTick(() => searchInput.value?.focus());
}

/**
 * Measure the mounted sheet's icons and pin each one onto its preview cell.
 * Called from the Transition's `enter` hook, before the first frame paints.
 */
function pinIconsToCells() {
  const next = new Map<number, string>();
  const t = tileRect.value;
  for (const icon of document.querySelectorAll<HTMLElement>(".pf-tile[data-fly-id]")) {
    const id = Number(icon.dataset.flyId);
    // Icons beyond the 2×2 preview have no cell of their own; they emerge
    // from the folder's centre, which is what iOS does.
    const cell = flyFrom.value.get(id);
    if (!cell && !(t.w && t.h)) continue;
    const from = cell ?? { x: t.x + t.w / 4, y: t.y + t.h / 4, w: t.w / 2, h: t.h / 2 };
    const r = icon.getBoundingClientRect();
    if (!r.width || !r.height) continue;
    const scale = Math.max(0.18, Math.min(from.w / r.width, from.h / r.height));
    const dx = from.x + from.w / 2 - (r.left + r.width / 2);
    const dy = from.y + from.h / 2 - (r.top + r.height / 2);
    next.set(id, `translate(${dx}px, ${dy}px) scale(${scale})`);
  }
  flyTransforms.value = next;
}

/** After the reveal, drop the pins so the icons rest in their slots. */
function releaseIcons() {
  flyTransforms.value = new Map();
}
/** Runs after the leave transition, so the launch happens once the sheet is gone. */
let afterClose: (() => void) | null = null;
function onAfterLeave() {
  closing.value = false;
  emit("close");
  const fn = afterClose;
  afterClose = null;
  fn?.();
}

function close(after?: () => void) {
  if (!open.value || closing.value) return;
  closing.value = true;
  // Swallow clicks that land while the sheet shrinks back onto the tile.
  suppressClickUntil = performance.now() + 520;
  afterClose = after ?? null;
  open.value = false;
}

function onBackdropDown() {
  if (performance.now() < suppressClickUntil) return;
  close();
}

function onItemClick(item: LauncherItem) {
  if (performance.now() < suppressClickUntil) return;
  close(() => emit("launch", item));
}

function toggleIconsOnly() {
  iconsOnly.value = !iconsOnly.value;
  localStorage.setItem("shineky.pocket.iconsOnly", iconsOnly.value ? "1" : "0");
}

function onKeydown(e: KeyboardEvent) {
  if (!open.value) return;
  if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    close();
    return;
  }
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    const n = filtered.value.length;
    if (!n) return;
    activeIndex.value = (activeIndex.value + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
    return;
  }
  if (e.key === "Enter") {
    e.preventDefault();
    const item = filtered.value[activeIndex.value];
    if (item) onItemClick(item);
  }
}

/* ---- drop from the board into the folder ---- */
const dragOver = ref(false);
function onDragOver(e: DragEvent) {
  if (!e.dataTransfer?.types.includes("application/x-shineky-item")) return;
  e.preventDefault();
  dragOver.value = true;
}
function onDragLeave() {
  dragOver.value = false;
}
async function onDrop(e: DragEvent) {
  dragOver.value = false;
  if (!props.pocket) return;
  const raw = e.dataTransfer?.getData("application/x-shineky-item");
  if (!raw) return;
  e.preventDefault();
  try {
    const { id } = JSON.parse(raw) as { id: number };
    await api.pocketAdd(props.pocket.id, id);
    emit("changed");
  } catch (err) {
    console.error(err);
  }
}

/* ---- internal reorder ---- */
const draggingId = ref<number | null>(null);
const overId = ref<number | null>(null);
function onItemDragStart(item: LauncherItem, e: DragEvent) {
  draggingId.value = item.id;
  e.dataTransfer?.setData("text/plain", String(item.id));
  e.dataTransfer?.setData(
    "application/x-shineky-item",
    JSON.stringify({ id: item.id, fromPocket: props.pocket?.id }),
  );
  e.dataTransfer?.setData(
    "application/x-shineky-pocket-item",
    JSON.stringify({ id: item.id, pocketId: props.pocket?.id }),
  );
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
}
async function onReorderDrop(target: LauncherItem) {
  const moving = draggingId.value;
  draggingId.value = null;
  overId.value = null;
  if (moving == null || moving === target.id || !props.pocket) return;
  const ids = entries.value.map((x) => x.id);
  const from = ids.indexOf(moving);
  const to = ids.indexOf(target.id);
  ids.splice(from, 1);
  ids.splice(to, 0, moving);
  await api.pocketReorder(props.pocket.id, ids);
  emit("changed");
}

defineExpose({ openFolder, close, isOpen: open });

onMounted(() => window.addEventListener("keydown", onKeydown, true));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown, true));
watch(search, () => (activeIndex.value = 0));
</script>

<template>
  <Teleport to="body">
    <Transition
      name="pf"
      @enter="pinIconsToCells"
      @after-leave="onAfterLeave"
    >
      <div v-if="open && pocket" class="pf-layer" :class="{ closing }">
        <div class="pf-backdrop" @pointerdown="onBackdropDown" />
        <section
          class="pf-folder"
          :class="{ 'icons-only': iconsOnly, 'drag-over': dragOver }"
          :style="{ transformOrigin: `${tilePoint.x}% ${tilePoint.y}%` }"
          role="dialog"
          :aria-label="pocket.name"
          @dragover="onDragOver"
          @dragleave="onDragLeave"
          @drop="onDrop"
          @pointerdown.stop
        >
          <header class="pf-top">
            <h2>{{ pocket.name }}</h2>
            <span class="pf-count">{{ formatMessage(t.pocket_count, { count: entries.length }) }}</span>
            <div class="pf-search">
              <Search />
              <input
                ref="searchInput"
                v-model="search"
                :placeholder="t.pocket_search"
                spellcheck="false"
                @keydown.stop
              />
            </div>
            <button
              class="icon-button pf-mode"
              :class="{ active: iconsOnly }"
              :aria-pressed="iconsOnly"
              :title="iconsOnly ? t.pocket_show_names : t.pocket_icons_only"
              @click="toggleIconsOnly"
            >
              <LayoutGrid v-if="!iconsOnly" />
              <List v-else />
            </button>
          </header>

          <div v-if="!entries.length" class="pf-empty">
            <strong>{{ t.pocket_empty }}</strong>
            <span>{{ t.pocket_empty_body }}</span>
          </div>
          <div v-else-if="!filtered.length" class="pf-empty">{{ search }}</div>

          <div v-else class="pf-grid" :class="{ 'icons-only': iconsOnly }">
            <button
              v-for="(x, i) in filtered"
              :key="x.id"
              class="pf-tile"
              :data-fly-id="x.id"
              :style="{
                '--fly': flyTransforms.get(x.id) ?? 'none',
                '--fly-delay': Math.min(i, 14) * 26 + 'ms',
              }"
              :class="{
                active: i === activeIndex,
                'reorder-over': overId === x.id && draggingId !== x.id,
                'is-flying': flyTransforms.has(x.id),
              }"
              :title="iconsOnly ? x.name : ''"
              draggable="true"
              @click="onItemClick(x)"
              @dragstart="onItemDragStart(x, $event)"
              @dragend="draggingId = null; overId = null"
              @dragover="overId = x.id"
              @drop.prevent="onReorderDrop(x)"
            >
              <span class="pf-icon">
                <ItemIcon v-if="x.custom_icon || x.icon" :icon="x.custom_icon || x.icon" />
                <FolderOpen v-else-if="x.kind === '文件夹'" />
                <span v-else class="pf-letter">{{ x.name.charAt(0).toUpperCase() }}</span>
              </span>
              <strong v-if="!iconsOnly">{{ x.name }}</strong>
              <small v-if="!iconsOnly">{{ translateCategory(x.category) }}</small>
            </button>
          </div>

          <footer class="pf-foot">
            <span>{{ t.pocket_remove_from }} / {{ t.pocket_move_to_category }}</span>
            <span class="push" />
            <button class="text-button" @click="emit('add', pocket.id)"><Plus />{{ t.pocket_add }}</button>
            <button
              class="text-button muted-btn"
              :title="t.pocket_dissolve"
              @click="emit('dissolve', pocket.id, 'keep')"
            >
              <FolderOpen />{{ t.pocket_dissolve_keep }}
            </button>
            <button class="text-button" @click="close()"><X />{{ t.tool_back }}</button>
          </footer>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.pf-layer {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: grid;
  place-items: center;
  padding: 28px;
  pointer-events: none;
}
.pf-backdrop {
  position: absolute;
  inset: 0;
  background: color-mix(in srgb, #0d1729 30%, transparent);
  backdrop-filter: blur(14px) saturate(120%);
  pointer-events: auto;
}
.pf-folder {
  position: relative;
  pointer-events: auto;
  width: min(860px, 100%);
  max-height: min(640px, 100%);
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px 18px 14px;
  border-radius: calc(var(--corner) * 1.15);
  border: 1px solid color-mix(in srgb, var(--line) 70%, transparent);
  background: color-mix(in srgb, var(--paper) 92%, transparent);
  box-shadow:
    0 30px 90px rgba(13, 23, 41, 0.38),
    inset 0 1px 0 color-mix(in srgb, #fff 28%, transparent);
  backdrop-filter: blur(28px) saturate(150%);
}
.pf-folder.drag-over {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent), 0 30px 90px rgba(13, 23, 41, 0.38);
}
.pf-top {
  display: flex;
  align-items: center;
  gap: 10px;
}
.pf-top h2 {
  margin: 0;
  font-size: 15px;
  font-weight: 660;
  white-space: nowrap;
}
.pf-count {
  font-size: 11px;
  color: var(--muted);
  white-space: nowrap;
}
.pf-search {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 32px;
  padding: 0 10px;
  border-radius: calc(var(--corner) * 0.55);
  border: 1px solid var(--line);
  background: var(--soft);
}
.pf-search svg {
  flex: none;
  width: 14px;
  height: 14px;
  color: var(--muted);
}
.pf-search input {
  flex: 1;
  min-width: 0;
  border: 0;
  background: transparent;
  outline: none;
  color: var(--ink);
  font: inherit;
  font-size: 12.5px;
}
.pf-mode {
  flex: none;
}
.pf-mode.active {
  color: var(--accent);
}
.pf-empty {
  flex: 1;
  min-height: 160px;
  display: grid;
  place-content: center;
  gap: 4px;
  text-align: center;
  color: var(--muted);
  font-size: 12px;
}
.pf-empty strong {
  color: var(--ink);
  font-size: 13px;
}
.pf-grid {
  flex: 1;
  min-height: 0;
  overflow: auto;
  display: grid;
  grid-template-columns: repeat(auto-fill, 96px);
  justify-content: space-between;
  gap: 8px;
  align-content: start;
  padding: 6px 2px;
}
.pf-grid.icons-only {
  grid-template-columns: repeat(auto-fill, 52px);
  justify-content: start;
  gap: 6px;
}
.pf-tile {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 12px 4px 10px;
  border: 1px solid transparent;
  border-radius: var(--tile-radius, 13px);
  background: transparent;
  color: var(--ink);
  font: inherit;
  cursor: pointer;
  transition: background-color 0.12s ease, border-color 0.12s ease;
}
.pf-tile:hover,
.pf-tile.active {
  background: var(--card-hover-bg);
  border-color: var(--line);
}
.pf-tile.reorder-over {
  border-color: var(--accent);
}
.pf-icon {
  display: grid;
  place-items: center;
  width: 44px;
  height: 44px;
  border-radius: 11px;
  background: var(--card-bg);
  color: var(--accent);
}
.pf-icon img,
.pf-icon :deep(.item-icon) {
  width: 36px;
  height: 36px;
  object-fit: contain;
}
.pf-icon svg {
  width: 20px;
  height: 20px;
}
.pf-letter {
  font-weight: 700;
  font-size: 17px;
  color: var(--accent);
}
.pf-tile strong {
  max-width: 100%;
  font-size: 11.5px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.pf-tile small {
  max-width: 100%;
  font-size: 10px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.pf-foot {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  color: var(--muted);
}
.push {
  flex: 1;
}

/* Open: the sheet fades and settles in, then each icon flies out of its own
   preview cell (`--fly`, measured per icon) with a stagger. Close: reverse. */
.pf-enter-active .pf-folder,
.pf-leave-active .pf-folder {
  transition:
    transform 0.36s cubic-bezier(0.32, 0.72, 0, 1),
    opacity 0.28s ease;
}
.pf-enter-from .pf-folder,
.pf-leave-to .pf-folder {
  transform: scale(0.9);
  opacity: 0;
}
/* Per-icon FLIP. `--fly` (written by the `enter` hook) is the start state; a
   one-shot keyframe animation runs from it to identity, so the first painted
   frame already shows the icon on its preview cell and it then flies to its
   slot. The delay staggers the icons so they emerge one after another. */
.pf-tile.is-flying {
  animation: pf-icon-in 0.52s cubic-bezier(0.22, 1, 0.36, 1) both;
  animation-delay: var(--fly-delay, 0ms);
}
@keyframes pf-icon-in {
  from {
    transform: var(--fly);
    opacity: 0;
  }
  to {
    transform: none;
    opacity: 1;
  }
}
/* Closing: fly each icon back onto its preview cell, inner ones first. */
.pf-leave-active .pf-tile {
  animation: pf-icon-out 0.26s cubic-bezier(0.4, 0, 1, 1) both;
  animation-delay: var(--fly-delay, 0ms);
}
@keyframes pf-icon-out {
  from {
    transform: none;
    opacity: 1;
  }
  to {
    transform: var(--fly);
    opacity: 0;
  }
}
.pf-enter-active .pf-backdrop,
.pf-leave-active .pf-backdrop {
  transition: opacity 0.32s ease;
}
.pf-enter-from .pf-backdrop,
.pf-leave-to .pf-backdrop {
  opacity: 0;
}
@media (prefers-reduced-motion: reduce) {
  .pf-enter-active .pf-folder,
  .pf-leave-active .pf-folder {
    transition: opacity 0.12s ease !important;
  }
  .pf-tile,
  .pf-enter-active .pf-tile.is-flying,
  .pf-leave-active .pf-tile {
    transition: opacity 0.12s ease !important;
    transform: none !important;
  }
}
</style>
