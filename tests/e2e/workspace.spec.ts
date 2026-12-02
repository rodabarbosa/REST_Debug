// req-0001 · RF-002 · RF-004 · CA-003 · CA-005 — Workspace and environment switching.
//
// The workspace switcher is driven through its stable test ids: the add form,
// the resulting list entry and the environment selector. No backend is present.

import { expect, test } from "@playwright/test";

import { dismissWizard } from "./helpers";

test.describe("wave 4 — workspace", () => {
  // req-0001 · RF-002 · CA-003 — a workspace can be added from the browser.
  test("a new workspace is added and listed", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await expect(page.getByTestId("workspace-list")).toContainText("Core API");

    await page.getByTestId("workspace-add-toggle").click();
    await expect(page.getByTestId("workspace-add-form")).toBeVisible();

    await page.getByTestId("workspace-add-name").fill("Second API");
    await page.getByTestId("workspace-add-description").fill("Added by the browser suite");
    await page.getByTestId("workspace-add-base-url").fill("https://api.example.test");
    await page.getByTestId("workspace-add-confirm").click();

    await expect(page.getByTestId("workspace-list")).toContainText("Second API");
    await expect(page.getByTestId("app-error")).toHaveCount(0);
  });

  // req-0001 · RF-002 · RF-004 · CA-003 — an added workspace can be activated.
  test("an added workspace can be activated and keeps an environment", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await page.getByTestId("workspace-add-toggle").click();
    await page.getByTestId("workspace-add-name").fill("Switch Target");
    await page.getByTestId("workspace-add-base-url").fill("https://switch.example.test");
    await page.getByTestId("workspace-add-confirm").click();

    const added = page.getByTestId("workspace-ws_2");
    await expect(added).toContainText("Switch Target");
    await added.click();

    await expect(page.getByTestId("app-error")).toHaveCount(0);
    await expect(page.getByTestId("workspace-environment-field")).toBeVisible();
    await expect(page.getByTestId("environment-switch")).toBeVisible();

    await page.getByTestId("environment-switch").selectOption("dev");
    await expect(page.getByTestId("app-error")).toHaveCount(0);
  });
});
