<!-- req-0001 · RF-009 · RN-022 · CA-013 — Appearance selector.
     The three modes come from the theme module; every label comes from the catalog. -->
<script lang="ts">
  import type { Translator } from "../i18n";
  import type { Theme } from "../theme/theme";

  type Props = {
    t: Translator;
    theme: Theme;
    busy?: boolean;
    onThemeChange: (theme: Theme) => void;
  };

  let { t, theme, busy = false, onThemeChange }: Props = $props();

  /** Accepts only the three contracted appearances. */
  function change(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;

    if (value === "light" || value === "dark" || value === "system") {
      onThemeChange(value);
    }
  }
</script>

<label class="theme">
  <span class="theme__label">{t("theme.label")}</span>
  <select
    class="theme__select"
    data-testid="theme-switch"
    value={theme}
    disabled={busy}
    onchange={change}
  >
    <option value="light">{t("theme.light")}</option>
    <option value="dark">{t("theme.dark")}</option>
    <option value="system">{t("theme.system")}</option>
  </select>
</label>

<style>
  .theme {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
  }

  .theme__label {
    font-size: var(--font-size-sm);
  }

  .theme__select {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .theme__select:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus-ring);
    outline-offset: var(--focus-ring-offset);
  }
</style>
