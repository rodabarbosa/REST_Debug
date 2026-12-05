// req-0001 · RF-009 — Resolution, application and persistence of the theme.
//
// The user picks `light`, `dark` or `system`; `system` is resolved against the
// preference of the operating system and the result is written on the
// `data-theme` attribute of the root element, which selects the matching
// block of `tokens.css`.

/** The appearance selected by the user. */
export type Theme = "light" | "dark" | "system";

/** The appearance actually rendered, after the system preference is applied. */
export type ResolvedTheme = "light" | "dark";

/** Key used to persist the selection in the local storage. */
const STORAGE_KEY = "rest-debug.theme";

/** Media query that reports the dark preference of the operating system. */
const DARK_QUERY = "(prefers-color-scheme: dark)";

/** Tells whether a value is one of the shipped appearances. */
export function isTheme(value: unknown): value is Theme {
  return value === "light" || value === "dark" || value === "system";
}

/** Returns the local storage, or `null` when the browser refuses it. */
function storage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/** Returns the appearance stored by the user, defaulting to `system`. */
export function loadStoredTheme(): Theme {
  const stored = storage()?.getItem(STORAGE_KEY) ?? null;
  return isTheme(stored) ? stored : "system";
}

/** Stores the appearance chosen by the user. */
export function storeTheme(theme: Theme): void {
  storage()?.setItem(STORAGE_KEY, theme);
}

/** Resolves the appearance actually rendered for the given selection. */
export function resolveTheme(theme: Theme): ResolvedTheme {
  if (theme !== "system") {
    return theme;
  }

  return window.matchMedia(DARK_QUERY).matches ? "dark" : "light";
}

/** Keeps the browser theme colour aligned with the resolved appearance. */
export function applyThemeColorMeta(): void {
  const background = getComputedStyle(document.documentElement)
    .getPropertyValue("--color-bg")
    .trim();
  const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');

  if (meta && background) {
    meta.content = background;
  }
}

/** Writes the resolved appearance on the root element of the document. */
export function applyTheme(theme: Theme): ResolvedTheme {
  const resolved = resolveTheme(theme);
  document.documentElement.dataset.theme = resolved;
  applyThemeColorMeta();
  return resolved;
}

/**
 * Subscribes to the changes of the system preference.
 *
 * @returns the function that cancels the subscription.
 */
export function onSystemThemeChange(callback: (resolved: ResolvedTheme) => void): () => void {
  const query = window.matchMedia(DARK_QUERY);
  const listener = () => callback(resolveTheme("system"));

  query.addEventListener("change", listener);
  return () => query.removeEventListener("change", listener);
}
