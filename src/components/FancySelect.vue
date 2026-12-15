<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only
//
// Dropdown picker with a spring-animated list and a sliding highlight,
// modelled on Lucian UX/UI Prompt #031 (MIT, Seokwoooo). Supports single
// and multi select; the trigger shows a badge, a title and a subtitle.

import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";

export interface FancyOption {
  value: string;
  label: string;
  /** Short badge text (2–3 chars) shown in the coloured square. */
  badge?: string;
  /** Secondary line under the label. */
  hint?: string;
  /** CSS colour / gradient for the badge. */
  color?: string;
}

const props = withDefaults(
  defineProps<{
    options: FancyOption[];
    /** Single mode: string. Multi mode: array of strings. */
    modelValue: string | string[];
    multi?: boolean;
    placeholder?: string;
    /** Label shown above the trigger. */
    label?: string;
    /** Text on the trigger when nothing is picked. */
    emptyText?: string;
    disabled?: boolean;
    /** Max visible rows before the list scrolls. */
    maxRows?: number;
  }>(),
  { multi: false, placeholder: "", label: "", emptyText: "", disabled: false, maxRows: 7 },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string | string[]): void;
  (e: "change", value: string | string[]): void;
}>();

const open = ref(false);
const active = ref(0);
const dropUp = ref(false);
const typed = ref("");
let typedTimer: number | undefined;
const root = ref<HTMLElement | null>(null);
const listEl = ref<HTMLElement | null>(null);
const trigger = ref<HTMLButtonElement | null>(null);
const listId = `fancy-${Math.random().toString(36).slice(2, 8)}`;

const selected = computed<string[]>(() =>
  Array.isArray(props.modelValue) ? props.modelValue : props.modelValue ? [props.modelValue] : [],
);
const selectedSet = computed(() => new Set(selected.value));
const byValue = computed(() => new Map(props.options.map((o) => [o.value, o])));
const summary = computed(() => {
  const picked = selected.value.map((v) => byValue.value.get(v)?.label ?? v);
  if (!picked.length) return props.emptyText;
  return picked.length > 2 ? picked.slice(0, 2).join(" · ") + ` +${picked.length - 2}` : picked.join(" · ");
});
const badge = computed(() => {
  const first = selected.value[0];
  const o = first !== undefined ? byValue.value.get(first) : undefined;
  if (o) return { text: o.badge ?? o.label.slice(0, 2), color: o.color ?? "var(--accent)" };
  return { text: "＋", color: "var(--accent)" };
});
const ROW = 46;
const scrolls = computed(() => props.options.length > props.maxRows);
const listHeight = computed(() => Math.min(props.options.length, props.maxRows) * ROW + 12);

const focused = computed(() => props.options[active.value]);
const showCheck = (v: string) => selectedSet.value.has(v);

function isFocused(v: string) {
  return focused.value?.value === v;
}

