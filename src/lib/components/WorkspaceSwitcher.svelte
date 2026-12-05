<!-- req-0001 · RF-002 · RN-005..RN-007 · CA-002 · CA-014 — Workspace list, add and switch. -->
<script lang="ts">
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";

  let { t }: { t: Translator } = $props();

  let adding = $state(false);
  let name = $state("");
  let description = $state("");
  let baseUrl = $state("");

  /** Adds a workspace through the adapter and reloads the isolation boundary. */
  function add(): void {
    if (name.trim().length === 0) {
      return;
    }

    appStore.addWorkspace({
      name: name.trim(),
      description: description.trim(),
      endpoints:
        baseUrl.trim().length > 0 ? [{ label: name.trim(), base_url: baseUrl.trim() }] : [],
      initial_env_name: "Development",
      initial_base_url: baseUrl.trim().length > 0 ? baseUrl.trim() : null,
      git_config: {
        enabled: false,
        auto_init: false,
        remote_name: "origin",
        remote_url: null,
        branch: "main",
      },
      set_as_active: true,
    });

    adding = false;
    name = "";
    description = "";
    baseUrl = "";
  }

  /** Selects the environment used for interpolation. */
  function changeEnvironment(event: Event): void {
    void appStore.setActiveEnvironment((event.currentTarget as HTMLSelectElement).value);
  }
</script>

<section class="panel" data-testid="workspace-panel">
  <header class="panel__header">
    <h2 class="panel__title">{t("workspace.title")}</h2>
    <button
      class="button"
      type="button"
      data-testid="workspace-add-toggle"
      onclick={() => (adding = !adding)}
    >
      {t("workspace.add")}
    </button>
  </header>

  {#if adding}
    <div class="form" data-testid="workspace-add-form">
      <label class="field">
        <span>{t("workspace.name")}</span>
        <input data-testid="workspace-add-name" type="text" bind:value={name} />
      </label>
      <label class="field">
        <span>{t("workspace.description")}</span>
        <input data-testid="workspace-add-description" type="text" bind:value={description} />
      </label>
      <label class="field">
        <span>{t("workspace.base_url")}</span>
        <input data-testid="workspace-add-base-url" type="url" bind:value={baseUrl} />
      </label>
      <div class="actions">
        <button
          class="button button--primary"
          type="button"
          data-testid="workspace-add-confirm"
          disabled={appStore.busy}
          onclick={add}
        >
          {t("common.confirm")}
        </button>
        <button
          class="button"
          type="button"
          data-testid="workspace-add-cancel"
          onclick={() => (adding = false)}
        >
          {t("common.cancel")}
        </button>
      </div>
      <p class="hint">{t("workspace.add_hint")}</p>
    </div>
  {/if}

  <ul class="list" data-testid="workspace-list">
    {#each appStore.workspaces as workspace (workspace.id)}
      <li>
        <button
          class="entry"
          class:entry--active={workspace.id === appStore.activeWorkspace?.reference.id}
          type="button"
          data-testid={`workspace-${workspace.id}`}
          disabled={appStore.busy}
          onclick={() => void appStore.switchWorkspace(workspace.id)}
        >
          <span class="entry__name">{workspace.name}</span>
          {#if workspace.id === appStore.activeWorkspace?.reference.id}
            <span class="entry__badge">{t("workspace.active")}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>

  {#if appStore.environments.length > 0}
    <label class="field" data-testid="workspace-environment-field">
      <span>{t("workspace.environment")}</span>
      <select
        data-testid="environment-switch"
        value={appStore.activeEnvironment}
        disabled={appStore.busy}
        onchange={changeEnvironment}
      >
        {#each appStore.environments as environment (environment.slug)}
          <option value={environment.slug}>{environment.doc.name}</option>
        {/each}
      </select>
    </label>
  {/if}
</section>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
  }

  .panel__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .panel__title {
    margin: 0;
    font-size: var(--font-size-lg);
  }

  .form,
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    font-size: var(--font-size-sm);
  }

  .field input,
  .field select {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .entry {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
    text-align: start;
  }

  .entry--active {
    border-color: var(--color-accent);
    background-color: var(--color-accent-soft);
  }

  .entry__badge {
    color: var(--color-accent-text);
    font-size: var(--font-size-xs);
  }

  .hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-xs);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }

  .button {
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

  .button--primary {
    border-color: var(--color-accent);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
  }
</style>
