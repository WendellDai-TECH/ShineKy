<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only
//
// Compact pill dropdown, modelled on Lucian UX/UI Prompt #448 (MIT,
// Seokwoooo): globe icon that spins on change, label that slides up with a
// blur, list that springs out of the trigger with staggered options.
// Single and multi select share the same API.

import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";

export interface FancyOption {
  value: string;
  label: string;
  /** Short code shown on the right of the option (e.g. "EN"). */
  badge?: string;
  /** Secondary line (unused in the pill layout; kept for API compatibility). */
  hint?: string;
  /** Unused; kept so callers compiled against #031 keep working. */
  color?: string;
}

const props = withDefaults(
  defineProps<{
    options: FancyOption[];
    modelValue: string | string[];
    multi?: boolean;
    placeholder?: string;
    label?: string;
    emptyText?: string;
    disabled?: boolean;
    maxRows?: number;
    /** Stretch the trigger to the full width of its column. */
    block?: boolean;
  }>(),
  { multi: false, placeholder: "", label: "", emptyText: "", disabled: false, maxRows: 7, block: false },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string | string[]): void;
  (e: "change", value: string | string[]): void;
}>();

const open = ref(false);
const active = ref(0);
const spin = ref(false);
/** Fixed-position list rect (teleported to body so no ancestor can clip it). */
const listPos = ref<{ left: number; top: number; bottom: number; width: number; up: boolean } | null>(null);
const viewportH = ref(typeof window === "undefined" ? 0 : window.innerHeight);
const typed = ref("");
let typedTimer: number | undefined;
const wrap = ref<HTMLElement | null>(null);
const trigger = ref<HTMLButtonElement | null>(null);
const listEl = ref<HTMLElement | null>(null);
const labelBox = ref<HTMLElement | null>(null);
const listId = `fancy-${Math.random().toString(36).slice(2, 8)}`;
const ROW = 38;

const selected = computed<string[]>(() =>
  Array.isArray(props.modelValue) ? props.modelValue : props.modelValue ? [props.modelValue] : [],
);
const selectedSet = computed(() => new Set(selected.value));
const byValue = computed(() => new Map(props.options.map((o) => [o.value, o])));
const summary = computed(() => {
  const picked = selected.value.map((v) => byValue.value.get(v)?.label ?? v);
  if (!picked.length) return props.emptyText || props.placeholder;
  return picked.length > 2 ? `${picked[0]} +${picked.length - 1}` : picked.join(" · ");
});
const listMaxH = ref(0);

/** Stacked label spans: the outgoing one slides up & blurs, the new one rises in. */
const labelPair = ref<{ key: number; text: string }[]>([]);
let labelSeq = 0;
watch(
  summary,
  (text, old) => {
    const animating = old !== undefined && old !== text;
    const prev = labelPair.value[labelPair.value.length - 1];
    labelPair.value = animating && prev ? [prev, { key: ++labelSeq, text }] : [{ key: ++labelSeq, text }];
    if (animating) {
      spin.value = false;
      requestAnimationFrame(() => (spin.value = true));
      const stale = prev!.key;
      window.setTimeout(() => {
        labelPair.value = labelPair.value.filter((p) => p.key !== stale);
        fit();
      }, 420);
    }
    fit();
  },
  { immediate: true },
);

/** The trigger hugs its label: measure so the width can animate between values. */
function fit() {
  const box = labelBox.value;
  if (!box) return;
  if (props.block) {
    box.style.width = "";
    return;
  }
  const cur = box.querySelector<HTMLElement>("span:not(.is-out)");
  box.style.width = cur ? `${cur.offsetWidth}px` : "";
}

