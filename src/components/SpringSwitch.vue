<!-- Lucian UX/UI Prompt #013 · MIT License (c) 2026 Seokwoooo · https://lucianlabs.dev/uxui-prompt/#013 -->
<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { onUnmounted, ref, watch } from "vue";

const props = defineProps<{
  checked: boolean;
  onLabel?: string;
  offLabel?: string;
  ariaLabel?: string;
}>();

const emit = defineEmits<{
  (e: "toggle", next: boolean): void;
}>();

const swRef = ref<HTMLButtonElement | null>(null);
const knobRef = ref<HTMLSpanElement | null>(null);
const stretching = ref(false);
const dragging = ref(false);

let stretchTimer = 0;
let skipClick = false;
let dragState: { x: number; moved: boolean; start: number } | null = null;

const OFF_LEFT = 3;
const ON_LEFT = 29;
const MID_LEFT = 16;
const KNOB_BASE = 24;

function prefersReducedMotion(): boolean {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function triggerStretch() {
  if (prefersReducedMotion()) return;
  stretching.value = true;
  window.clearTimeout(stretchTimer);
  stretchTimer = window.setTimeout(() => {
    stretching.value = false;
  }, 170);
}

watch(
  () => props.checked,
  () => {
    triggerStretch();
  },
);

function commit(next: boolean) {
  if (next === props.checked) return;
  triggerStretch();
  emit("toggle", next);
}

function onPointerDown(e: PointerEvent) {
  if (e.button !== 0 || !swRef.value) return;
  dragState = {
    x: e.clientX,
    moved: false,
    start: props.checked ? ON_LEFT : OFF_LEFT,
  };
  try {
    swRef.value.setPointerCapture(e.pointerId);
  } catch {
    // Ignore synthetic pointer events without an active pointer ID.
  }
}

function onPointerMove(e: PointerEvent) {
  if (!dragState || !swRef.value || !knobRef.value) return;
  const scale = swRef.value.getBoundingClientRect().width / swRef.value.offsetWidth || 1;
  const dx = (e.clientX - dragState.x) / scale;
  if (Math.abs(dx) > 4) dragState.moved = true;
  if (!dragState.moved) return;
  dragging.value = true;
  const x = Math.max(OFF_LEFT, Math.min(ON_LEFT, dragState.start + dx));
  knobRef.value.style.left = `${x}px`;
  knobRef.value.style.width = `${KNOB_BASE + Math.min(8, Math.abs(dx) * 0.25)}px`;
}

function onPointerEnd() {
  if (!dragState) return;
  const d = dragState;
  dragState = null;
  dragging.value = false;
  const knob = knobRef.value;
  const curLeft = knob
    ? parseFloat(knob.style.left || String(props.checked ? ON_LEFT : OFF_LEFT))
    : props.checked
      ? ON_LEFT
      : OFF_LEFT;
  if (knob) {
    knob.style.left = "";
    knob.style.width = "";
  }
  if (d.moved) {
    skipClick = true;
    commit(curLeft > MID_LEFT);
  }
}

function onClick() {
  if (skipClick) {
    skipClick = false;
    return;
  }
  commit(!props.checked);
}

onUnmounted(() => {
  window.clearTimeout(stretchTimer);
});
</script>

<template>
  <span
    class="u013"
    :class="{
      'is-on': checked,
      'is-stretch': stretching,
      'is-drag': dragging,
    }"
  >
    <span v-if="onLabel || offLabel" class="u013-sub" aria-hidden="true">
      <span>{{ offLabel }}</span>
      <span>{{ onLabel }}</span>
    </span>
    <button
      ref="swRef"
      class="u013-sw"
      type="button"
      role="switch"
      :aria-checked="checked"
      :aria-label="ariaLabel"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerEnd"
      @pointercancel="onPointerEnd"
      @click="onClick"
    >
      <span ref="knobRef" class="u013-knob" aria-hidden="true">
        <svg viewBox="0 0 24 24">
          <path class="u013-x" d="M7.5 7.5l9 9M16.5 7.5l-9 9" />
          <path class="u013-v" d="M5.5 12.5l4.5 4.5 8.5-9" />
        </svg>
      </span>
    </button>
  </span>
</template>
