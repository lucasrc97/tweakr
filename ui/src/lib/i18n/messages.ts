import type { Language } from "../types";
import { en, type Messages } from "./en";
import { ptBR } from "./pt-BR";

export type { Messages };

export const LANGUAGES: readonly Language[] = ["en", "pt-BR"];

/** Used on first run, and for files saved before the setting existed. */
export const DEFAULT_LANGUAGE: Language = "en";

export const MESSAGES: Record<Language, Messages> = { en, "pt-BR": ptBR };

/** Each language's name in itself, so anyone can find their own. */
export const LANGUAGE_NAMES: Record<Language, string> = {
  en: "English",
  "pt-BR": "Português (Brasil)",
};

/** Locale for numbers: `en` = en-US, `pt-BR` = pt-BR. */
export const LOCALES: Record<Language, string> = { en: "en-US", "pt-BR": "pt-BR" };

export const isLanguage = (v: unknown): v is Language => (LANGUAGES as readonly unknown[]).includes(v);