function toggle() {
  open.value ? close(true) : openList();
}
function openList() {
  if (props.disabled) return;
  const rect = trigger.value?.getBoundingClientRect();
  if (rect) {
    const wanted = Math.min(props.options.length, props.maxRows) * ROW + 12;
    viewportH.value = window.innerHeight;
    const roomBelow = viewportH.value - rect.bottom - 24;
    const roomAbove = rect.top - 24;
    const up = roomBelow < wanted && roomAbove > roomBelow;
    // Fit inside the window: never taller than the room on the chosen side.
    listMaxH.value = Math.max(ROW + 12, Math.min(wanted, up ? roomAbove : roomBelow));
    const wrapRect = wrap.value?.getBoundingClientRect();
    const width = props.block ? rect.width : Math.max(rect.width, wrapRect?.width ?? 0, 160);
    listPos.value = {
      left: rect.left,
      top: up ? rect.top - 8 : rect.bottom + 8,
      bottom: up ? viewportH.value - rect.top + 8 : 0,
      width,
      up,
    };
  }
  const first = props.options.findIndex((o) => selectedSet.value.has(o.value));
  active.value = first >= 0 ? first : 0;
  open.value = true;
  reposition();
  nextTick(() => {
    fit();
    listEl.value?.focus({ preventScroll: true });
    scrollActiveIntoView();
  });
}
function reposition() {
  const rect = trigger.value?.getBoundingClientRect();
  const p = listPos.value;
  if (!rect || !p) return;
  viewportH.value = window.innerHeight;
  listPos.value = {
    ...p,
    left: rect.left,
    top: p.up ? rect.top - 8 : rect.bottom + 8,
    bottom: p.up ? viewportH.value - rect.top + 8 : 0,
  };
}
function close(refocus: boolean) {
  open.value = false;
  listPos.value = null;
  if (refocus) trigger.value?.focus({ preventScroll: true });
}
function scrollActiveIntoView() {
  const el = listEl.value;
  if (!el) return;
  const top = active.value * ROW + 6;
  if (top < el.scrollTop) el.scrollTop = top;
  else if (top + ROW > el.scrollTop + el.clientHeight) el.scrollTop = top + ROW - el.clientHeight;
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
  const n = props.options.length;
  if (e.key === "ArrowDown") { e.preventDefault(); active.value = (active.value + 1) % n; scrollActiveIntoView(); }
  else if (e.key === "ArrowUp") { e.preventDefault(); active.value = (active.value - 1 + n) % n; scrollActiveIntoView(); }
  else if (e.key === "Home") { e.preventDefault(); active.value = 0; scrollActiveIntoView(); }
  else if (e.key === "End") { e.preventDefault(); active.value = n - 1; scrollActiveIntoView(); }
  else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); const o = props.options[active.value]; if (o) pick(o.value); }
  else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(true); }
  else if (e.key === "Tab") close(false);
  else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey) {
    typed.value += e.key.toLowerCase();
    window.clearTimeout(typedTimer);
    typedTimer = window.setTimeout(() => (typed.value = ""), 600);
    const i = props.options.findIndex((o) => o.label.toLowerCase().startsWith(typed.value));
    if (i >= 0) { active.value = i; scrollActiveIntoView(); }
  }
}
function onOutside(e: PointerEvent) {
  const t = e.target as Node;
  if (open.value && !wrap.value?.contains(t) && !listEl.value?.contains(t)) close(false);
}
watch(open, (v) => {
  if (v) document.addEventListener("pointerdown", onOutside, true);
  else document.removeEventListener("pointerdown", onOutside, true);
});
watch(listPos, (p) => {
  if (p) window.addEventListener("resize", reposition);
  else window.removeEventListener("resize", reposition);
});
onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onOutside, true);
  window.removeEventListener("resize", reposition);
  window.clearTimeout(typedTimer);
});
</script>

