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

  // req-0002 · RF-010 · RF-011 · CA-015 — after setup the workbench shows the bound workspace and active version-control state.
  test("setup binds workspace and shows active workspace and version control state", async ({ page }) => {
    await page.goto("/");
    await runWizard(page);

    await expect(page.getByTestId("wizard")).toHaveCount(0);
    await expect(page.getByTestId("workbench-workspace")).toContainText("E2E Workspace");
    await expect(page.getByTestId("workbench-git-status")).toBeVisible();
    await expect(page.getByTestId("workbench-git-status")).toContainText("main");
    await expect(page.getByTestId("persistence-indicator")).toBeVisible();
    await expect(page.getByTestId("persistence-state")).toHaveAttribute("data-state", "committed");
    await expect(page.getByTestId("app-error")).toHaveCount(0);
  });

  // req-0002 · RF-022 · RN-023 · CA-029 — after setup completes the wizard is not shown again (no forced re-entry / no second setup).
  test("after setup the wizard is not re-opened and the bound workspace remains selected", async ({ page }) => {
    await page.goto("/");
    await runWizard(page);

    await expect(page.getByTestId("wizard")).toHaveCount(0);
    await expect(page.getByTestId("workbench-workspace")).toContainText("E2E Workspace");

    // Navigation within the SPA must not resurrect the first-run wizard.
    await page.getByRole("button", { name: "Workspaces" }).click();
    await expect(page.getByTestId("wizard")).toHaveCount(0);
    await expect(page.getByTestId("workbench-workspace")).toContainText("E2E Workspace");
    await expect(page.getByTestId("workspace-list")).toContainText("E2E Workspace");
  });

  // req-0002 · RF-010 · RN-027 · CA-017 — invalid endpoint input is refused by the wizard before advancing.
  test("invalid endpoint address is refused and the wizard does not advance", async ({ page }) => {
    await page.goto("/");

    const wizard = page.getByTestId("wizard");
    await expect(wizard).toBeVisible();

    // Step 0: root dir
    await page.getByTestId("wizard-root-dir").fill("tmp/e2e-data");
    await page.getByTestId("wizard-next").click();

    // Step 1: git (skip)
    await page.getByTestId("wizard-next").click();

    // Step 2: endpoint with invalid URL (no http/https)
    const addEndpoint = page.getByTestId("wizard-add-endpoint");
    if (await addEndpoint.isVisible().catch(() => false)) {
      // ensure there is a row
      const first = page.getByTestId("wizard-endpoint-url-0");
      if ((await first.count()) === 0) {
        await addEndpoint.click();
      }
    }
    await page.getByTestId("wizard-endpoint-label-0").fill("Bad");
    await page.getByTestId("wizard-endpoint-url-0").fill("ftp://not-allowed");
    await page.getByTestId("wizard-next").click();

    // Must stay on the endpoints step and show a local validation error.
    await expect(page.getByTestId("wizard-local-error")).toBeVisible();
    await expect(page.getByTestId("wizard-endpoint-url-0")).toBeVisible();
    await expect(page.getByTestId("wizard-finish")).toHaveCount(0);
  });

  // req-0002 · RF-022 · RN-023 · CA-029 (T-202) — when a config already exists (first_run=false),
  // the wizard is not forced and the existing workspace binding is shown.
  test("existing config does not force the wizard and shows the bound workspace", async ({ page }) => {
    await page.route(
      (url) => url.pathname.endsWith("/src/lib/api/mock-adapter.ts"),
      async (route) => {
        const response = await route.fetch();
        const body = await response.text();
        const injected = body.replace(
          "rootDir: null,",
          "rootDir: \"/data/existing\",",
        );
        await route.fulfill({ response, contentType: "text/javascript", body: injected });
      },
    );

    await page.goto("/");

    // Wizard must not be forced when config exists.
    await expect(page.getByTestId("wizard")).toHaveCount(0);
    // Existing workspace binding is visible in the workbench.
    await expect(page.getByTestId("workbench-workspace")).toContainText("Core API");
    await expect(page.getByTestId("workspace-list")).toContainText("Core API");
    await expect(page.getByTestId("app-error")).toHaveCount(0);
  });
});
