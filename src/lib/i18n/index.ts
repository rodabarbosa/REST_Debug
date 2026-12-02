// req-0001 · RF-009 · RN-021 · CA-009 — Access to the translation catalogs.
//
// The catalogs are flat: every key is a dotted path such as `app.title`.
// A key missing from the requested catalog falls back to the English catalog,
// and a key missing everywhere falls back to the key itself.

import en from "./en.json";
import es from "./es.json";
import it from "./it.json";
import pt from "./pt.json";

/** The locales shipped with the application. */
export const LOCALES = ["en", "pt", "es", "it"] as const;

/** One of the shipped locales. */
export type Locale = (typeof LOCALES)[number];

/** The content of a catalog: a flat map of dotted keys and translated texts. */
export type Catalog = Record<string, string>;

/** Function that translates a dotted key into the active locale. */
export type Translator = (key: string) => string;

/** The catalogs, indexed by locale. */
const catalogs: Record<Locale, Catalog> = { en, pt, es, it };

/** The catalog used when the requested locale has no entry for a key. */
const FALLBACK_LOCALE: Locale = "en";

/** Tells whether a value is one of the shipped locales. */
export function isLocale(value: string): value is Locale {
  return (LOCALES as readonly string[]).includes(value);
}

/**
 * Resolves the locale of a language tag such as `pt-BR` or `fr_FR`.
 *
 * Locales without a catalog fall back to English.
 */
export function resolveLocale(tag: string | null | undefined): Locale {
  const language = (tag ?? "").trim().toLowerCase().split(/[-_]/)[0] ?? "";

  return isLocale(language) ? language : FALLBACK_LOCALE;
}

/** Detects the locale preferred by the browser. */
export function detectLocale(): Locale {
  const languages = window.navigator.languages;
  const preferred = languages.length > 0 ? languages[0] : window.navigator.language;

  return resolveLocale(preferred);
}

/**
 * Returns the translation of a key.
 *
 * The requested catalog wins; the English catalog is the fallback and the key
 * itself is the last resort, so a missing entry is always visible.
 */
export function translate(locale: Locale, key: string): string {
  return catalogs[locale]?.[key] ?? catalogs[FALLBACK_LOCALE]?.[key] ?? key;
}

/** Builds the translation function bound to a locale. */
export function createTranslator(locale: Locale): Translator {
  return (key: string) => translate(locale, key);
}

/** Renders a tagged error through the catalog, keeping the raw message as fallback. */
export function translateError(t: Translator, kind: string, fallback: string): string {
  const key = `error.${kind}`;
  const translated = t(key);

  return translated === key ? fallback : translated;
}

/** Keeps the document language aligned with the active locale (D-11). */
export function applyDocumentLocale(locale: Locale): void {
  document.documentElement.lang = locale;
}
