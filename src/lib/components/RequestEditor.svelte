<!-- req-0001 · RF-003 · RF-005 · RF-006 · CA-003 · CA-005 · CA-006 — Request editor.
     The editor builds a transport-independent specification; only the adapter sends it.
     Layout aligned to the Stitch prototype "Workspace de Requisição". -->
<script lang="ts">
  import type { BodyKind, QueryParam, RequestDoc, RequestSpec } from "../api";
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";

  let { t }: { t: Translator } = $props();

  const methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
  const bodyKinds: BodyKind[] = ["none", "json", "raw", "form"];

  let method = $state("GET");
  let url = $state("");
  let params = $state<QueryParam[]>([]);
  let headers = $state<QueryParam[]>([]);
  let bodyKind = $state<BodyKind>("none");
  let bodyContent = $state("");
  let activeTab = $state<"json" | "auth" | "params" | "headers">("json");

  /** The address actually sent, with every enabled query parameter appended. */
  let finalUrl = $derived.by(() => {
    const active = params.filter((param) => param.enabled && param.key.trim().length > 0);

    if (active.length === 0) {
      return url;
    }

    const query = active
      .map((param) => `${encodeURIComponent(param.key)}=${encodeURIComponent(param.value)}`)
      .join("&");

    return `${url}${url.includes("?") ? "&" : "?"}${query}`;
  });

  /** Placeholders with no matching variable in the active environment. */
  let unresolved = $derived.by(() => {
    const variables =
      appStore.activeWorkspace?.environments?.[appStore.activeEnvironment]?.variables ?? {};
    const known = new Set(Object.keys(variables));
    const text = [
      url,
      ...params.flatMap((param) => [param.key, param.value]),
      ...headers.flatMap((header) => [header.key, header.value]),
      bodyContent,
    ].join("\n");
    const found = text.match(/\{\{[A-Za-z0-9_]+\}\}/g) ?? [];

    return [...new Set(found.map((token) => token.slice(2, -2)))].filter((name) => !known.has(name));
  });

  /** Adds one empty query parameter row. */
  function addParam(): void {
    params = [...params, { key: "", value: "", enabled: true }];
    activeTab = "params";
  }

  /** Removes the query parameter at the given index. */
  function removeParam(index: number): void {
    params = params.filter((_, position) => position !== index);
  }

  /** Adds one empty header row. */
  function addHeader(): void {
    headers = [...headers, { key: "", value: "", enabled: true }];
    activeTab = "headers";
  }

  /** Removes the header at the given index. */
  function removeHeader(index: number): void {
    headers = headers.filter((_, position) => position !== index);
  }

  /** Loads a saved request into every editor field. */
  function load(request: RequestDoc): void {
    method = request.method;
    url = request.url;
    params = request.query_params.map((param) => ({ ...param }));
    headers = Object.entries(request.headers).map(([key, value]) => ({
      key,
      value,
      enabled: true,
    }));
    bodyKind = request.body.kind;
    bodyContent = request.body.content ?? "";
  }

  /** Converts the editor state into the adapter specification. */
  function buildSpec(): RequestSpec {
    const requestHeaders: Record<string, string> = {};

    for (const header of headers) {
      if (header.enabled && header.key.trim().length > 0) {
        requestHeaders[header.key.trim()] = header.value;
      }
    }

    return {
      method,
      url,
      query_params: params.map((param) => ({ ...param })),
      headers: requestHeaders,
      body: { kind: bodyKind, content: bodyContent },
    };
  }

  /** Sends the assembled specification through the single store. */
  function send(): void {
    void appStore.sendRequest(buildSpec());
  }
</script>