<template>
  <div class="fancy" :class="{ 'is-open': open, 'is-multi': multi, 'is-block': block }">
    <span v-if="label" class="fancy-label">{{ label }}</span>
    <div ref="wrap" class="fancy-w">
      <button
        ref="trigger"
        type="button"
        class="fancy-b"
        :disabled="disabled"
        aria-haspopup="listbox"
        :aria-expanded="open"
        :aria-controls="listId"
        @click="toggle"
        @keydown="onTriggerKey"
      >
        <span class="fancy-g" :class="{ 'is-spin': spin }" aria-hidden="true">
          <svg viewBox="0 0 22 22">
            <defs>
              <clipPath :id="listId + 'c'"><circle cx="11" cy="11" r="8.6" /></clipPath>
            </defs>
            <circle cx="11" cy="11" r="8.6" />
            <g :clip-path="`url(#${listId}c)`">
              <g class="mer">
                <path d="M-13 2.4c-4.2 2.6-4.2 14.6 0 17.2M-13 2.4c4.2 2.6 4.2 14.6 0 17.2M-5 2.4c-4.2 2.6-4.2 14.6 0 17.2M-5 2.4c4.2 2.6 4.2 14.6 0 17.2M3 2.4c-4.2 2.6-4.2 14.6 0 17.2M3 2.4c4.2 2.6 4.2 14.6 0 17.2M11 2.4c-4.2 2.6-4.2 14.6 0 17.2M11 2.4c4.2 2.6 4.2 14.6 0 17.2M19 2.4c-4.2 2.6-4.2 14.6 0 17.2M19 2.4c4.2 2.6 4.2 14.6 0 17.2M27 2.4c-4.2 2.6-4.2 14.6 0 17.2M27 2.4c4.2 2.6 4.2 14.6 0 17.2" />
              </g>
              <path d="M2.6 8.2h16.8M2.6 13.8h16.8" />
            </g>
          </svg>
        </span>
        <span ref="labelBox" class="fancy-lb">
          <span
            v-for="(p, i) in labelPair"
            :key="p.key"
            :class="{ 'is-out': labelPair.length > 1 && i === 0, 'is-in': labelPair.length > 1 && i === 1 }"
          >{{ p.text }}</span>
        </span>
        <svg class="fancy-cv" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.6 6 7.6l3-3" /></svg>
      </button>
    </div>
    <Teleport to="body">
      <ul
        v-if="open && listPos"
        :id="listId"
        ref="listEl"
        class="fancy-p"
        :class="{ 'is-open': open, 'drop-up': listPos.up }"
        role="listbox"
        :aria-multiselectable="multi"
        :aria-activedescendant="options[active] ? listId + 'o' + active : undefined"
        tabindex="-1"
        :style="{ maxHeight: listMaxH + 'px', left: listPos.left + 'px', top: listPos.up ? 'auto' : listPos.top + 'px', bottom: listPos.up ? listPos.bottom + 'px' : 'auto', width: listPos.width + 'px' }"
        @keydown="onListKey"
      >
        <li
          v-for="(o, i) in options"
          :id="listId + 'o' + i"
          :key="o.value"
          class="fancy-o"
          :class="{ 'is-act': i === active }"
          role="option"
          :aria-selected="selectedSet.has(o.value)"
          :style="{ '--i': i }"
          @pointerenter="active = i"
          @click.stop="pick(o.value)"
        >
          <span>{{ o.label }}</span>
          <em v-if="o.badge">{{ o.badge }}</em>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-6.5" /></svg>
        </li>
        <li v-if="!options.length" class="fancy-empty">{{ emptyText || placeholder }}</li>
      </ul>
    </Teleport>
    <span class="fancy-live" role="status">{{ summary }}</span>
  </div>
</template>

