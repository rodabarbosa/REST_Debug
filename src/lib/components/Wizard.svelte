<!-- req-0001 · RF-001 · RN-001..RN-004 · CA-001 · CA-010 — Guided first run.
     Nothing is written until the last step: validation happens before the command. -->
<script lang="ts">
  import type { AppErrorShape, EndpointInput, WizardGitMode, WizardInput } from "../api";
  import type { Translator } from "../i18n";

  type Props = {
    t: Translator;
    busy: boolean;
    error: AppErrorShape | null;
    onRun: (input: WizardInput) => void;
    onSkip: () => void;
  };

  let { t, busy, error, onRun, onSkip }: Props = $props();

  const steps = [
    "wizard.step.root",
    "wizard.step.git",
    "wizard.step.endpoints",
    "wizard.step.workspace",
    "wizard.step.summary",
  ] as const;

  let step = $state(0);
  let rootDir = $state("");
  let createDir = $state(true);
  let gitMode = $state<WizardGitMode>("skip");
  let remoteName = $state("origin");
  let remoteUrl = $state("");
  let branch = $state("main");
  let endpoints = $state<EndpointInput[]>([{ label: "", base_url: "" }]);
  let workspaceName = $state("");
  let description = $state("");
  let envName = $state("Development");
  let baseUrlVar = $state("base_url");
  let localError = $state("");

  /** Validates the current step without touching the backend. */
  function validate(): string {
    if (step === 0 && rootDir.trim().length === 0) {
      return t("error.empty_root_dir");
    }

    if (step === 2 && endpoints.some((entry) => !/^https?:\/\/.+/.test(entry.base_url.trim()))) {
      return t("error.invalid_endpoint_url");
    }

    if (step === 3 && workspaceName.trim().length === 0) {
      return t("error.empty_workspace_name");
    }

    return "";
  }

  /** Advances one step when the current input is acceptable. */
  function next(): void {
    localError = validate();

    if (localError.length === 0 && step < steps.length - 1) {
      step += 1;
    }
  }

  /** Returns one step. */
  function previous(): void {
    localError = "";
    step = Math.max(0, step - 1);
  }

  /** Submits the validated input through the adapter. */
  function finish(): void {
    localError = validate();

    if (localError.length > 0) {
      return;
    }

    onRun({
      root_dir: rootDir.trim(),
      create_dir_if_missing: createDir,
      git_mode: gitMode,
      git_remote_name: remoteName.trim(),
      git_remote_url: remoteUrl.trim().length > 0 ? remoteUrl.trim() : null,
      git_branch: branch.trim(),
      endpoints: endpoints.map((entry) => ({
        label: entry.label.trim(),
        base_url: entry.base_url.trim(),
      })),
      workspace_name: workspaceName.trim(),
      workspace_description: description.trim(),
      initial_env_name: envName.trim(),
      initial_base_url_var: baseUrlVar.trim(),
    });
  }
</script>

