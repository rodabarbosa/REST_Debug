<!-- req-0002 · RF-010 · CA-015 — Workbench header: top application bar.
     req-0002 · RF-011 · RF-022 · CA-016 · CA-017 · CA-030 — workspace and Git context.
     Layout aligned to the Stitch prototype "Workspace de Requisição". -->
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
  <div class="header__left">
    <div class="header__brand">
      <span class="header__logo" aria-hidden="true">api</span>
      <h1 class="header__title">{t("app.title")}</h1>
    </div>
    <p class="header__subtitle" data-testid="app-subtitle">{t("app.subtitle")}</p>

    <span class="header__sep" aria-hidden="true">/</span>

    <button type="button" class="header__workspace" data-testid="workbench-workspace">
      <span class="header__workspace-name">
        {activeWorkspace?.doc.name ?? t("workspace.title")}
      </span>
      <span class="material-symbols-outlined header__chevron" aria-hidden="true">expand_more</span>
    </button>

    <!-- Git Sync Status Pill -->
    {#if gitStatus}
      <button type="button" class="header__git-pill" data-testid="workbench-git-status">
        <span class="material-symbols-outlined header__git-icon" aria-hidden="true">sync</span>
        <span class="header__git-branch">{gitStatus.branch ?? "main"}</span>
        <span class="header__git-state">· {gitLine}</span>
      </button>
    {/if}
  </div>

  <div class="header__right">
    <!-- Quick Command Trigger -->
    <button type="button" class="header__search">
      <span class="material-symbols-outlined" aria-hidden="true">search</span>
      <span class="header__search-label">{t("common.filter")}</span>
      <kbd class="header__kbd">⌘K</kbd>
    </button>

    <!-- Active Environment Selector -->
    <button type="button" class="header__env-chip">
      <span class="material-symbols-outlined" aria-hidden="true">public</span>
      <span>{Object.values(activeWorkspace?.environments ?? {})[0]?.name ?? t("workspace.environment")}</span>
      <span class="material-symbols-outlined" aria-hidden="true">expand_more</span>
    </button>

    <!-- Theme selector -->
    <ThemeSwitcher {t} {theme} {busy} {onThemeChange} />

    <!-- Persistence indicator (kept for tests) -->
    <p class="header__persistence" data-testid="persistence-indicator">
      <span class="header__persistence-label">{t("persistence.label")}</span>
      <span class="header__persistence-state" data-testid="persistence-state" data-state={persistenceState}>
        {persistenceLabel}
      </span>
    </p>
  </div>
</header>

<style>
  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-shrink: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
  }

  .header__left,
  .header__right {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  .header__brand {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .header__logo {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: var(--radius-md);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .header__title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
    color: var(--color-text);
  }

  .header__sep {
    color: var(--color-border-strong);
  }

  .header__workspace,
  .header__search,
  .header__env-chip,
  .header__git-pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .header__workspace {
    font-weight: var(--font-weight-medium);
  }

  .header__chevron {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .header__git-pill {
    background-color: var(--color-surface-sunken);
    color: var(--color-text-muted);
  }

  .header__git-branch {
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .header__git-state {
    font-size: var(--font-size-xs);
  }

  .header__search {
    color: var(--color-text-muted);
  }

  .header__search-label {
    font-size: var(--font-size-sm);
  }

  .header__kbd {
    padding: 0 var(--space-1);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background-color: var(--color-surface);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .header__env-chip {
    background-color: var(--color-accent-soft);
    color: var(--color-accent-text);
    border-color: var(--color-accent);
  }

  .header__persistence {
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
    margin: 0;
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .header__persistence-state {
    font-weight: var(--font-weight-medium);
    color: var(--color-text);
  }
</style>