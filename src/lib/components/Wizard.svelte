<!-- req-0001 · RF-001 · RN-001..RN-004 · CA-001 · CA-010 — Guided first run.
     req-0002 · RF-010 · CA-015 — Wizard layout aligned to the REQ-0002 setup prototype.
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
    onPickDirectory: () => Promise<string | null>;
  };

  let { t, busy, error, onRun, onSkip, onPickDirectory }: Props = $props();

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
  let endpoints = $state<EndpointInput[]>([]);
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

  /** Opens the operating-system directory picker and applies the selected path. */
  async function browseRootDir(): Promise<void> {
    const selected = await onPickDirectory();
    if (typeof selected === "string" && selected.trim().length > 0) {
      rootDir = selected;
      localError = "";
    }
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

  /** Returns a human-readable summary of the selected git mode. */
  function gitModeLabel(mode: WizardGitMode): string {
    if (mode === "use_existing") {
      return t("wizard.git.use_existing");
    }
    if (mode === "init_new") {
      return t("wizard.git.init_new");
    }
    return t("wizard.git.skip");
  }
</script>

<section class="wizard" data-testid="wizard" aria-label={t("wizard.title")}>
  <header class="wizard__header">
    <div>
      <h2 class="wizard__title">{t("wizard.title")}</h2>
      <p class="wizard__subtitle">{t("wizard.subtitle")}</p>
    </div>
  </header>

  <ol class="wizard__steps" data-testid="wizard-steps">
    {#each steps as key, index (key)}
      <li class="wizard__step" class:wizard__step--active={index === step} class:wizard__step--done={index < step}>
        <span class="wizard__step-number" aria-hidden="true">{index < step ? "✓" : index + 1}</span>
        <span class="wizard__step-label">{t(key)}</span>
      </li>
    {/each}
  </ol>

  <div class="wizard__body">
    {#if step === 0}
      <h3 class="wizard__heading">{t("wizard.root.heading")}</h3>
      <p class="wizard__hint">{t("wizard.root.description")}</p>

      <label class="field">
        <span>{t("wizard.workspace.name")}</span>
        <input data-testid="wizard-workspace-name-step1" type="text" bind:value={workspaceName} />
      </label>

      <label class="field">
        <span>{t("wizard.root.label")}</span>
        <div class="row">
          <input
            data-testid="wizard-root-dir"
            class="row__grow"
            type="text"
            bind:value={rootDir}
            placeholder={t("wizard.root.hint")}
          />
          <button
            class="button"
            type="button"
            data-testid="wizard-root-browse"
            onclick={() => void browseRootDir()}
          >
            {t("wizard.root.browse")}
          </button>
        </div>
      </label>

      <label class="check">
        <input data-testid="wizard-create-dir" type="checkbox" bind:checked={createDir} />
        <span>{t("wizard.root.create")}</span>
      </label>
    {:else if step === 1}
      <h3 class="wizard__heading">{t("wizard.git.heading")}</h3>
      <p class="wizard__hint">{t("wizard.git.description")}</p>

      <div class="radio-group" role="radiogroup" aria-label={t("wizard.step.git")}>
        <label class="radio" class:radio--selected={gitMode === "skip"}>
          <input type="radio" name="git-mode" value="skip" bind:group={gitMode} />
          <span class="radio__text">
            <span class="radio__title">{t("wizard.git.skip")}</span>
            <span class="radio__description">{t("wizard.git.skip_description")}</span>
          </span>
        </label>
        <label class="radio" class:radio--selected={gitMode === "use_existing"}>
          <input type="radio" name="git-mode" value="use_existing" bind:group={gitMode} />
          <span class="radio__text">
            <span class="radio__title">{t("wizard.git.use_existing")}</span>
            <span class="radio__description">{t("wizard.git.use_existing_description")}</span>
          </span>
        </label>
        <label class="radio" class:radio--selected={gitMode === "init_new"}>
          <input type="radio" name="git-mode" value="init_new" bind:group={gitMode} />
          <span class="radio__text">
            <span class="radio__title">{t("wizard.git.init_new")}</span>
            <span class="radio__description">{t("wizard.git.init_new_description")}</span>
          </span>
        </label>
      </div>

      <div class="subfields">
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
      </div>
    {:else if step === 2}
      <h3 class="wizard__heading">{t("wizard.endpoints.heading")}</h3>
      <p class="wizard__hint">{t("wizard.endpoints.description")}</p>

      {#if endpoints.length === 0}
        <div class="empty">
          <p class="empty__title">{t("wizard.endpoints.empty_title")}</p>
          <p class="empty__description">{t("wizard.endpoints.empty_description")}</p>
          <button
            class="button"
            type="button"
            data-testid="wizard-add-endpoint"
            onclick={() => (endpoints = [...endpoints, { label: "", base_url: "" }])}
          >
            {t("wizard.endpoints.add")}
          </button>
        </div>
      {:else}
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
              class="row__grow"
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
      {/if}
    {:else if step === 3}
      <h3 class="wizard__heading">{t("wizard.workspace.heading")}</h3>
      <p class="wizard__hint">{t("wizard.workspace.details_description")}</p>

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
      <h3 class="wizard__heading">{t("wizard.summary.heading")}</h3>
      <p class="wizard__hint">{t("wizard.summary.description")}</p>

      <dl class="summary" data-testid="wizard-summary">
        <dt>{t("wizard.workspace.name")}</dt>
        <dd>{workspaceName || "—"}</dd>
        <dt>{t("wizard.root.label")}</dt>
        <dd>{rootDir || "—"}</dd>
        <dt>{t("wizard.step.git")}</dt>
        <dd>{gitModeLabel(gitMode)}</dd>
        <dt>{t("wizard.git.remote_url")}</dt>
        <dd>{remoteUrl || "—"}</dd>
        <dt>{t("wizard.git.branch")}</dt>
        <dd>{branch || "—"}</dd>
        <dt>{t("wizard.step.endpoints")}</dt>
        <dd>{endpoints.length > 0 ? String(endpoints.length) : t("wizard.endpoints.none")}</dd>
      </dl>

      <p class="wizard__note">{t("wizard.summary.ready")}</p>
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
    <div class="wizard__actions-right">
      <button class="button button--ghost" type="button" data-testid="wizard-skip" onclick={onSkip}>
        {t("common.skip")}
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
    </div>
  </footer>
</section>

<style>
  .wizard {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    box-shadow: var(--shadow-md);
  }

  .wizard__header {
    display: flex;
    justify-content: space-between;
    gap: var(--space-4);
    padding-bottom: var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
  }

  .wizard__title {
    margin: 0;
    font-size: var(--font-size-xl);
    line-height: var(--line-height-tight);
  }

  .wizard__subtitle {
    margin: var(--space-1) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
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
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    color: var(--color-text-muted);
    font-size: var(--font-size-xs);
    background-color: var(--color-surface-sunken);
  }

  .wizard__step-number {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: var(--radius-full);
    background-color: var(--color-surface-raised);
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 600;
  }

  .wizard__step--active {
    border-color: var(--color-accent);
    background-color: var(--color-accent-soft);
    color: var(--color-text);
  }

  .wizard__step--active .wizard__step-number {
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
  }

  .wizard__step--done .wizard__step-number {
    background-color: var(--color-success-soft);
    color: var(--color-success);
  }

  .wizard__body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 220px;
  }

  .wizard__heading {
    margin: 0;
    font-size: var(--font-size-md);
  }

  .wizard__hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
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
    align-items: center;
  }

  .row__grow {
    flex: 1;
    min-width: 0;
  }

  .row input,
  .field input,
  .field select {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .radio-group {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .radio {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
    cursor: pointer;
  }

  .radio--selected {
    border-color: var(--color-accent);
    background-color: var(--color-accent-soft);
  }

  .radio__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .radio__title {
    font-size: var(--font-size-sm);
    font-weight: 500;
    color: var(--color-text);
  }

  .radio__description {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .subfields {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-5);
    border: var(--border-width) dashed var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
  }

  .empty__title {
    margin: 0;
    font-weight: 500;
  }

  .empty__description {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .summary {
    display: grid;
    grid-template-columns: minmax(140px, 220px) 1fr;
    gap: var(--space-2) var(--space-4);
    margin: 0;
    font-size: var(--font-size-sm);
  }

  .summary dt {
    color: var(--color-text-muted);
  }

  .summary dd {
    margin: 0;
    color: var(--color-text);
    font-weight: 500;
    word-break: break-word;
  }

  .wizard__note {
    margin: 0;
    padding: var(--space-3);
    border-left: 3px solid var(--color-accent);
    border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
    background-color: var(--color-accent-soft);
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .wizard__error {
    margin: 0;
    color: var(--color-danger);
    font-size: var(--font-size-sm);
  }

  .wizard__actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2);
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-border);
  }

  .wizard__actions-right {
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

  .button--ghost {
    border-color: transparent;
    background-color: transparent;
    color: var(--color-text-muted);
  }

  .button:disabled {
    border-color: var(--color-border-disabled);
    background-color: var(--color-surface-disabled);
    color: var(--color-text-disabled);
    cursor: not-allowed;
  }

  @media (max-width: 720px) {
    .summary {
      grid-template-columns: 1fr;
    }

    .row {
      flex-direction: column;
      align-items: stretch;
    }
  }
</style>