<section class="wizard" data-testid="wizard" aria-label={t("wizard.title")}>
  <header class="wizard__header">
    <h2 class="wizard__title">{t("wizard.title")}</h2>
    <p class="wizard__subtitle">{t("wizard.subtitle")}</p>
  </header>

  <ol class="wizard__steps" data-testid="wizard-steps">
    {#each steps as key, index (key)}
      <li class="wizard__step" class:wizard__step--active={index === step}>
        {t(key)}
      </li>
    {/each}
  </ol>

  <div class="wizard__body">
    {#if step === 0}
      <label class="field">
        <span>{t("wizard.root.label")}</span>
        <input
          data-testid="wizard-root-dir"
          type="text"
          bind:value={rootDir}
          placeholder={t("wizard.root.hint")}
        />
      </label>
      <label class="check">
        <input data-testid="wizard-create-dir" type="checkbox" bind:checked={createDir} />
        <span>{t("wizard.root.create")}</span>
      </label>
    {:else if step === 1}
      <label class="field">
        <span>{t("wizard.step.git")}</span>
        <select data-testid="wizard-git-mode" bind:value={gitMode}>
          <option value="skip">{t("wizard.git.skip")}</option>
          <option value="use_existing">{t("wizard.git.use_existing")}</option>
          <option value="init_new">{t("wizard.git.init_new")}</option>
        </select>
      </label>
      <label class="field">
        <span>{t("wizard.git.remote_name")}</span>
        <input data-testid="wizard-git-remote-name" type="text" bind:value={remoteName} />
      </label>
      <label class="field">
        <span>{t("wizard.git.remote_url")}</span>
        <input data-testid="wizard-git-remote-url" type="text" bind:value={remoteUrl} />
      </label>
      <label class="field">
        <span>{t("wizard.git.branch")}</span>
        <input data-testid="wizard-git-branch" type="text" bind:value={branch} />
      </label>
    {:else if step === 2}
      {#each endpoints as endpoint, index (index)}
        <div class="row" data-testid={`wizard-endpoint-${index}`}>
          <input
            data-testid={`wizard-endpoint-label-${index}`}
            type="text"
            bind:value={endpoints[index].label}
            placeholder={t("wizard.endpoints.label_placeholder")}
          />
          <input
            data-testid={`wizard-endpoint-url-${index}`}
            type="url"
            bind:value={endpoints[index].base_url}
            placeholder={t("wizard.endpoints.url_placeholder")}
          />
        </div>
      {/each}
      <button
        class="button"
        type="button"
        data-testid="wizard-add-endpoint"
        onclick={() => (endpoints = [...endpoints, { label: "", base_url: "" }])}
      >
        {t("wizard.endpoints.add")}
      </button>
    {:else if step === 3}
      <label class="field">
        <span>{t("wizard.workspace.name")}</span>
        <input data-testid="wizard-workspace-name" type="text" bind:value={workspaceName} />
      </label>
      <label class="field">
        <span>{t("wizard.workspace.description")}</span>
        <input data-testid="wizard-workspace-description" type="text" bind:value={description} />
      </label>
      <label class="field">
        <span>{t("wizard.workspace.env_name")}</span>
        <input data-testid="wizard-env-name" type="text" bind:value={envName} />
      </label>
      <label class="field">
        <span>{t("wizard.workspace.base_url_var")}</span>
        <input data-testid="wizard-base-url-var" type="text" bind:value={baseUrlVar} />
      </label>
    {:else}
      <p class="wizard__summary" data-testid="wizard-summary">
        {t("wizard.summary.ready")}
      </p>
    {/if}
  </div>

  {#if localError}
    <p class="wizard__error" role="alert" data-testid="wizard-local-error">{localError}</p>
  {/if}

  <footer class="wizard__actions">
    <button
      class="button"
      type="button"
      data-testid="wizard-prev"
      disabled={step === 0 || busy}
      onclick={previous}
    >
      {t("wizard.back")}
    </button>
    {#if step < steps.length - 1}
      <button class="button button--primary" type="button" data-testid="wizard-next" onclick={next}>
        {t("wizard.next")}
      </button>
    {:else}
      <button
        class="button button--primary"
        type="button"
        data-testid="wizard-finish"
        disabled={busy}
        onclick={finish}
      >
        {t("wizard.finish")}
      </button>
    {/if}
    <button class="button" type="button" data-testid="wizard-skip" onclick={onSkip}>
      {t("common.skip")}
    </button>
  </footer>
</section>

<style>
  .wizard {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
  }

  .wizard__header {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .wizard__title {
    margin: 0;
    font-size: var(--font-size-lg);
  }

  .wizard__subtitle {
    margin: 0;
    color: var(--color-text-muted);
  }

  .wizard__steps {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .wizard__step {
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-full);
    color: var(--color-text-muted);
    font-size: var(--font-size-xs);
  }

  .wizard__step--active {
    border-color: var(--color-accent);
    background-color: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .wizard__body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--font-size-sm);
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--font-size-sm);
  }

  .row {
    display: flex;
    gap: var(--space-2);
  }

  .row input,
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

  .wizard__summary {
    margin: 0;
    font-size: var(--font-size-md);
  }

  .wizard__error {
    margin: 0;
    color: var(--color-danger);
    font-size: var(--font-size-sm);
  }

  .wizard__actions {
    display: flex;
    flex-wrap: wrap;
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

  .button:disabled {
    border-color: var(--color-border-disabled);
    background-color: var(--color-surface-disabled);
    color: var(--color-text-disabled);
    cursor: not-allowed;
  }
</style>
