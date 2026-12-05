import React, { createContext, useContext, useMemo } from "react";
import zhTW from "./locales/zh-TW.json";
import zhCN from "./locales/zh-CN.json";
import en from "./locales/en.json";
import ja from "./locales/ja.json";
import ko from "./locales/ko.json";
import es from "./locales/es.json";
import fr from "./locales/fr.json";
import { LOCALE_PRESETS, type LocalePresets } from "./presets";

export type LocaleCode = "en" | "zh-TW" | "zh-CN" | "ja" | "ko" | "es" | "fr";

export const SUPPORTED_LOCALES: { code: LocaleCode; label: string }[] = [
  { code: "en", label: "English" },
  { code: "zh-TW", label: "繁體中文" },
  { code: "zh-CN", label: "简体中文" },
  { code: "ja", label: "日本語" },
  { code: "ko", label: "한국어" },
  { code: "es", label: "Español" },
  { code: "fr", label: "Français" },
];

const DICTIONARIES: Record<LocaleCode, Record<string, string>> = {
  en,
  "zh-TW": zhTW,
  "zh-CN": zhCN,
  ja,
  ko,
  es,
  fr,
};

interface I18nContextValue {
  locale: LocaleCode;
  t: (key: string, params?: Record<string, string | number>) => string;
  presets: LocalePresets;
}

const I18nContext = createContext<I18nContextValue>({
  locale: "zh-TW",
  t: (key) => key,
  presets: LOCALE_PRESETS["zh-TW"],
});

export function I18nProvider({
  locale,
  children,
}: {
  locale: LocaleCode;
  children: React.ReactNode;
}) {
  const value = useMemo<I18nContextValue>(() => {
    const safeLocale: LocaleCode = DICTIONARIES[locale] ? locale : "en";
    const dict = DICTIONARIES[safeLocale];
    const t = (key: string, params?: Record<string, string | number>) => {
      let template = dict[key] ?? en[key as keyof typeof en] ?? zhTW[key as keyof typeof zhTW] ?? key;
      if (params) {
        for (const [k, v] of Object.entries(params)) {
          template = template
            .replace(new RegExp(`\\{\\{${k}\\}\\}`, "g"), String(v))
            .replace(new RegExp(`\\{${k}\\}`, "g"), String(v));
        }
      }
      return template;
    };
    return {
      locale: safeLocale,
      t,
      presets: LOCALE_PRESETS[safeLocale],
    };
  }, [locale]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n() {
  return useContext(I18nContext);
}
