<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Plus, Search, LayoutGrid, List, X, FolderOpen, ChevronRight } from "lucide-vue-next";
import { api } from "../bridge";
import { formatMessage, t, translateCategory } from "../i18n";
import type { LauncherItem, Pocket } from "../types";

/**
 * 收纳格抽屉：从分类面板底部由下往上滑出。
 * - 点击面板外（遮罩）收起，不触发底下任何东西
 * - 点击抽屉内图标：先收起，再在收起动画的回调里启动
 * - 搜索栏右侧「仅图标」按钮：两态切换，保留关键词
 * - Esc 只收起抽屉
 */
const props = defineProps<{
  pocket: Pocket | null;
  categories: string[];
}>();
const emit = defineEmits<{
  (e: "close"): void;
  (e: "select", pocket: Pocket): void;
  (e: "launch", item: LauncherItem): void;
  (e: "add", pocketId: number): void;
  (e: "remove", pocketId: number, itemId: number): void;
  (e: "move-out", pocketId: number, itemId: number, category: string): void;
  (e: "dissolve", pocketId: number, mode: "keep" | "delete"): void;
  (e: "changed"): void;
}>();

const search = ref("");
const iconsOnly = ref(localStorage.getItem("shineky.pocket.iconsOnly") === "1");
const activeIndex = ref(0);
const open = ref(false);
const searchInput = ref<HTMLInputElement | null>(null);
const closing = ref(false);
let suppressClickUntil = 0;

const entries = computed(() => props.pocket?.entries ?? []);
const filtered = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return entries.value;
  return entries.value.filter(
    (x) => x.name.toLowerCase().includes(q) || x.target.toLowerCase().includes(q),
  );
});

function openDrawer(pocket: Pocket) {
  emit("select", pocket);
  open.value = true;
  closing.value = false;
  activeIndex.value = 0;
  nextTick(() => searchInput.value?.focus());
}

/** Close, then run `after` once the slide-down animation has finished. */
function close(after?: () => void) {
  if (!open.value || closing.value) return;
  closing.value = true;
  // Intercept any click that lands during the animation so nothing underneath fires.
  suppressClickUntil = performance.now() + 300;
  window.setTimeout(() => {
    open.value = false;
    closing.value = false;
    emit("close");
    after?.();
  }, 220);
}

function onScrimClick() {
  if (performance.now() < suppressClickUntil) return;
  close();
}

function onItemPointerDown(item: LauncherItem) {
  // Record the launch target; the actual click is handled in onItemClick so a
  // drag (which never clicks) does not launch.
  void item;
}

function onItemClick(item: LauncherItem) {
  if (performance.now() < suppressClickUntil) return;
  close(() => emit("launch", item));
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

function toggleIconsOnly() {
  iconsOnly.value = !iconsOnly.value;
  localStorage.setItem("shineky.pocket.iconsOnly", iconsOnly.value ? "1" : "0");
}

// Drop targets: accept items dragged from the board (handled by the parent via
// a custom event) so adding to the pocket is a one-step drag.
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

// Internal reorder within the drawer.
const draggingId = ref<number | null>(null);
const overId = ref<number | null>(null);
function onReorderDragStart(item: LauncherItem, e: DragEvent) {
  draggingId.value = item.id;
  e.dataTransfer?.setData("text/plain", String(item.id));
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

// Drag a member OUT of the drawer onto a sidebar category: the parent handles
// the drop, we just advertise the payload.
function onItemDragStart(item: LauncherItem, e: DragEvent) {
  e.dataTransfer?.setData("application/x-shineky-item", JSON.stringify({ id: item.id, fromPocket: props.pocket?.id }));
  e.dataTransfer?.setData("application/x-shineky-pocket-item", JSON.stringify({ id: item.id, pocketId: props.pocket?.id }));
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
}

function categoryLabel(name: string) {
  return translateCategory(name);
}

defineExpose({ openDrawer, close, isOpen: open });

onMounted(() => window.addEventListener("keydown", onKeydown, true));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown, true));
watch(search, () => (activeIndex.value = 0));
</script>

