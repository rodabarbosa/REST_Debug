// req-0001 · RF-007 · CA-007 · CA-009 · CA-013 — Theme and internationalisation.
//
// Theme selection is observable through the `data-theme` attribute of the root
// element and survives a reload. The i18n observations complement the smoke
// spec: they prove a locale fallback and a key fallback are distinct paths.

import { expect, test } from "@playwright/test";

import {
  ENGLISH_SUBTITLE,
  interceptCatalogWithout,
  PORTUGUESE_NAVIGATION,
  REMOVED_KEY,
} from "./helpers";

test.describe("wave 4 — theme and i18n", () => {
  // req-0001 · RF-007 · CA-007 — the theme is selectable and persistent.
  test("theme selection is applied and survives a reload", async ({ page }) => {
    await page.emulateMedia({ colorScheme: "light" });
    await page.goto("/");

    const root = page.locator("html");
    const switcher = page.getByTestId("theme-switch");

    await expect(root).toHaveAttribute("data-theme", "light");

    await switcher.selectOption("dark");
    await expect(root).toHaveAttribute("data-theme", "dark");

    await page.reload();
    await expect(root).toHaveAttribute("data-theme", "dark");
    await expect(switcher).toHaveValue("dark");
  });

  // req-0001 · RF-009 · CA-009 — unsupported locale resolves to the English catalog.
  test("an unsupported locale falls back to English", async ({ browser }) => {
    const context = await browser.newContext({ locale: "fr-FR" });
    const page = await context.newPage();

    await page.goto("/");
    await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);

    await context.close();
  });

  // req-0001 · RF-009 · CA-009 — missing key resolves to English, other keys do not.
  test("a missing key falls back to English while other keys stay localized", async ({ browser }) => {
    const context = await browser.newContext({ locale: "pt-BR" });
    const page = await context.newPage();
    const intercepted = await interceptCatalogWithout(page, "pt", REMOVED_KEY);

    await page.goto("/");

    expect(intercepted()).toBeGreaterThan(0);
    await expect(page.getByTestId("app-subtitle")).toHaveText(ENGLISH_SUBTITLE);
    await expect(page.locator("nav").getByText(PORTUGUESE_NAVIGATION)).toBeVisible();

    await context.close();
  });
});
