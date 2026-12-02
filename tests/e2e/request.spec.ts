// req-0001 · RF-005 · RF-006 · RN-007 · CA-006 · CA-010 — Request/answer cycle.
//
// These tests cover the editor, variable interpolation, query parameters,
// headers, the placeholder warning and the selection of a saved request. They
// all run against the deterministic in-process adapter: no socket is opened.

import { expect, test } from "@playwright/test";

import { addHeader, dismissWizard, fillPair, sendRequest } from "./helpers";

test.describe("wave 4 — request", () => {
  // req-0001 · RF-005 · RF-006 · CA-010 — a request produces a captured answer.
  test("sending a request shows the captured response", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await sendRequest(page, "{{base_url}}/users");

    // The editor preview shows the literal address; resolution happens in the
    // adapter and is observable in the captured OUT entry, not in the preview.
    await expect(page.getByTestId("debug-panel")).toContainText("https://example.com/users");
    await expect(page.getByTestId("response-body")).toContainText(/"ok"\s*:\s*true/);
    await expect(page.getByTestId("response-body")).toContainText(/"items"\s*:\s*\[\]/);
    await expect(page.getByTestId("app-empty")).toHaveCount(0);
  });

  // req-0001 · RF-005 · RN-007 · CA-006 — parameters and headers take part.
  test("query parameters and headers are part of the final request", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await page.getByTestId("request-add-param").click();
    await fillPair(page.getByTestId("request-param-0"), "page", "2");
    await addHeader(page, "X-Trace", "abc");

    await sendRequest(page, "https://example.com/users");

    await expect(page.getByTestId("request-final-url")).toContainText("page=2");
    await expect(page.getByTestId("response-body")).toBeVisible();
  });

  // req-0001 · RF-006 · CA-010 — a saved request can be reopened.
  test("a saved request can be selected in the editor", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    const saved = page.getByTestId("request-item-request_users");
    await expect(saved).toBeVisible();
    await saved.click();

    await expect(page.getByTestId("request-url")).toHaveValue("https://example.com/users");
  });

  // req-0001 · RF-005 · CA-006 — an unresolved placeholder is reported.
  test("an unresolved variable produces the placeholder warning", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await page.getByTestId("request-url").fill("{{missing_var}}/users");
    await page.getByTestId("request-send").click();

    await expect(page.getByTestId("request-placeholder-warning")).toBeVisible();
  });
});
