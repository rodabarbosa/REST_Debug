<!-- req-0001 · RF-006 · RN-015 · RN-016 · CA-006 — Response viewer.
     The body is always rendered as escaped text, never as markup. -->
<script lang="ts">
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";

  let { t }: { t: Translator } = $props();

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
</script>

<section class="viewer" data-testid="response-viewer">
  <h2 class="viewer__title">{t("response.title")}</h2>

  {#if appStore.sending}
    <div
      class="viewer__loading"
      role="status"
      aria-live="polite"
      data-testid="response-loading"
    >
      <span class="viewer__spinner" aria-hidden="true"></span>
      <span>{t("common.loading")}</span>
    </div>
  {:else if !appStore.result}
    <p class="viewer__empty" data-testid="response-empty">{t("response.no_response")}</p>
  {:else}
    <dl class="viewer__meta">
      <div class="viewer__pair">
        <dt class="viewer__label">{t("response.status")}</dt>
        <dd class="viewer__value">{appStore.result.response.status ?? t("debug.error")}</dd>
      </div>
      <div class="viewer__pair">
        <dt class="viewer__label">{t("response.elapsed")}</dt>
        <dd class="viewer__value">{appStore.result.response.elapsed_ms}</dd>
      </div>
    </dl>

    <div class="viewer__block">
      <h3 class="viewer__subtitle">{t("response.headers")}</h3>
      {#each Object.entries(appStore.result.response.headers) as [key, value] (key)}
        <p class="viewer__line"><span>{key}</span>: <span>{value}</span></p>
      {/each}
    </div>

    <div class="viewer__block">
      <h3 class="viewer__subtitle">{t("response.body")}</h3>
      <pre class="viewer__body" data-testid="response-body">{body}</pre>
    </div>
  {/if}
</section>

<style>
  .viewer {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text);
  }

  .viewer__title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
  }

  .viewer__subtitle {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
    color: var(--color-text-muted);
  }

  .viewer__empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  .viewer__loading {
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    padding: var(--space-6);
    color: var(--color-text-muted);
  }

  .viewer__spinner {
    width: var(--space-4);
    height: var(--space-4);
    border: var(--border-width) solid var(--color-border-control);
    border-top-color: var(--color-accent-text);
    border-radius: var(--radius-full);
    animation: viewer-spin 0.8s linear infinite;
  }

  @keyframes viewer-spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .viewer__spinner {
      animation: none;
    }
  }

  .viewer__meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
    margin: 0;
  }

  .viewer__pair {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .viewer__label {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .viewer__value {
    margin: 0;
    font-weight: var(--font-weight-medium);
  }

  .viewer__line {
    margin: 0;
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    overflow-wrap: anywhere;
  }

  .viewer__body {
    margin: 0;
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background-color: var(--color-code-bg);
    color: var(--color-text);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-sm);
    line-height: var(--line-height-relaxed);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
