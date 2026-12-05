<!-- req-0001 · RF-008 · RN-019 · CA-008 — Version control panel.
     All operations go through the adapter; no process is spawned in the UI. -->
<script lang="ts">
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";

  let { t }: { t: Translator } = $props();

  let message = $state("");
  let setUpstream = $state(false);

  /** The remote and branch configured for the active workspace. */
  let remote = $derived(appStore.activeWorkspace?.doc.git.remote_name ?? null);
  let branch = $derived(appStore.activeWorkspace?.doc.git.branch ?? null);

  /** Commits the staged work of the current workspace. */
  function commit(): void {
    void appStore.gitCommit(message);
    message = "";
  }
</script>

<section class="git" data-testid="git-panel">
  <h2 class="git__title">{t("git.title")}</h2>

  <p class="git__status" data-testid="git-status">
    {appStore.gitStatus?.is_repo ? t("git.repo") : t("git.no_repo")}
  </p>

  <dl class="git__meta">
    <div class="git__pair">
      <dt class="git__label">{t("git.branch")}</dt>
      <dd class="git__value">{appStore.gitStatus?.branch ?? t("common.optional")}</dd>
    </div>
    <div class="git__pair">
      <dt class="git__label">{t("common.remote")}</dt>
      <dd class="git__value">{remote ?? t("common.optional")}</dd>
    </div>
  </dl>

  {#if (appStore.gitStatus?.files.length ?? 0) > 0}
    <div class="git__block">
      <h3 class="git__subtitle">{t("git.files")}</h3>
      {#each appStore.gitStatus?.files ?? [] as file (file.path)}
        <p class="git__line"><span>{file.status}</span> <span>{file.path}</span></p>
      {/each}
    </div>
  {/if}

  <div class="git__row">
    <input
      class="git__control"
      type="text"
      bind:value={message}
      placeholder={t("git.commit.message")}
      data-testid="git-commit-message"
    />
    <button
      class="git__button git__button--primary"
      type="button"
      onclick={commit}
      disabled={appStore.busy}
      data-testid="git-commit"
    >
      {t("git.commit")}
    </button>
  </div>

  <div class="git__row">
    <button
      class="git__button"
      type="button"
      onclick={() => void appStore.gitPull(remote, branch)}
      disabled={appStore.busy}
      data-testid="git-pull"
    >
      {t("git.pull")}
    </button>
    <button
      class="git__button"
      type="button"
      onclick={() => void appStore.gitPush(remote, branch, setUpstream)}
      disabled={appStore.busy}
      data-testid="git-push"
    >
      {t("git.push")}
    </button>
    <label class="git__check">
      <input type="checkbox" bind:checked={setUpstream} />
      <span>{t("git.upstream")}</span>
    </label>
  </div>

  <div class="git__block" data-testid="git-result">
    <h3 class="git__subtitle">
      {appStore.gitOutput ? t("git.result") : t("git.no_result")}
    </h3>
    {#if appStore.gitOutput}
      <pre class="git__output">{appStore.gitOutput.stdout}</pre>
      {#if appStore.gitOutput.stderr.length > 0}
        <pre class="git__output">{appStore.gitOutput.stderr}</pre>
      {/if}
    {/if}
  </div>
</section>

<style>
  .git {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text);
  }

  .git__title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
  }

  .git__status {
    margin: 0;
    color: var(--color-text-muted);
  }

  .git__meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
    margin: 0;
  }

  .git__pair {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .git__label,
  .git__subtitle {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-medium);
    color: var(--color-text-muted);
  }

  .git__value {
    margin: 0;
    font-weight: var(--font-weight-medium);
  }

  .git__block {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .git__line {
    margin: 0;
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .git__row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .git__control,
  .git__button {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .git__control {
    flex: 1;
  }

  .git__button {
    cursor: pointer;
  }

  .git__button--primary {
    border-color: var(--color-accent);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
  }

  .git__button:disabled {
    border-color: var(--color-border-disabled);
    background-color: var(--color-surface-disabled);
    color: var(--color-text-disabled);
    cursor: not-allowed;
  }

  .git__control:focus-visible,
  .git__button:focus-visible,
  .git__check:focus-within {
    outline: var(--focus-ring-width) solid var(--color-focus-ring);
    outline-offset: var(--focus-ring-offset);
  }

  .git__check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .git__output {
    margin: 0;
    padding: var(--space-2);
    border-radius: var(--radius-sm);
    background-color: var(--color-code-bg);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
