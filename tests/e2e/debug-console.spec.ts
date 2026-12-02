// req-0001 · RF-007 · RN-012 · RN-018 · CA-011 · CA-012 — Debug console.
//
// The console must show structured outgoing/incoming entries and stay operable
// (clear, filter, copy) without ever exposing a sensitive value.

import { expect, test } from "@playwright/test";

import { addHeader, dismissWizard, sendRequest } from "./helpers";

test.describe("wave 4 — debug console", () => {
  // req-0001 · RF-007 · RN-018 · CA-011 — filter and clear operate on the trail.
  test("the trail records both directions, filters and clears", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);
    await sendRequest(page, "https://example.com/users");

    const events = page.locator('[data-testid^="debug-event-"]:visible');
    await expect(events).toHaveCount(2);

    const select = page.getByTestId("debug-filter-direction");
    const options = await select.locator("option").evaluateAll((elements) =>
      elements.map((element) => ({
        value: (element as HTMLOptionElement).value,
        label: (element as HTMLOptionElement).textContent?.trim() ?? "",
      })),
    );
    const incoming = options.find(
      (option) =>
        /^(in|incoming|entrada)$/i.test(option.label) ||
        /^(in|incoming)$/i.test(option.value),
    );
    expect(incoming, "the direction filter must offer an incoming option").toBeDefined();
    await select.selectOption(incoming!.value);

    await expect(events).toHaveCount(1);
    await expect(events.first()).toContainText("200");

    await page.getByTestId("debug-clear").click();
    await expect(page.getByTestId("debug-no-events")).toBeVisible();
    await expect(events).toHaveCount(0);
  });

  // req-0001 · RF-007 · RN-018 · CA-011 — copy places the trail on the clipboard.
  test("copy places the trail in the clipboard", async ({ browser }) => {
    const context = await browser.newContext({
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const page = await context.newPage();

    await page.goto("/");
    await dismissWizard(page);
    await sendRequest(page, "https://example.com/users");

    await page.getByTestId("debug-copy").click();

    const copied = await page.evaluate(() => navigator.clipboard.readText());
    expect(copied).toContain("GET");
    expect(copied).toContain("https://example.com/users");

    await context.close();
  });

  // req-0001 · RF-007 · RN-012 · CA-012 — a sensitive value never reaches the trail.
  test("a sensitive value is redacted in the displayed entries", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);
    await addHeader(page, "Authorization", "{{token}}");
    await sendRequest(page, "https://example.com/users");

    const panel = page.getByTestId("debug-panel");

    // The header name is present, so the entry really carries the intercepted
    // header; only its secret value must be absent.
    await expect(panel).toContainText("Authorization");
    await expect(panel).not.toContainText("local-secret-token");
  });
});
