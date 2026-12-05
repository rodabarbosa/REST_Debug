// req-0001 · RF-009 · CA-009 · CA-013 — Browser acceptance of the wave 0 foundation.
//
// The application must be verifiable in a plain browser, with no Tauri runtime:
// that is the verification condition contracted in `contract-0001` Section 1 and
// the reason the mock adapter exists.
//
// This file owns four observations:
//
//   1. the shell mounts in the browser, with no desktop IPC present;
//   2. a locale without a catalog falls back to English;
//   3. a KEY missing from a supported catalog falls back to English -- the
//      literal clause of `CA-009` ("the browser test observes the English text
//      for a key absent from a catalog");
//   4. light, dark and system are all reachable and applied -- the second
//      clause of `CA-013`.
//
// Observation 3 is the subtle one. A locale fallback and a key fallback are
// different behaviours, and a test that only exercises the first proves
// nothing about the second. The mechanism used here is network interception:
// the catalog module is served to the browser WITHOUT one key, while the file
// on disk keeps the complete key set. The static parity check
// (`npm run check:i18n`) therefore stays green -- it reads the disk, not the
// wire -- and the browser still sees a catalog with a hole in it.

import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { expect, test } from "@playwright/test";

import {
  CATALOG_DIR,
  ENGLISH_SUBTITLE,
  interceptCatalogWithout,
  KEPT_KEY,
  PORTUGUESE_NAVIGATION,
  PORTUGUESE_SUBTITLE,
  REMOVED_KEY,
  TITLE,
} from "./helpers";

test.describe("wave 0 — foundation", () => {
  // req-0001 · RF-009 · CA-009 — plain browser, no desktop IPC.
  test("the application mounts in the browser, with no Tauri runtime", async ({ page }) => {
    await page.goto("/");

    await expect(page.getByRole("heading", { name: TITLE })).toBeVisible();
    await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);
    await expect(page.getByTestId("app-empty")).toBeVisible();

    // The browser verification must not depend on the desktop shell: the
    // global objects the Tauri runtime installs must be absent.
    const tauriGlobals = await page.evaluate(() =>
      ["__TAURI__", "__TAURI_INTERNALS__"].filter((key) => key in window),
    );

    expect(tauriGlobals).toEqual([]);
  });

  // req-0001 · RF-009 · CA-009 — locale fallback.
  test("a locale without a catalog falls back to English", async ({ browser }) => {
    const context = await browser.newContext({ locale: "fr-FR" });
    const page = await context.newPage();

    await page.goto("/");
    await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);

    await context.close();
  });

  // req-0001 · RF-009 · CA-009 — key fallback, not locale fallback.
  test("a key missing from a supported catalog falls back to English", async ({ browser }) => {
    const context = await browser.newContext({ locale: "pt-BR" });
    const page = await context.newPage();

    const intercepted = await interceptCatalogWithout(page, "pt", REMOVED_KEY);

    await page.goto("/");

    // The interception must really have happened; otherwise the assertions
    // below would pass for the wrong reason.
    expect(intercepted()).toBeGreaterThan(0);

    // The key is absent from the Portuguese catalog: the interface must show
    // the English text, and not the key itself.
    await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);
    await expect(page.getByTestId("app-subtitle")).not.toHaveText(REMOVED_KEY);

    // The rest of the same catalog is untouched, so this is a KEY fallback and
    // not a locale fallback: a locale fallback would render English here too.
    await expect(page.locator("nav").getByText(PORTUGUESE_NAVIGATION)).toBeVisible();
    await expect(page.getByTestId("app-subtitle")).not.toHaveText(PORTUGUESE_SUBTITLE);

    await context.close();
  });

  // req-0001 · RF-009 · CA-009 — the disk keeps what the wire loses.
  test("the catalog on disk keeps every key", async () => {
    // The browser test must not weaken the static parity check: the served
    // catalog was incomplete, the stored one is not.
    const stored = JSON.parse(
      await readFile(join(CATALOG_DIR, "pt.json"), "utf8"),
    ) as Record<string, string>;

    expect(stored[REMOVED_KEY]).toBe(PORTUGUESE_SUBTITLE);
    expect(stored[KEPT_KEY]).toBe(PORTUGUESE_NAVIGATION);
  });

  // req-0001 · RF-007 · CA-013 — light, dark and system.
  test("light, dark and system are all reachable and applied", async ({ page }) => {
    // The operating-system preference is emulated so that the resolution of
    // the "system" mode does not depend on the machine that runs the suite.
    await page.emulateMedia({ colorScheme: "dark" });
    await page.goto("/");

    const root = page.locator("html");
    const switcher = page.getByTestId("theme-switch");

    // The default preference is "system", resolved against the emulated
    // operating system.
    await expect(root).toHaveAttribute("data-theme", "dark");

    await switcher.selectOption("light");
    await expect(root).toHaveAttribute("data-theme", "light");

    await switcher.selectOption("dark");
    await expect(root).toHaveAttribute("data-theme", "dark");

    await switcher.selectOption("system");
    await expect(root).toHaveAttribute("data-theme", "dark");

    // The selection survives a reload, because the preference is persisted.
    await page.reload();
    await expect(root).toHaveAttribute("data-theme", "dark");
    await expect(switcher).toHaveValue("system");
  });
});