<template>
  <Teleport to="body">
    <Transition name="pocket">
      <div v-if="open && pocket" class="pocket-layer" :class="{ closing }">
        <div class="pocket-scrim" @pointerdown="onScrimClick" />
        <section
          class="pocket-drawer"
          :class="{ 'icons-only': iconsOnly, 'drag-over': dragOver }"
          role="dialog"
          :aria-label="pocket.name"
          @dragover="onDragOver"
          @dragleave="onDragLeave"
          @drop="onDrop"
          @pointerdown.stop
        >
          <div class="pocket-grip" aria-hidden="true" />
          <header class="pocket-top">
            <div class="pocket-search">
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
              class="icon-button pocket-mode"
              :class="{ active: iconsOnly }"
              :aria-pressed="iconsOnly"
              :title="iconsOnly ? t.pocket_show_names : t.pocket_icons_only"
              @click="toggleIconsOnly"
            >
              <LayoutGrid v-if="!iconsOnly" />
              <List v-else />
            </button>
          </header>

          <div class="pocket-title-row">
            <h2>{{ pocket.name }}</h2>
            <span class="pocket-count">{{ formatMessage(t.pocket_count, { count: entries.length }) }}</span>
            <span class="push" />
            <button class="text-button" @click="emit('add', pocket.id)"><Plus />{{ t.pocket_add }}</button>
            <div class="pocket-dissolve">
              <button class="text-button muted-btn" :title="t.pocket_dissolve" @click="emit('dissolve', pocket.id, 'keep')">
                <FolderOpen />{{ t.pocket_dissolve_keep }}
              </button>
            </div>
          </div>

          <div v-if="!entries.length" class="pocket-empty">
            <strong>{{ t.pocket_empty }}</strong>
            <span>{{ t.pocket_empty_body }}</span>
          </div>
          <div v-else-if="!filtered.length" class="pocket-empty">{{ search }}</div>

          <div v-else class="pocket-grid" :class="{ 'icons-only': iconsOnly, list: !iconsOnly }">
            <button
              v-for="(x, i) in filtered"
              :key="x.id"
              class="pocket-tile"
              :class="{ active: i === activeIndex, 'reorder-over': overId === x.id && draggingId !== x.id }"
              :title="iconsOnly ? x.name : ''"
              draggable="true"
              @pointerdown="onItemPointerDown(x)"
              @click="onItemClick(x)"
              @dragstart="onItemDragStart(x, $event)"
              @dragend="draggingId = null; overId = null"
              @dragover="overId = x.id"
              @drop.prevent="onReorderDrop(x)"
            >
              <span class="pocket-icon">
                <img v-if="x.icon" :src="x.icon" :alt="''" draggable="false" />
                <FolderOpen v-else-if="x.kind === '文件夹'" />
                <span v-else class="pocket-letter">{{ x.name.charAt(0).toUpperCase() }}</span>
              </span>
              <strong v-if="!iconsOnly">{{ x.name }}</strong>
              <small v-if="!iconsOnly">{{ categoryLabel(x.category) }}</small>
              <ChevronRight v-if="i === activeIndex" class="pocket-cursor" />
            </button>
          </div>

          <footer class="pocket-foot">
            <span>{{ t.pocket_remove_from }} / {{ t.pocket_move_to_category }}</span>
            <span class="push" />
            <button class="text-button" @click="close()"><X />{{ t.tool_back }}</button>
          </footer>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.pocket-layer {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  pointer-events: none;
}
.pocket-scrim {
  position: absolute;
  inset: 0;
  background: transparent;
  pointer-events: auto;
}
.pocket-drawer {
  position: relative;
  pointer-events: auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
  max-height: 72vh;
  margin: 0 8px 8px;
  padding: 10px 16px 12px;
  border-radius: var(--corner);
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--paper) 96%, transparent);
  box-shadow: 0 -18px 48px rgba(20, 30, 62, 0.22);
  backdrop-filter: blur(18px);
}
.pocket-drawer.drag-over {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent), 0 -18px 48px rgba(20, 30, 62, 0.22);
}
.pocket-grip {
  align-self: center;
  width: 44px;
  height: 4px;
  border-radius: 2px;
  background: color-mix(in srgb, var(--ink) 18%, transparent);
}
.pocket-top {
  display: flex;
  gap: 8px;
  align-items: center;
}
.pocket-search {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 32px;
  padding: 0 10px;
  border-radius: calc(var(--corner) * 0.55);
  border: 1px solid var(--line);
  background: var(--soft);
}
.pocket-search svg {
  width: 14px;
  height: 14px;
  color: var(--muted);
}
.pocket-search input {
  flex: 1;
  border: 0;
  background: transparent;
  outline: none;
  color: var(--ink);
  font: inherit;
  font-size: 12.5px;
}
.pocket-mode {
  flex: none;
}
.pocket-mode.active {
  color: var(--accent);
}
.pocket-title-row {
  display: flex;
  align-items: center;
  gap: 10px;
}
.pocket-title-row h2 {
  margin: 0;
  font-size: 13px;
  font-weight: 650;
}
.pocket-count {
  font-size: 11px;
  color: var(--muted);
}
.push {
  flex: 1;
}
.pocket-dissolve {
  display: flex;
}
.pocket-empty {
  flex: 1;
  min-height: 120px;
  display: grid;
  place-content: center;
  gap: 4px;
  text-align: center;
  color: var(--muted);
  font-size: 12px;
  border: 1px dashed var(--line);
  border-radius: calc(var(--corner) * 0.5);
}
.pocket-empty strong {
  color: var(--ink);
  font-size: 13px;
}
.pocket-grid {
  flex: 1;
  min-height: 0;
  overflow: auto;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(86px, 1fr));
  gap: 6px;
  align-content: start;
  padding: 4px;
}
.pocket-grid.icons-only {
  grid-template-columns: repeat(auto-fill, 44px);
  gap: 4px;
}
.pocket-tile {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 8px 4px;
  border: 1px solid transparent;
  border-radius: calc(var(--tile-radius));
  background: transparent;
  color: var(--ink);
  font: inherit;
  cursor: pointer;
  transition: background-color 0.12s ease, border-color 0.12s ease;
}
.pocket-tile:hover,
.pocket-tile.active {
  background: var(--card-hover-bg);
  border-color: var(--line);
}
.pocket-tile.reorder-over {
  border-color: var(--accent);
}
.pocket-grid.icons-only .pocket-tile {
  padding: 6px;
}
.pocket-icon {
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  border-radius: 9px;
  background: var(--card-bg);
  color: var(--accent);
}
.pocket-icon img {
  width: 30px;
  height: 30px;
  object-fit: contain;
}
.pocket-icon svg {
  width: 20px;
  height: 20px;
}
.pocket-letter {
  font-weight: 700;
  font-size: 15px;
  color: var(--accent);
}
.pocket-tile strong {
  max-width: 100%;
  font-size: 11px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.pocket-tile small {
  font-size: 10px;
  color: var(--muted);
}
.pocket-cursor {
  position: absolute;
  left: 2px;
  top: 50%;
  width: 12px;
  height: 12px;
  transform: translateY(-50%);
  color: var(--accent);
}
.pocket-foot {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  color: var(--muted);
}

/* Slide up from the bottom edge of the category panel. */
.pocket-enter-active,
.pocket-leave-active {
  transition: opacity 0.22s ease;
}
.pocket-enter-active .pocket-drawer,
.pocket-leave-active .pocket-drawer {
  transition: transform 0.26s cubic-bezier(0.32, 0.72, 0, 1);
}
.pocket-enter-from,
.pocket-leave-to {
  opacity: 0;
}
.pocket-enter-from .pocket-drawer,
.pocket-leave-to .pocket-drawer {
  transform: translateY(100%);
}
.pocket-layer.closing .pocket-drawer {
  transform: translateY(100%);
  transition: transform 0.2s cubic-bezier(0.4, 0, 1, 1);
}
@media (prefers-reduced-motion: reduce) {
  .pocket-enter-active,
  .pocket-leave-active,
  .pocket-enter-active .pocket-drawer,
  .pocket-leave-active .pocket-drawer {
    transition: opacity 0.12s ease !important;
  }
  .pocket-enter-from .pocket-drawer,
  .pocket-leave-to .pocket-drawer {
    transform: none;
  }
}
</style>
