// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

import { computed, ref } from "vue";
import type { UiLanguage } from "./types";
import { ZH } from "./locales/zh";
import { EN } from "./locales/en";
import { JA } from "./locales/ja";
import { KO } from "./locales/ko";
import { DE } from "./locales/de";
import { ES } from "./locales/es";
import { FR } from "./locales/fr";

export type { UiLanguage } from "./types";

export interface LanguageOption {
  code: UiLanguage;
  label: string;
}

export const LANGUAGE_OPTIONS: LanguageOption[] = [
  { code: "zh", label: "简体中文" },
  { code: "en", label: "English" },
  { code: "ja", label: "日本語" },
  { code: "ko", label: "한국어" },
  { code: "de", label: "Deutsch" },
  { code: "es", label: "Español" },
  { code: "fr", label: "Français" },
];

export type MessageKey = keyof typeof ZH;
export type MessageTable = Record<MessageKey, string>;

export const messages: Record<UiLanguage, MessageTable> = {
  zh: ZH,
  en: EN,
  ja: JA,
  ko: KO,
  de: DE,
  es: ES,
  fr: FR,
};

export const LANGUAGE_CODES = Object.keys(messages) as UiLanguage[];

export function isUiLanguage(value: string | null | undefined): value is UiLanguage {
  return !!value && LANGUAGE_CODES.includes(value as UiLanguage);
}

export const uiLanguage = ref<UiLanguage>("zh");

/** zh is the source language and the final fallback for every missing key. */
export const t = computed<Readonly<Record<string, string>>>(() => {
  const table = messages[uiLanguage.value];
  return new Proxy(table, {
    get(target, key: string | symbol) {
      if (typeof key !== "string") return undefined;
      const record = target as unknown as Record<string, string>;
      const fallback = ZH as unknown as Record<string, string>;
      return record[key] ?? fallback[key] ?? key;
    },
  });
});

export function setUiLanguage(lang: UiLanguage): void {
  uiLanguage.value = lang;
  document.documentElement.lang = lang;
}

/** {name} style interpolation for user data such as project or category names. */
export function formatMessage(template: string, params: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) =>
    Object.prototype.hasOwnProperty.call(params, key) ? String(params[key]) : match,
  );
}

/**
 * Translate only built-in category identifiers. User-created category names are
 * user data and must always be displayed exactly as typed.
 */
const BUILTIN_CATEGORY_KEYS: Record<string, MessageKey> = {
  常用收藏: "category_favorites",
  常用办公: "category_office",
  开发工具: "category_development",
  设计创作: "category_design",
  影音娱乐: "category_media",
  文件目录: "category_folders",
  最近使用: "category_recent",
};

export function translateCategory(name: string): string {
  const key = BUILTIN_CATEGORY_KEYS[name];
  return key ? t.value[key] : name;
}

/** Map a translated built-in category label back to its stable stored identifier. */
export function resolveCategoryLabel(label: string): string {
  if (BUILTIN_CATEGORY_KEYS[label]) return label;
  const entry = Object.entries(BUILTIN_CATEGORY_KEYS).find(
    ([, key]) => t.value[key] === label,
  );
  return entry ? entry[0] : label;
}

/** Detect system language on first run; fall back to English for unknown locales. */
export function detectSystemLanguage(): UiLanguage {
  const tag = (navigator.language || "zh").toLowerCase();
  if (tag.startsWith("zh")) return "zh";
  if (tag.startsWith("en")) return "en";
  if (tag.startsWith("ja")) return "ja";
  if (tag.startsWith("ko")) return "ko";
  if (tag.startsWith("de")) return "de";
  if (tag.startsWith("es")) return "es";
  if (tag.startsWith("fr")) return "fr";
  return "en";
}
