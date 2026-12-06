// Current UI language. Components read text with `i18n.t` (reactive, so a language
// change shows at once); never hardcode user-facing text.
import type { Language } from "../types";
import { DEFAULT_LANGUAGE, LOCALES, MESSAGES, isLanguage } from "./messages";

const current = $state<{ lang: Language }>({ lang: DEFAULT_LANGUAGE });

export const i18n = {
  get lang(): Language {
    return current.lang;
  },
  get t() {
    return MESSAGES[current.lang];
  },
};

/** Applies a language; an unknown value falls back to the default. */
export function setLanguage(lang: unknown) {
  current.lang = isLanguage(lang) ? lang : DEFAULT_LANGUAGE;
  document.documentElement.lang = current.lang;
}

/** Formats a number in the current language (decimal comma in pt-BR). */
export function formatNumber(n: number, digits = 0): string {
  return new Intl.NumberFormat(LOCALES[current.lang], {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(n);
}

export { LANGUAGE_NAMES, LANGUAGES } from "./messages";