function toggle() {
  if (open.value) close(true);
  else openList();
}
function openList() {
  if (props.disabled) return;
  // Flip upwards when there is not enough room below for the list.
  const rect = trigger.value?.getBoundingClientRect();
  if (rect) dropUp.value = window.innerHeight - rect.bottom < listHeight.value + 24 && rect.top > listHeight.value + 24;
  open.value = true;
  const first = props.options.findIndex((o) => selectedSet.value.has(o.value));
  active.value = first >= 0 ? first : 0;
  nextTick(() => {
    listEl.value?.focus({ preventScroll: true });
    scrollActiveIntoView();
  });
}
function close(refocus: boolean) {
  open.value = false;
  if (refocus) trigger.value?.focus({ preventScroll: true });
}
function scrollActiveIntoView() {
  const el = listEl.value;
  if (!el) return;
  highlightOffset.value = el.scrollTop;
  const top = active.value * ROW + 6;
  if (top < el.scrollTop) el.scrollTop = top;
  else if (top + ROW > el.scrollTop + el.clientHeight) el.scrollTop = top + ROW - el.clientHeight;
  highlightOffset.value = el.scrollTop;
}
const highlightOffset = ref(0);
function onListScroll() {
  highlightOffset.value = listEl.value?.scrollTop ?? 0;
}
function pick(v: string) {
  if (props.multi) {
    const s = new Set(selected.value);
    if (s.has(v)) s.delete(v);
    else s.add(v);
    emit("update:modelValue", Array.from(s));
    emit("change", Array.from(s));
    return;
  }
  emit("update:modelValue", v);
  emit("change", v);
  close(true);
}
function onTriggerKey(e: KeyboardEvent) {
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    openList();
  } else if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    toggle();
  }
}
function onListKey(e: KeyboardEvent) {
  if (e.key === "ArrowDown") {
    e.preventDefault();
    active.value = Math.min(props.options.length - 1, active.value + 1);
    scrollActiveIntoView();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    active.value = Math.max(0, active.value - 1);
    scrollActiveIntoView();
  } else if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    const o = props.options[active.value];
    if (o) pick(o.value);
  } else if (e.key === "Escape") {
    e.preventDefault();
    close(true);
  } else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey) {
    // Type-ahead.
    typed.value += e.key.toLowerCase();
    window.clearTimeout(typedTimer);
    typedTimer = window.setTimeout(() => (typed.value = ""), 600);
    const i = props.options.findIndex((o) => o.label.toLowerCase().startsWith(typed.value));
    if (i >= 0) {
      active.value = i;
      scrollActiveIntoView();
    }
  }
}
function onPointer(e: PointerEvent) {
  if (!open.value) return;
  if (root.value?.contains(e.target as Node)) return;
  close(false);
}
watch(open, (v) => {
  if (v) document.addEventListener("pointerdown", onPointer, true);
  else document.removeEventListener("pointerdown", onPointer, true);
});
onMounted(() => document.addEventListener("pointerdown", onPointer, true));
onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onPointer, true);
  window.clearTimeout(typedTimer);
});
</script>

<template>
  <div ref="root" class="fancy" :class="{ 'is-open': open, 'is-multi': multi }">
    <span v-if="label" class="fancy-label">{{ label }}</span>
    <button
      ref="trigger"
      type="button"
      class="fancy-btn"
      :disabled="disabled"
      aria-haspopup="listbox"
      :aria-expanded="open"
      :aria-controls="listId"
      @click="toggle"
      @keydown="onTriggerKey"
    >
      <span class="fancy-badge" :style="{ background: badge.color }" aria-hidden="true">{{ badge.text }}</span>
      <span class="fancy-v">
        <b>{{ summary }}</b>
        <small v-if="multi && selected.length">{{ selected.length }} / {{ options.length }}</small>
        <small v-else-if="!selected.length">{{ placeholder }}</small>
      </span>
      <svg class="fancy-car" viewBox="0 0 18 18" aria-hidden="true"><path d="M4.5 7l4.5 4.5L13.5 7" /></svg>
    </button>
    <ul
      v-show="open"
      :id="listId"
      ref="listEl"
      class="fancy-list"
      :class="{ 'is-open': open, 'drop-up': dropUp }"
      role="listbox"
      :aria-multiselectable="multi"
      tabindex="-1"
      :style="{ maxHeight: listHeight + 'px' }"
      @keydown="onListKey"
      @scroll.passive="onListScroll"
    >
      <li
        class="fancy-hl"
        :style="{ transform: `translateY(${active * ROW - highlightOffset}px)` }"
        aria-hidden="true"
      />
      <li
        v-for="(o, i) in options"
        :key="o.value"
        class="fancy-o"
        :class="{ 'is-focused': isFocused(o.value), 'is-selected': showCheck(o.value) }"
        role="option"
        :aria-selected="showCheck(o.value)"
        @pointermove="active = i"
        @click.stop="pick(o.value)"
      >
        <span class="fancy-badge sm" :style="{ background: o.color ?? 'var(--accent)' }" aria-hidden="true">{{ o.badge ?? o.label.slice(0, 2) }}</span>
        <span class="fancy-o-label">{{ o.label }}</span>
        <small v-if="o.hint">{{ o.hint }}</small>
        <svg class="fancy-ck" viewBox="0 0 18 18" aria-hidden="true"><path d="M4 9.5l3.5 3.5L14 6" /></svg>
      </li>
      <li v-if="!options.length" class="fancy-empty">{{ placeholder }}</li>
    </ul>
  </div>
</template>

