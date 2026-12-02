<!-- req-0001 · RF-001..RF-009 · CA-001..CA-014 — Application shell.
     The shell owns no business rule: it composes the feature components and
     binds them to the single store. Every label comes from the active catalog. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { applyDocumentLocale, createTranslator, translateError } from "./lib/i18n";
  import { applyTheme, onSystemThemeChange, storeTheme } from "./lib/theme/theme";
  import { appStore } from "./lib/stores/app.svelte.js";
  import DebugConsole from "./lib/components/DebugConsole.svelte";
  import GitPanel from "./lib/components/GitPanel.svelte";
  import RequestEditor from "./lib/components/RequestEditor.svelte";
  import ResponseViewer from "./lib/components/ResponseViewer.svelte";
  import ThemeSwitcher from "./lib/components/ThemeSwitcher.svelte";
  import Wizard from "./lib/components/Wizard.svelte";
  import WorkspaceSwitcher from "./lib/components/WorkspaceSwitcher.svelte";

  let activeNav = $state("workspaces");

  const t = $derived(createTranslator(appStore.locale));

  const navItems = [
    { id: "workspaces", key: "nav.workspaces" },
    { id: "collections", key: "nav.collections" },
    { id: "environments", key: "nav.environments" },
    { id: "requests", key: "nav.requests" },
    { id: "debug", key: "nav.debug" },
    { id: "git", key: "nav.git" },
  ] as const;

  onMount(() => {
    void appStore.initialize();

    return onSystemThemeChange(() => applyTheme(appStore.theme));
  });

  $effect(() => {
    applyTheme(appStore.theme);
    applyDocumentLocale(appStore.locale);
  });

  $effect(() => storeTheme(appStore.theme));
</script>

<main class="shell">
  <header class="shell__header">
    <div class="shell__identity">
      <h1 class="shell__title">{t("app.title")}</h1>
      <p class="shell__subtitle" data-testid="app-subtitle">{t("app.subtitle")}</p>
    </div>

    <ThemeSwitcher
      {t}
      theme={appStore.theme}
      busy={appStore.busy}
      onThemeChange={(theme) => void appStore.setTheme(theme)}
    />
  </header>

  <nav class="shell__nav" aria-label={t("common.name")}>
    {#each navItems as item (item.id)}
      <button
        type="button"
        class="shell__nav-item"
        class:shell__nav-item--active={activeNav === item.id}
        aria-current={activeNav === item.id ? "page" : undefined}
        onclick={() => (activeNav = item.id)}
      >
        {t(item.key)}
      </button>
    {/each}
  </nav>

  {#if appStore.error}
    <div class="shell__error" role="alert" data-testid="app-error">
      <span class="shell__error-text">
        {translateError(t, appStore.error.kind, appStore.error.message)}
      </span>
      <button
        class="shell__button"
        type="button"
        onclick={() => appStore.clearError()}
        data-testid="app-error-close"
      >
        {t("common.close")}
      </button>
    </div>
  {/if}

  {#if appStore.bootstrap.first_run}
    <Wizard
      {t}
      busy={appStore.busy}
      error={appStore.error}
      onRun={(input) => void appStore.runWizard(input)}
      onSkip={() => appStore.dismissWizard()}
    />
  {/if}

  <div class="shell__grid">
    <WorkspaceSwitcher {t} />
    <RequestEditor {t} />
    <ResponseViewer {t} />
    <DebugConsole {t} />
    <GitPanel {t} />
  </div>

  {#if !appStore.result}
    <section class="shell__empty" data-testid="app-empty">{t("common.empty")}</section>
  {/if}
</main>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    height: 100dvh;
    min-height: 0;
    overflow: hidden;
    padding: var(--space-6);
    background-color: var(--color-bg);
    color: var(--color-text);
  }

  .shell__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
  }

  .shell__identity {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .shell__title {
    margin: 0;
    font-size: var(--font-size-2xl);
    font-weight: var(--font-weight-bold);
    color: var(--color-text);
  }

  .shell__subtitle {
    margin: 0;
    color: var(--color-text-muted);
  }

  .shell__nav {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .shell__nav-item,
  .shell__button {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .shell__nav-item:focus-visible,
  .shell__button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus-ring);
    outline-offset: var(--focus-ring-offset);
  }

  .shell__nav-item:hover {
    background-color: var(--color-surface-raised);
  }

  .shell__nav-item--active,
  .shell__nav-item--active:hover {
    border-color: var(--color-accent);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
  }

  .shell__error {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-danger);
    border-radius: var(--radius-md);
    background-color: var(--color-danger-soft);
    color: var(--color-text);
  }

  .shell__header,
  .shell__nav,
  .shell__error {
    flex-shrink: 0;
  }

  /* Below 1024px one full-width column keeps panel content from overflowing;
     vertical scrolling then lives in the grid, never in the document body. */
  .shell__grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    gap: var(--space-4);
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .shell__grid > :global(*) {
    min-width: 0;
  }

  @media (min-width: 1024px) {
    .shell__grid {
      grid-template-columns: repeat(auto-fit, minmax(var(--space-10), 1fr));
    }
  }

  .shell__empty {
    flex-shrink: 0;
    padding: var(--space-6);
    border: var(--border-width) dashed var(--color-border-control);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text-muted);
    text-align: center;
  }
</style>
