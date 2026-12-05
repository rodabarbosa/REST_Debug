<!-- req-0002 · RF-010 · CA-015 — Workbench header: title, subtitle and read-only context.
     req-0002 · RF-011 · RF-022 · CA-016 · CA-017 · CA-030 — workspace and Git context. -->
<script lang="ts">
  import type { GitStatusSummary, LoadedWorkspace } from "../api";
  import type { Translator } from "../i18n";
  import type { PersistenceState } from "../stores/app.svelte.js";
  import type { Theme } from "../theme/theme";
  import ThemeSwitcher from "./ThemeSwitcher.svelte";

  type Props = {
    t: Translator;
    theme: Theme;
    busy: boolean;
    activeWorkspace: LoadedWorkspace | null;
    gitStatus: GitStatusSummary | null;
    persistenceState: PersistenceState;
    onThemeChange: (theme: Theme) => void;
  };

  let { t, theme, busy, activeWorkspace, gitStatus, persistenceState, onThemeChange }: Props = $props();

  /** Short Git line composed only from catalog strings and observed values. */
  let gitLine = $derived.by(() => {
    if (!gitStatus) {
      return "";
    }

    const parts = [
      gitStatus.is_repo ? t("git.repo") : t("git.no_repo"),
      ...(gitStatus.branch ? [gitStatus.branch] : []),
      ...(gitStatus.files.length > 0 ? [`${gitStatus.files.length} ${t("git.files")}`] : []),
    ];

    return parts.join(" · ");
  });

  const persistenceLabelKey: Record<PersistenceState, string> = {
    "unsaved-changes": "persistence.unsaved_changes",
    "saved-not-committed": "persistence.saved_not_committed",
    committed: "persistence.committed",
    "version-control-unavailable": "persistence.version_control_unavailable",
  };

  let persistenceLabel = $derived(t(persistenceLabelKey[persistenceState]));
</script>

<header class="header">
  <div class="header__identity">
    <h1 class="header__title">{t("app.title")}</h1>
    <p class="header__subtitle" data-testid="app-subtitle">{t("app.subtitle")}</p>

    {#if activeWorkspace}
      <p class="header__context" data-testid="workbench-workspace">
        <span class="header__label">{t("header.workspace")}</span>
        <span class="header__value">{activeWorkspace.doc.name}</span>
      </p>
    {/if}

    {#if gitStatus}
      <p class="header__context" data-testid="workbench-git-status">
        <span class="header__label">{t("git.status")}</span>
        <span class="header__value">{gitLine}</span>
      </p>
    {/if}

    <p class="header__context" data-testid="persistence-indicator">
      <span class="header__label">{t("persistence.label")}</span>
      <span class="header__value" data-testid="persistence-state" data-state={persistenceState}>{persistenceLabel}</span>
    </p>
  </div>

  <ThemeSwitcher {t} {theme} {busy} {onThemeChange} />
</header>

<style>
  .header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    flex-shrink: 0;
  }

  .header__identity {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .header__title {
    margin: 0;
    font-size: var(--font-size-2xl);
    font-weight: var(--font-weight-bold);
    color: var(--color-text);
  }

  .header__subtitle {
    margin: 0;
    color: var(--color-text-muted);
  }

  .header__context {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--font-size-sm);
  }

  .header__label {
    color: var(--color-text-muted);
  }

  .header__value {
    font-weight: var(--font-weight-medium);
    color: var(--color-text);
  }
</style>
