// req-0001 · RF-001 · RN-001 · CA-001 · CA-002 — Guided first run in a plain browser.
//
// The wizard is the first surface a user meets. These tests prove it is
// reachable, skippable and able to leave the first-run state through the same
// mock adapter the rest of the suite uses.

import { expect, test } from "@playwright/test";

import { dismissWizard, runWizard } from "./helpers";

test.describe("wave 4 — wizard", () => {
  // req-0001 · RF-001 · CA-001 — the guided surface is present on first run.
  test("the first run presents the guided wizard", async ({ page }) => {
    await page.goto("/");

    const wizard = page.getByTestId("wizard");
    await expect(wizard).toBeVisible();
    await expect(page.getByTestId("wizard-steps")).toBeVisible();
    await expect(page.getByTestId("wizard-next")).toBeVisible();
    await expect(page.getByTestId("wizard-skip")).toBeVisible();
  });

  // req-0001 · RF-001 · CA-001 — the wizard can be dismissed.
  test("the first run can be skipped", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await expect(page.getByTestId("wizard")).toHaveCount(0);
    await expect(page.getByTestId("app-empty")).toBeVisible();
  });

  // req-0001 · RF-001 · RN-001 · CA-002 — completing the wizard creates a workspace.
  test("the guided wizard creates a workspace and leaves the first run", async ({ page }) => {
    await page.goto("/");
    await runWizard(page);

    await expect(page.getByTestId("wizard")).toHaveCount(0);
    await expect(page.getByTestId("workspace-list")).toContainText("E2E Workspace");
    await expect(page.getByTestId("app-error")).toHaveCount(0);
  });
});
