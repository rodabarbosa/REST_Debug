// req-0001 · RF-001..RF-009 · CA-001..CA-014 — Shared browser acceptance helpers.
//
// These helpers are deliberately free of assertions about business rules: they
// only drive the rendered surface through its stable `data-testid` contract.
// Each spec states the observation it owns.

import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, type Page, type Route } from "@playwright/test";

/** Root of the repository, resolved from this file. */
export const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

/** Directory that holds the locale catalogs. */
export const CATALOG_DIR = join(REPO_ROOT, "src", "lib", "i18n");

/** The product name, identical in every catalog. */
export const TITLE = "REST Debug";

/** The subtitle of the English catalog. */
export const ENGLISH_SUBTITLE = "Explore, test and debug your APIs";

/** The subtitle of the Portuguese catalog. */
export const PORTUGUESE_SUBTITLE = "Explore, teste e depure suas APIs";

/** A navigation entry of the Portuguese catalog. */
export const PORTUGUESE_NAVIGATION = "Espaços de trabalho";

/** The key removed from the Portuguese catalog during the key-fallback test. */
export const REMOVED_KEY = "app.subtitle";

/** The navigation key kept in the Portuguese catalog during the same test. */
export const KEPT_KEY = "nav.workspaces";

/**
 * Extracts the JSON object of an intercepted catalog module.
 *
 * On the Vite development server a JSON import is served as an ES module
 * (`export default { … }`), not as raw JSON. The payload is located by its
 * braces instead of by a hard-coded wrapper, so the helper survives a change
 * of whitespace or key order in the module the server produces.
 *
 * @param moduleBody the body of the intercepted module.
 * @returns the catalog carried by the module.
 */
export function extractCatalog(moduleBody: string): Record<string, string> {
  const start = moduleBody.indexOf("{");
  const end = moduleBody.lastIndexOf("}");

  if (start < 0 || end <= start) {
    throw new Error(`the intercepted catalog module carries no JSON object: ${moduleBody}`);
  }

  return JSON.parse(moduleBody.slice(start, end + 1)) as Record<string, string>;
}

/**
 * Serves the Portuguese catalog without one key.
 *
 * @param route the intercepted request.
 * @param removedKey the key to drop from the served catalog.
 */
export async function serveCatalogWithout(route: Route, removedKey: string): Promise<void> {
  const response = await route.fetch();
  const catalog = extractCatalog(await response.text());

  delete catalog[removedKey];

  await route.fulfill({
    response,
    contentType: "text/javascript",
    body: `export default ${JSON.stringify(catalog, null, 2)};\n`,
  });
}

/**
 * Intercepts the catalog module of a locale.
 *
 * @param page the page to intercept on.
 * @param locale the locale whose catalog is intercepted.
 * @param removedKey the key to drop from the served catalog.
 * @returns the number of intercepted requests.
 */
export async function interceptCatalogWithout(
  page: Page,
  locale: string,
  removedKey: string,
): Promise<() => number> {
  let intercepted = 0;

  await page.route(
    (url) => url.pathname.endsWith(`/src/lib/i18n/${locale}.json`),
    async (route) => {
      intercepted += 1;
      await serveCatalogWithout(route, removedKey);
    },
  );

  return () => intercepted;
}

/**
 * Dismisses the first-run wizard when the page presents it.
 *
 * @param page the page already navigated to the application.
 */
export async function dismissWizard(page: Page): Promise<void> {
  const wizard = page.getByTestId("wizard");

  if ((await wizard.count()) === 0) {
    return;
  }

  await expect(wizard).toBeVisible();
  await page.getByTestId("wizard-skip").click();
  await expect(wizard).toHaveCount(0);
}

/**
 * Walks the guided first run to completion.
 *
 * The wizard renders step-scoped controls, so every known field is filled when
 * it becomes visible and the walk advances until the finish button appears.
 * The bound prevents a silent infinite loop if a step cannot be completed.
 *
 * @param page the page already navigated to the application.
 */
export async function runWizard(page: Page): Promise<void> {
  const wizard = page.getByTestId("wizard");
  await expect(wizard).toBeVisible();

  const fillIfVisible = async (id: string, value: string): Promise<void> => {
    const control = page.getByTestId(id);

    if ((await control.count()) === 0 || !(await control.isVisible())) {
      return;
    }

    await control.fill(value);
  };

  for (let step = 0; step < 8; step += 1) {
    await fillIfVisible("wizard-root-dir", "tmp/e2e-data");
    await fillIfVisible("wizard-workspace-name", "E2E Workspace");
    await fillIfVisible("wizard-workspace-description", "Created by the acceptance suite");
    await fillIfVisible("wizard-env-name", "QA");
    await fillIfVisible("wizard-base-url-var", "base_url");
    await fillIfVisible("wizard-endpoint-label-0", "QA API");
    await fillIfVisible("wizard-endpoint-url-0", "https://example.com");

    const addEndpoint = page.getByTestId("wizard-add-endpoint");
    const firstEndpoint = page.getByTestId("wizard-endpoint-url-0");

    if (
      (await addEndpoint.isVisible().catch(() => false)) &&
      (await firstEndpoint.count()) === 0
    ) {
      await addEndpoint.click();
      await fillIfVisible("wizard-endpoint-label-0", "QA API");
      await fillIfVisible("wizard-endpoint-url-0", "https://example.com");
    }

    const finish = page.getByTestId("wizard-finish");

    if (await finish.isVisible().catch(() => false)) {
      await finish.click();
      await expect(wizard).toHaveCount(0);
      return;
    }

    const next = page.getByTestId("wizard-next");

    if (!(await next.isVisible().catch(() => false))) {
      break;
    }

    await next.click();
  }

  throw new Error("the guided wizard did not reach its finish step");
}

/**
 * Sends a request through the editor and waits for the captured answer.
 *
 * @param page the page already navigated to the application.
 * @param url the address to put in the editor.
 */
export async function sendRequest(page: Page, url: string): Promise<void> {
  await page.getByTestId("request-url").fill(url);
  await page.getByTestId("request-send").click();
  await expect(page.getByTestId("response-body")).toBeVisible();
}

/**
 * Fills the two text inputs of a key/value row, ignoring its enable checkbox.
 *
 * @param row the locator of the row that holds the inputs.
 * @param key the key to type.
 * @param value the value to type.
 */
export async function fillPair(
  row: ReturnType<Page["getByTestId"]>,
  key: string,
  value: string,
): Promise<void> {
  const inputs = row.locator("input:not([type='checkbox'])");
  await inputs.nth(0).fill(key);
  await inputs.nth(1).fill(value);
}

/**
 * Adds a header to the editor.
 *
 * @param page the page already navigated to the application.
 * @param key the header name.
 * @param value the header value.
 */
export async function addHeader(page: Page, key: string, value: string): Promise<void> {
  await page.getByTestId("request-add-header").click();
  await fillPair(page.getByTestId("request-header-0"), key, value);
}
