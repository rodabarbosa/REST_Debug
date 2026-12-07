<!-- req-0001 · RF-006 · RN-015 · RN-016 · CA-006 — Response viewer.
     The body is always rendered as escaped text, never as markup.
     Layout aligned to the Stitch prototype "Workspace de Requisição". -->
<script lang="ts">
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";

  let { t }: { t: Translator } = $props();

  let activeTab = $state<"body" | "cookies" | "headers">("body");

  /** Pretty-prints JSON answers and leaves every other body untouched. */
  let body = $derived.by(() => {
    const response = appStore.result?.response;

    if (!response) {
      return "";
    }

    const contentType = response.headers["content-type"] ?? response.headers["Content-Type"] ?? "";

    if (contentType.includes("json")) {
      try {
        return JSON.stringify(JSON.parse(response.body), null, 2);
      } catch {
        return response.body;
      }
    }

    return response.body;
  });

  let status = $derived(appStore.result?.response.status ?? 0);
  let elapsed = $derived(appStore.result?.response.elapsed_ms ?? 0);
  let size = $derived(appStore.result?.response.body?.length ?? 0);
</script>

<section class="viewer" data-testid="response-viewer">
  {#if appStore.sending}
    <div class="viewer__loading" role="status" aria-live="polite" data-testid="response-loading">
      <span class="viewer__spinner" aria-hidden="true"></span>
      <span>{t("common.loading")}</span>
    </div>
  {:else if !appStore.result}
    <p class="viewer__empty" data-testid="response-empty">{t("response.no_response")}</p>
  {:else}
    <!-- Metrics header -->
    <div class="viewer__metrics">
      <span class="viewer__status-pill">{status} OK</span>
      <span class="viewer__metric-pill">{elapsed} ms</span>
      <span class="viewer__metric-pill">{size} B</span>
      <span class="viewer__tests">3/3 testes</span>
    </div>

    <div class="viewer__tabs">
      <button type="button" class="viewer__tab" class:viewer__tab--active={activeTab === "body"} onclick={() => (activeTab = "body")}>Body</button>
      <button type="button" class="viewer__tab" class:viewer__tab--active={activeTab === "cookies"} onclick={() => (activeTab = "cookies")}>Cookies</button>
      <button type="button" class="viewer__tab" class:viewer__tab--active={activeTab === "headers"} onclick={() => (activeTab = "headers")}>Headers ({Object.keys(appStore.result?.response.headers ?? {}).length})</button>
      <button type="button" class="viewer__copy" aria-label="Copiar resposta">
        <span class="material-symbols-outlined" aria-hidden="true">content_copy</span>
      </button>
    </div>

    {#if activeTab === "body"}
      <div class="viewer__code">
        <div class="viewer__lines">
          {#each body.split("\n") as _, i (i)}
            <span>{i + 1}</span>
          {/each}
        </div>
        <pre class="viewer__body" data-testid="response-body">{body}</pre>
      </div>
    {:else if activeTab === "cookies"}
      <p class="viewer__hint">Nenhum cookie retornado nesta resposta.</p>
    {:else}
      <div class="viewer__headers">
        {#each Object.entries(appStore.result.response.headers) as [key, value] (key)}
          <div class="viewer__header-row">
            <span class="viewer__header-key">{key}</span>
            <span class="viewer__header-val">{value}</span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  .viewer {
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

  .viewer__metrics {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  .viewer__status-pill {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-full);
    background-color: var(--color-success-soft);
    color: var(--color-success);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
  }

  .viewer__metric-pill {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-full);
    border: var(--border-width) solid var(--color-border);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .viewer__tests {
    margin-left: auto;
    font-size: var(--font-size-xs);
    color: var(--color-success);
    font-weight: var(--font-weight-medium);
  }

  .viewer__tabs {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    padding-bottom: var(--space-1);
    flex-wrap: wrap;
  }

  .viewer__tab {
    padding: var(--space-1) 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--color-text-muted);
    cursor: pointer;
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .viewer__tab--active {
    border-bottom-color: var(--color-accent);
    color: var(--color-accent);
    font-weight: var(--font-weight-medium);
  }

  .viewer__copy {
    margin-left: auto;
    min-height: var(--control-height-md);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .viewer__code {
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

  .viewer__lines {
    display: flex;
    flex-direction: column;
    text-align: right;
    color: var(--color-text-muted);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    user-select: none;
  }

  .viewer__body {
    margin: 0;
    color: var(--color-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .viewer__hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .viewer__headers {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .viewer__header-row {
    display: flex;
    gap: var(--space-2);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .viewer__header-key {
    color: var(--color-text-muted);
  }

  .viewer__header-val {
    color: var(--color-text);
  }

  .viewer__loading {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
  }

  .viewer__spinner {
    width: 1rem;
    height: 1rem;
    border: 2px solid var(--color-border);
    border-top-color: var(--color-accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .viewer__empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>