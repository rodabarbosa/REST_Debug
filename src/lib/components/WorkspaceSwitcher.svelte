<!-- req-0001 · RF-002 · RN-005..RN-007 · CA-002 · CA-014 — Workspace list, add and switch.
     Rendered in the left rail of the Stitch workbench. -->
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

<section class="rail" data-testid="workspace-panel">
  <div class="rail__header">
    <span class="rail__title">{t("workspace.title")}</span>
    <button
      class="rail__icon-btn"
      type="button"
      data-testid="workspace-add-toggle"
      onclick={() => (adding = !adding)}
      aria-label={t("workspace.add")}
    >
      <span class="material-symbols-outlined" aria-hidden="true">add</span>
    </button>
  </div>

  {#if adding}
    <div class="rail__form" data-testid="workspace-add-form">
      <input class="rail__input" data-testid="workspace-add-name" type="text" placeholder={t("workspace.name")} bind:value={name} />
      <input class="rail__input" data-testid="workspace-add-description" type="text" placeholder={t("workspace.description")} bind:value={description} />
      <input class="rail__input" data-testid="workspace-add-base-url" type="url" placeholder={t("workspace.base_url")} bind:value={baseUrl} />
      <div class="rail__actions">
        <button class="rail__btn rail__btn--primary" type="button" data-testid="workspace-add-confirm" disabled={appStore.busy} onclick={add}>
          {t("common.confirm")}
        </button>
        <button class="rail__btn" type="button" data-testid="workspace-add-cancel" onclick={() => (adding = false)}>
          {t("common.cancel")}
        </button>
      </div>
    </div>
  {/if}

  <ul class="rail__list" data-testid="workspace-list">
    {#each appStore.workspaces as workspace (workspace.id)}
      <li>
        <button
          class="rail__entry"
          class:rail__entry--active={workspace.id === appStore.activeWorkspace?.reference.id}
          type="button"
          data-testid={`workspace-${workspace.id}`}
          disabled={appStore.busy}
          onclick={() => void appStore.switchWorkspace(workspace.id)}
        >
          <span class="rail__entry-name">{workspace.name}</span>
          {#if workspace.id === appStore.activeWorkspace?.reference.id}
            <span class="rail__badge">{t("workspace.active")}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>

  {#if appStore.environments.length > 0}
    <label class="rail__field" data-testid="workspace-environment-field">
      <span>{t("workspace.environment")}</span>
      <select data-testid="environment-switch" value={appStore.activeEnvironment} disabled={appStore.busy} onchange={changeEnvironment}>
        {#each appStore.environments as environment (environment.slug)}
          <option value={environment.slug}>{environment.doc.name}</option>
        {/each}
      </select>
    </label>
  {/if}
</section>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2);
    color: var(--color-text);
  }

  .rail__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .rail__title {
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--color-text-muted);
  }

  .rail__icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 1.75rem;
    height: 1.75rem;
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .rail__icon-btn:hover {
    background-color: var(--color-surface-raised);
    color: var(--color-text);
  }

  .rail__form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .rail__input {
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .rail__actions {
    display: flex;
    gap: var(--space-2);
  }

  .rail__btn {
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .rail__btn--primary {
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
    border-color: var(--color-accent);
  }

  .rail__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .rail__entry {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
    text-align: start;
  }

  .rail__entry:hover {
    background-color: var(--color-surface-raised);
  }

  .rail__entry--active {
    background-color: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .rail__entry-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rail__badge {
    font-size: var(--font-size-xs);
    color: var(--color-accent);
  }

  .rail__field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .rail__field select {
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }
</style>