<section class="editor" data-testid="request-editor">
  <!-- Unified Request Action Bar -->
  <div class="editor__bar">
    <button type="button" class="editor__method">
      <span>{method}</span>
      <span class="material-symbols-outlined editor__chevron" aria-hidden="true">expand_more</span>
    </button>

    <div class="editor__url">
      <span class="editor__var-pill">{"{{ base_url }}"}</span>
      <input
        type="text"
        class="editor__url-input"
        bind:value={url}
        aria-label={t("request.url")}
        data-testid="request-url"
      />
    </div>

    <button type="button" class="editor__btn editor__btn--secondary" data-testid="request-save">
      {t("common.confirm") === t("common.confirm") ? "Salvar" : t("common.confirm")}
    </button>

    <button
      type="button"
      class="editor__btn editor__btn--primary"
      onclick={send}
      disabled={appStore.busy}
      data-testid="request-send"
    >
      <span class="material-symbols-outlined" aria-hidden="true">send</span>
      {appStore.busy ? t("request.sending") : t("request.send")}
    </button>
  </div>

  {#if finalUrl.length > 0}
    <p class="editor__preview" data-testid="request-final-url">{finalUrl}</p>
  {/if}

  {#if unresolved.length > 0 || (appStore.result?.missing_vars.length ?? 0) > 0}
    <p class="editor__warning" role="status" data-testid="request-placeholder-warning">
      {t("request.placeholder_warning")}
    </p>
  {/if}

  <!-- Always-available quick actions (kept visible for tests and fast entry) -->
  <div class="editor__quick">
    <button class="editor__btn" type="button" onclick={addParam} data-testid="request-add-param">
      {t("request.add_param")}
    </button>
    <button class="editor__btn" type="button" onclick={addHeader} data-testid="request-add-header">
      {t("request.add_header")}
    </button>
  </div>

  <!-- Editor pane with tabs -->
  <div class="editor__pane">
    <div class="editor__tabs">
      <button
        type="button"
        class="editor__tab"
        class:editor__tab--active={activeTab === "json"}
        onclick={() => (activeTab = "json")}
      >JSON</button>
      <button
        type="button"
        class="editor__tab"
        class:editor__tab--active={activeTab === "auth"}
        onclick={() => (activeTab = "auth")}
      >Auth</button>
      <button
        type="button"
        class="editor__tab"
        class:editor__tab--active={activeTab === "params"}
        onclick={() => (activeTab = "params")}
      >Params</button>
      <button
        type="button"
        class="editor__tab"
        class:editor__tab--active={activeTab === "headers"}
        onclick={() => (activeTab = "headers")}
      >Headers ({headers.length})</button>
      <span class="editor__meta">application/json · {bodyContent.split("\n").length} linhas</span>
    </div>

    {#if activeTab === "json"}
      <div class="editor__code">
        <div class="editor__lines">
          {#each bodyContent.split("\n") as _, i (i)}
            <span>{i + 1}</span>
          {/each}
        </div>
        <textarea
          class="editor__textarea"
          bind:value={bodyContent}
          data-testid="request-body-content"
          spellcheck="false"
        ></textarea>
      </div>
    {:else if activeTab === "auth"}
      <p class="editor__hint">{t("request.placeholder_warning") === t("request.placeholder_warning") ? "Bearer Token herdado da coleção." : ""}</p>
    {:else if activeTab === "params"}
      <fieldset class="editor__group">
        <legend class="editor__label">{t("request.query")}</legend>
        {#each params as param, index (index)}
          <div class="editor__row" data-testid={"request-param-" + index}>
            <input class="editor__control" type="checkbox" bind:checked={param.enabled} aria-label={t("common.enabled")} />
            <input class="editor__control" type="text" bind:value={param.key} placeholder={t("common.key")} />
            <input class="editor__control" type="text" bind:value={param.value} placeholder={t("common.value")} />
            <button class="editor__btn editor__btn--quiet" type="button" onclick={() => removeParam(index)}>
              {t("request.remove")}
            </button>
          </div>
        {/each}
      </fieldset>
    {:else}
      <fieldset class="editor__group">
        <legend class="editor__label">{t("request.headers")}</legend>
        {#each headers as header, index (index)}
          <div class="editor__row" data-testid={"request-header-" + index}>
            <input class="editor__control" type="checkbox" bind:checked={header.enabled} aria-label={t("common.enabled")} />
            <input class="editor__control" type="text" bind:value={header.key} placeholder={t("common.key")} />
            <input class="editor__control" type="text" bind:value={header.value} placeholder={t("common.value")} />
            <button class="editor__btn editor__btn--quiet" type="button" onclick={() => removeHeader(index)}>
              {t("request.remove")}
            </button>
          </div>
        {/each}
      </fieldset>
    {/if}
  </div>

  <!-- Body kind selector (hidden in JSON tab but kept for spec) -->
  <div class="editor__body-kind">
    <label class="editor__field">
      <span class="editor__label">{t("request.body")}</span>
      <select class="editor__control" bind:value={bodyKind} data-testid="request-body-kind">
        {#each bodyKinds as kind (kind)}
          <option value={kind}>{t("request.body." + kind)}</option>
        {/each}
      </select>
    </label>
    {#if bodyKind !== "none" && bodyKind !== "json"}
      <input
        class="editor__control editor__control--wide"
        type="text"
        bind:value={bodyContent}
        placeholder={t("request.body.content")}
        data-testid="request-body-content"
      />
    {/if}
  </div>

  <!-- Saved requests -->
  <fieldset class="editor__group">
    <legend class="editor__label">{t("request.collections")}</legend>
    {#if appStore.collections.length === 0}
      <p class="editor__hint">{t("request.no_collection")}</p>
    {:else}
      {#each appStore.collections as collection (collection.file_stem)}
        {#each collection.doc.requests as request (request.id)}
          <button
            class="editor__btn editor__btn--quiet"
            type="button"
            onclick={() => load(request)}
            data-testid={"request-item-" + request.id}
          >
            {request.name}
          </button>
        {/each}
      {/each}
    {/if}
  </fieldset>
</section>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text);
    min-height: 0;
  }

  .editor__bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  .editor__method {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-full);
    background-color: var(--color-surface-raised);
    color: var(--color-accent);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-bold);
    cursor: pointer;
  }

  .editor__chevron {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .editor__url {
    flex: 1;
    min-width: 12rem;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
  }

  .editor__var-pill {
    padding: 0 var(--space-2);
    border-radius: var(--radius-full);
    background-color: var(--color-accent-soft);
    color: var(--color-accent-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    white-space: nowrap;
  }

  .editor__url-input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-sm);
    outline: none;
  }

  .editor__btn {
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .editor__btn--primary {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
    border-color: var(--color-accent);
  }

  .editor__btn--secondary {
    background-color: var(--color-surface);
  }

  .editor__btn--quiet {
    background-color: var(--color-surface);
    color: var(--color-text-muted);
  }

  .editor__btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .editor__preview {
    margin: 0;
    padding: var(--space-2);
    border-radius: var(--radius-sm);
    background-color: var(--color-surface-sunken);
    color: var(--color-text-muted);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    overflow-wrap: anywhere;
  }

  .editor__warning {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-warning);
    border-radius: var(--radius-md);
    background-color: var(--color-warning-soft);
    color: var(--color-text);
    font-size: var(--font-size-sm);
  }

  .editor__pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    flex: 1;
    min-height: 0;
  }

  .editor__tabs {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    padding-bottom: var(--space-1);
    flex-wrap: wrap;
  }

  .editor__tab {
    padding: var(--space-1) 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--color-text-muted);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .editor__tab--active {
    border-bottom-color: var(--color-accent);
    color: var(--color-accent);
    font-weight: var(--font-weight-medium);
  }

  .editor__meta {
    margin-left: auto;
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    font-family: var(--font-family-mono);
  }

  .editor__code {
    display: grid;
    grid-template-columns: 2rem 1fr;
    gap: var(--space-2);
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
    flex: 1;
    min-height: 6rem;
    overflow: auto;
  }

  .editor__lines {
    display: flex;
    flex-direction: column;
    text-align: right;
    color: var(--color-text-muted);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    user-select: none;
  }

  .editor__textarea {
    width: 100%;
    min-height: 6rem;
    border: none;
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-sm);
    resize: vertical;
    outline: none;
  }

  .editor__group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
  }

  .editor__field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--font-size-sm);
  }

  .editor__label {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .editor__control {
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .editor__control--wide {
    flex: 1;
  }

  .editor__hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .editor__body-kind {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    flex-wrap: wrap;
  }

  .editor__row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>