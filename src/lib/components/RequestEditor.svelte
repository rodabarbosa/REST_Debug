<!-- req-0001 · RF-003 · RF-005 · RF-006 · CA-003 · CA-005 · CA-006 — Request editor.
     The editor builds a transport-independent specification; only the adapter sends it. -->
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
  }

  /** Removes the query parameter at the given index. */
  function removeParam(index: number): void {
    params = params.filter((_, position) => position !== index);
  }

  /** Adds one empty header row. */
  function addHeader(): void {
    headers = [...headers, { key: "", value: "", enabled: true }];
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
  <h2 class="editor__title">{t("request.title")}</h2>

  <div class="editor__row">
    <label class="editor__field">
      <span class="editor__label">{t("request.method")}</span>
      <select class="editor__control" bind:value={method}>
        {#each methods as option (option)}
          <option value={option}>{option}</option>
        {/each}
      </select>
    </label>

    <label class="editor__field editor__field--wide">
      <span class="editor__label">{t("request.url")}</span>
      <input class="editor__control" type="text" bind:value={url} data-testid="request-url" />
    </label>
  </div>

  {#if finalUrl.length > 0}
    <p class="editor__preview" data-testid="request-final-url">{finalUrl}</p>
  {/if}

  {#if unresolved.length > 0 || (appStore.result?.missing_vars.length ?? 0) > 0}
    <p class="editor__warning" role="status" data-testid="request-placeholder-warning">
      {t("request.placeholder_warning")}
    </p>
  {/if}

  <fieldset class="editor__group">
    <legend class="editor__label">{t("request.query")}</legend>
    {#each params as param, index (index)}
      <div class="editor__row" data-testid={"request-param-" + index}>
        <input class="editor__control" type="checkbox" bind:checked={param.enabled} aria-label={t("common.enabled")} />
        <input class="editor__control" type="text" bind:value={param.key} placeholder={t("common.key")} />
        <input class="editor__control" type="text" bind:value={param.value} placeholder={t("common.value")} />
        <button
          class="editor__button editor__button--quiet"
          type="button"
          onclick={() => removeParam(index)}
        >
          {t("request.remove")}
        </button>
      </div>
    {/each}
    <button class="editor__button" type="button" onclick={addParam} data-testid="request-add-param">
      {t("request.add_param")}
    </button>
  </fieldset>

  <fieldset class="editor__group">
    <legend class="editor__label">{t("request.headers")}</legend>
    {#each headers as header, index (index)}
      <div class="editor__row" data-testid={"request-header-" + index}>
        <input class="editor__control" type="checkbox" bind:checked={header.enabled} aria-label={t("common.enabled")} />
        <input class="editor__control" type="text" bind:value={header.key} placeholder={t("common.key")} />
        <input class="editor__control" type="text" bind:value={header.value} placeholder={t("common.value")} />
        <button
          class="editor__button editor__button--quiet"
          type="button"
          onclick={() => removeHeader(index)}
        >
          {t("request.remove")}
        </button>
      </div>
    {/each}
    <button class="editor__button" type="button" onclick={addHeader} data-testid="request-add-header">
      {t("request.add_header")}
    </button>
  </fieldset>

  <fieldset class="editor__group">
    <legend class="editor__label">{t("request.body")}</legend>
    <div class="editor__row">
      <select class="editor__control" bind:value={bodyKind} data-testid="request-body-kind">
        {#each bodyKinds as kind (kind)}
          <option value={kind}>{t("request.body." + kind)}</option>
        {/each}
      </select>
      {#if bodyKind !== "none"}
        <input
          class="editor__control editor__control--wide"
          type="text"
          bind:value={bodyContent}
          placeholder={t("request.body.content")}
          data-testid="request-body-content"
        />
      {/if}
    </div>
  </fieldset>

  <fieldset class="editor__group">
    <legend class="editor__label">{t("request.collections")}</legend>
    {#if appStore.collections.length === 0}
      <p class="editor__hint">{t("request.no_collection")}</p>
    {:else}
      {#each appStore.collections as collection (collection.file_stem)}
        {#each collection.doc.requests as request (request.id)}
          <button
            class="editor__button editor__button--quiet"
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

  <button
    class="editor__button editor__button--primary"
    type="button"
    onclick={send}
    disabled={appStore.busy}
    data-testid="request-send"
  >
    {appStore.busy ? t("request.sending") : t("request.send")}
  </button>
</section>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text);
  }

  .editor__title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
  }

  .editor__row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .editor__field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .editor__field--wide {
    flex: 1;
    min-width: var(--space-9);
  }

  .editor__label {
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
    color: var(--color-text-muted);
  }

  .editor__control {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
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

  .editor__control:focus-visible,
  .editor__button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus-ring);
    outline-offset: var(--focus-ring-offset);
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
  }

  .editor__group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
  }

  .editor__hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .editor__button {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .editor__button--quiet {
    background-color: var(--color-surface);
    color: var(--color-text-muted);
  }

  .editor__button--primary {
    align-self: flex-start;
    border-color: var(--color-accent);
    background-color: var(--color-accent);
    color: var(--color-text-on-accent);
    font-weight: var(--font-weight-medium);
  }

  .editor__button:disabled {
    border-color: var(--color-border-disabled);
    background-color: var(--color-surface-disabled);
    color: var(--color-text-disabled);
    cursor: not-allowed;
  }
</style>