<style scoped>
.fancy {
  position: relative;
  display: grid;
  gap: 6px;
}
.fancy-label {
  margin: 0 2px;
  font-size: 12px;
  font-weight: 700;
  color: var(--muted);
}
.fancy-btn {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  height: 52px;
  padding: 0 14px;
  border: 0;
  border-radius: 16px;
  background: var(--soft);
  color: var(--ink);
  text-align: left;
  cursor: pointer;
  box-shadow: inset 0 0 0 1.5px transparent;
  transition: box-shadow 0.25s cubic-bezier(0.2, 0.8, 0.2, 1), background-color 0.25s;
}
.fancy-btn:hover:not(:disabled) {
  box-shadow: inset 0 0 0 1.5px var(--line);
}
.fancy.is-open .fancy-btn,
.fancy-btn:focus-visible {
  outline: 0;
  background: var(--paper);
  box-shadow: inset 0 0 0 2px var(--accent), 0 0 0 5px color-mix(in srgb, var(--accent) 14%, transparent);
}
.fancy-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.fancy-badge {
  width: 30px;
  height: 30px;
  flex: none;
  display: grid;
  place-items: center;
  border-radius: 9px;
  font-size: 10.5px;
  font-weight: 800;
  letter-spacing: 0.02em;
  color: #fff;
}
.fancy-badge.sm {
  width: 26px;
  height: 26px;
  border-radius: 8px;
  font-size: 9.5px;
}
.fancy-v {
  flex: 1;
  min-width: 0;
}
.fancy-v b {
  display: block;
  font-size: 14.5px;
  font-weight: 650;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.fancy-v small {
  display: block;
  font-size: 11.5px;
  color: var(--muted);
}
.fancy-car {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 2.2;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: transform 0.45s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy.is-open .fancy-car {
  transform: rotate(180deg);
}
.fancy-list {
  position: absolute;
  z-index: 50;
  left: 0;
  right: 0;
  top: calc(100% + 8px);
  margin: 0;
  padding: 6px;
  list-style: none;
  border-radius: 18px;
  background: var(--paper);
  box-shadow: 0 0 0 1px var(--line), 0 28px 56px -24px rgba(7, 20, 41, 0.35);
  overflow: auto;
  overflow-x: hidden;
  transform-origin: 50% 0;
  outline: none;
  opacity: 0;
  transform: translateY(-6px) scaleY(0.92);
  visibility: hidden;
  transition: opacity 0.2s cubic-bezier(0.2, 0.8, 0.2, 1), transform 0.45s cubic-bezier(0.34, 1.45, 0.64, 1), visibility 0s 0.45s;
}
.fancy-list.is-open {
  opacity: 1;
  transform: none;
  visibility: visible;
  transition: opacity 0.2s cubic-bezier(0.2, 0.8, 0.2, 1), transform 0.45s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-list.drop-up {
  top: auto;
  bottom: calc(100% + 8px);
  transform-origin: 50% 100%;
  transform: translateY(6px) scaleY(0.92);
}
.fancy-list.drop-up.is-open {
  transform: none;
}
.fancy-hl {
  position: absolute;
  left: 6px;
  right: 6px;
  height: 40px;
  top: 6px;
  pointer-events: none;
  border-radius: 12px;
  background: var(--soft);
  transition: transform 0.35s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-o {
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  height: 46px;
  padding: 0 10px;
  border-radius: 12px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 600;
  user-select: none;
}
.fancy-o-label {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.fancy-o small {
  font-size: 11.5px;
  font-weight: 500;
  color: var(--muted);
}
.fancy-ck {
  flex: none;
  width: 18px;
  height: 18px;
  fill: none;
  stroke: var(--accent);
  stroke-width: 2.6;
  stroke-linecap: round;
  stroke-linejoin: round;
  opacity: 0;
  transform: scale(0.4);
  transition: opacity 0.2s, transform 0.4s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-o.is-selected .fancy-ck {
  opacity: 1;
  transform: none;
}
.fancy-empty {
  padding: 14px 12px;
  font-size: 12px;
  color: var(--muted);
}
@media (prefers-reduced-motion: reduce) {
  .fancy-list,
  .fancy-hl,
  .fancy-car,
  .fancy-ck,
  .fancy-btn {
    transition-duration: 0.001ms !important;
  }
}
</style>
