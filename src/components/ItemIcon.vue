<script setup lang="ts">
// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed } from "vue";
import {
  Binary, FileCode, FileDigit, FileJson, Link, Unlink, Code, CodeXml, Braces, Hexagon,
  Languages, Radio, Minus, CaseUpper, CaseLower, ArrowLeftRight, LetterText,
  Regex, Hash, Type, Pilcrow, AlignLeft, Wand2, Scissors, ClipboardPaste,
} from "lucide-vue-next";

/**
 * Only the icons that tool manifests may reference are registered here, so the
 * bundle does not pull in the whole Lucide set. Add a name when a package
 * needs a new one.
 */
const LUCIDE_ICONS: Record<string, unknown> = {
  binary: Binary,
  "file-code": FileCode,
  "file-digit": FileDigit,
  "file-json": FileJson,
  link: Link,
  unlink: Unlink,
  code: Code,
  "code-xml": CodeXml,
  braces: Braces,
  hexagon: Hexagon,
  languages: Languages,
  radio: Radio,
  dash: Minus,
  "case-upper": CaseUpper,
  "case-lower": CaseLower,
  "arrow-left-right": ArrowLeftRight,
  "letter-text": LetterText,
  regex: Regex,
  hash: Hash,
  type: Type,
  pilcrow: Pilcrow,
  "align-left": AlignLeft,
  "wand-2": Wand2,
  scissors: Scissors,
  "clipboard-paste": ClipboardPaste,
};

/**
 * Renders an item icon. `icon` may be a data URL, a package asset URL, or the
 * `lucide:<name>` form used by tool manifests, in which case the matching
 * Lucide component is drawn so it inherits the current colour.
 */
const props = defineProps<{ icon?: string | null; alt?: string }>();

const LUCIDE_PREFIX = "lucide:";

const lucideComponent = computed(() => {
  const value = props.icon?.trim();
  if (!value?.startsWith(LUCIDE_PREFIX)) return null;
  return LUCIDE_ICONS[value.slice(LUCIDE_PREFIX.length)] ?? null;
});

const isSvg = computed(() => {
  const value = props.icon ?? "";
  return value.startsWith("data:image/svg+xml") || value.endsWith(".svg");
});
</script>

<template>
  <component
    :is="lucideComponent"
    v-if="lucideComponent"
    class="item-icon lucide-icon"
    aria-hidden="true"
  />
  <img
    v-else-if="icon"
    class="item-icon"
    :class="{ 'is-svg': isSvg }"
    :src="icon"
    :alt="alt ?? ''"
    draggable="false"
  />
</template>

<style scoped>
.item-icon {
  display: block;
  width: var(--item-icon-size, 100%);
  height: var(--item-icon-size, 100%);
  object-fit: contain;
}
.item-icon.is-svg {
  object-fit: cover;
}
.lucide-icon {
  width: var(--item-icon-lucide, 58%);
  height: var(--item-icon-lucide, 58%);
  color: var(--accent);
  stroke-width: 1.7;
}
</style>