<style scoped>
.fancy {
  position: relative;
  display: grid;
  gap: 6px;
  justify-items: start;
  min-width: 0;
}
.fancy-label {
  margin: 0 2px;
  font-size: 12px;
  font-weight: 700;
  color: var(--muted);
}
.fancy-w {
  position: relative;
  max-width: 100%;
}
.fancy-b {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 44px;
  max-width: 100%;
  padding: 0 12px 0 10px;
  border: 0;
  border-radius: 22px;
  background: var(--paper);
  color: var(--ink);
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  box-shadow: inset 0 0 0 1px var(--line), 0 6px 16px -10px rgba(7, 20, 41, 0.3);
  transition: box-shadow 0.2s, transform 0.4s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-b:hover:not(:disabled) {
  box-shadow: inset 0 0 0 1px var(--muted), 0 8px 18px -10px rgba(7, 20, 41, 0.3);
}
.fancy-b:active:not(:disabled) {
  transform: scale(0.96);
}
.fancy-b:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}
.fancy-b:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.fancy-g {
  width: 22px;
  height: 22px;
  flex: none;
  color: var(--accent);
}
.fancy-g svg {
  width: 22px;
  height: 22px;
  overflow: visible;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.6;
  stroke-linecap: round;
}
.fancy-g .mer {
  transform: translateX(0);
}
.fancy-g.is-spin .mer {
  animation: fancy-roll 0.9s cubic-bezier(0.3, 0.7, 0.2, 1);
}
.fancy-g.is-spin svg {
  animation: fancy-tilt 0.9s cubic-bezier(0.34, 1.45, 0.64, 1);
}
@keyframes fancy-roll {
  from { transform: translateX(-16px); }
}
@keyframes fancy-tilt {
  30% { transform: rotate(-24deg) scale(1.12); }
}
.fancy-lb {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  overflow: hidden;
  transition: width 0.45s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-lb > span {
  grid-area: 1 / 1;
  justify-self: start;
  width: max-content;
  max-width: 100%;
  white-space: nowrap;
  transition: opacity 0.2s, transform 0.4s cubic-bezier(0.34, 1.45, 0.64, 1), filter 0.2s;
}
.fancy-lb > span.is-out {
  opacity: 0;
  transform: translateY(-10px);
  filter: blur(2px);
}
.fancy-lb > span.is-in {
  animation: fancy-in 0.45s cubic-bezier(0.34, 1.45, 0.64, 1);
}
@keyframes fancy-in {
  from { opacity: 0; transform: translateY(10px); filter: blur(2px); }
}
.fancy-cv {
  width: 12px;
  height: 12px;
  flex: none;
  fill: none;
  stroke: var(--muted);
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: transform 0.4s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-b[aria-expanded="true"] .fancy-cv {
  transform: rotate(180deg);
}
.fancy-p {
  position: fixed;
  /* Above every sheet/backdrop in the app so a picker inside a dialog works. */
  z-index: 100;
  margin: 0;
  padding: 6px;
  list-style: none;
  border-radius: 16px;
  background: var(--paper);
  box-shadow: inset 0 0 0 1px var(--line), 0 22px 44px -18px rgba(7, 20, 41, 0.35), 0 4px 12px -6px rgba(7, 20, 41, 0.2);
  transform-origin: 50% -32px;
  transform: scale(0.3) translateY(-8px);
  opacity: 0;
  visibility: hidden;
  outline: none;
  overflow: auto;
  overflow-x: hidden;
  transition: transform 0.25s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.18s, visibility 0s 0.25s;
}
.fancy-p.is-open {
  transform: none;
  opacity: 1;
  visibility: visible;
  transition: transform 0.55s cubic-bezier(0.34, 1.45, 0.64, 1), opacity 0.15s, visibility 0s;
}
.fancy-p.drop-up {
  transform-origin: 50% calc(100% + 32px);
}
.fancy-o {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 38px;
  padding: 0 10px;
  border-radius: 10px;
  font-size: 14px;
  color: var(--ink);
  cursor: pointer;
  user-select: none;
  opacity: 0;
  transform: translateY(-6px);
  transition: background 0.15s, opacity 0.15s, transform 0.35s cubic-bezier(0.34, 1.45, 0.64, 1);
}
/* The list is teleported to <body>, so scope the open state on the list itself. */
.fancy-p.is-open .fancy-o {
  opacity: 1;
  transform: none;
  transition-delay: 0s, calc(60ms + var(--i) * 30ms), calc(60ms + var(--i) * 30ms);
}
.fancy-o:hover,
.fancy-o.is-act {
  background: var(--soft);
}
.fancy-o > span {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.fancy-o em {
  font-style: normal;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--muted);
}
.fancy-o svg {
  width: 16px;
  height: 16px;
  flex: none;
  fill: none;
  stroke: var(--accent);
  stroke-width: 2.2;
  stroke-linecap: round;
  stroke-linejoin: round;
  opacity: 0;
  transform: scale(0.4);
  transition: opacity 0.2s, transform 0.35s cubic-bezier(0.34, 1.45, 0.64, 1);
}
.fancy-o[aria-selected="true"] {
  font-weight: 600;
}
.fancy-o[aria-selected="true"] svg {
  opacity: 1;
  transform: none;
}
.fancy-empty {
  padding: 12px;
  font-size: 12px;
  color: var(--muted);
}
.fancy-live {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
}
/* Full-width variant: trigger and list span the column. */
.fancy.is-block,
.fancy.is-block .fancy-w,
.fancy.is-block .fancy-b,
.fancy.is-block .fancy-lb {
  width: 100%;
}
.fancy.is-block .fancy-lb {
  justify-items: start;
}
@media (prefers-reduced-motion: reduce) {
  .fancy-b,
  .fancy-lb,
  .fancy-lb > span,
  .fancy-cv,
  .fancy-p,
  .fancy-o,
  .fancy-o svg {
    transition-duration: 0.001ms !important;
    animation-duration: 0.001ms !important;
  }
}
</style>
