<!-- req-0001 · RF-007 · RN-017 · RN-018 · CA-007 — Activity console.
     Sensitive values are masked at capture and again before render/copy. -->
<script lang="ts">
  import type { DebugEvent } from "../api";
  import type { Translator } from "../i18n";
  import { appStore } from "../stores/app.svelte.js";
  import { redactTrail, redactValue } from "../trail-redaction";

  let { t }: { t: Translator } = $props();

  let filter = $state("");
  let direction = $state<"all" | "OUT" | "IN">("all");
  let copied = $state(false);

  /** Events matching the selected direction and the free-text filter. */
  let visible = $derived.by(() => {
    const needle = filter.trim().toLowerCase();

    return appStore.events.filter(
      (event) =>
        (direction === "all" || event.direction === direction) &&
        (needle.length === 0 || JSON.stringify(event).toLowerCase().includes(needle)),
    );
  });

  /** Masks credential patterns and every known secret with the catalog marker. */
  function redact(value: string | undefined | null): string {
    let text = redactValue(value ?? "");

    for (const secret of appStore.secrets) {
      if (secret.length > 0) {
        text = text.split(secret).join(t("debug.redacted"));
      }
    }

    return text;
  }

  /** Copies the full trail; a denied clipboard is not an application error. */
  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(JSON.stringify(redactTrail(appStore.events), null, 2));
      copied = true;
    } catch {
      copied = false;
    }
  }

  /** Removes the whole trail through the adapter. */
  function clear(): void {
    void appStore.clearEvents();
    copied = false;
  }

  /** Human-readable detail line of one event. */
  function detail(event: DebugEvent): string {
    if (event.direction === "OUT") {
      return `${event.method ?? ""} ${redact(event.url)}`.trim();
    }

    return `${event.status ?? t("debug.error")} ${redact(event.error ?? "")}`.trim();
  }
</script>

<section class="console" data-testid="debug-panel">
  <div class="console__header">
    <h2 class="console__title">{t("debug.title")}</h2>
    <div class="console__actions">
      <button class="console__button" type="button" onclick={copy} data-testid="debug-copy">
        {copied ? t("debug.copied") : t("debug.copy")}
      </button>
      <button class="console__button" type="button" onclick={clear} data-testid="debug-clear">
        {t("debug.clear")}
      </button>
    </div>
  </div>

  <div class="console__filters">
    <label class="console__field">
      <span class="console__label">{t("debug.filter")}</span>
      <select class="console__control" bind:value={direction} data-testid="debug-filter-direction">
        <option value="all">{t("debug.filter.all")}</option>
        <option value="OUT">{t("debug.filter.out")}</option>
        <option value="IN">{t("debug.filter.in")}</option>
      </select>
    </label>
    <label class="console__field console__field--wide">
      <span class="console__label">{t("common.filter")}</span>
      <input
        class="console__control"
        type="text"
        bind:value={filter}
        placeholder={t("debug.filter.placeholder")}
        data-testid="debug-filter"
      />
    </label>
  </div>

  {#if visible.length === 0}
    <p class="console__empty" data-testid="debug-no-events">{t("debug.no_events")}</p>
  {:else}
    <ul class="console__list">
      {#each visible as event, index (index)}
        <li class="console__event" data-testid={"debug-event-" + index}>
          <div class="console__meta">
            <span class="console__direction">{event.direction}</span>
            <span class="console__time">{event.timestamp_ms}</span>
            <span class="console__detail">{detail(event)}</span>
            {#if event.elapsed_ms !== undefined}
              <span class="console__elapsed">{event.elapsed_ms}</span>
            {/if}
          </div>
          {#if event.headers && Object.keys(event.headers).length > 0}
            <pre class="console__body" data-testid={"debug-headers-" + index}>{redact(JSON.stringify(event.headers, null, 2))}</pre>
          {/if}
          {#if event.body}
            <pre class="console__body" data-testid={"debug-body-" + index}>{redact(event.body)}</pre>
          {/if}
          {#if event.error}
            <p class="console__error">{redact(event.error)}</p>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .console {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background-color: var(--color-surface);
    color: var(--color-text);
  }

  .console__header,
  .console__actions,
  .console__filters,
  .console__meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .console__header {
    justify-content: space-between;
  }

  .console__title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
  }

  .console__field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .console__field--wide {
    flex: 1;
  }

  .console__label {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .console__control,
  .console__button {
    min-height: var(--control-height-md);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border-control);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-raised);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-sm);
  }

  .console__button {
    cursor: pointer;
  }

  .console__control:focus-visible,
  .console__button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus-ring);
    outline-offset: var(--focus-ring-offset);
  }

  .console__empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  .console__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .console__event {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background-color: var(--color-surface-sunken);
  }

  .console__direction {
    font-weight: var(--font-weight-bold);
  }

  .console__time,
  .console__elapsed {
    color: var(--color-text-muted);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

  .console__detail {
    flex: 1;
    overflow-wrap: anywhere;
  }

  .console__body {
    margin: 0;
    padding: var(--space-2);
    border-radius: var(--radius-sm);
    background-color: var(--color-code-bg);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .console__error {
    margin: 0;
    color: var(--color-danger);
  }
</style>
