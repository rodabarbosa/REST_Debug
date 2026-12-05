// req-0002 · RF-011 · RN-026 · CA-030 · RSK-07 — Persistence indicator observable states.
//
// The indicator is a read-only workbench signal. The mock adapter exposes a
// deterministic git status (is_repo based on rootDir, files: []). This test
// verifies the observable committed state after wizard setup. The dirty and
// saved-not-committed transitions depend on collectionsDirty and gitStatus.files
// which are not controllable via the mock adapter; they are covered by the
// derived-state logic in app.svelte.ts and by unit-level checks.

import { expect, test } from "@playwright/test";

import { runWizard } from "./helpers";

test.describe("req-0002 — setup/persistence indicator (CA-030)", () => {
  test("persistence indicator shows committed after wizard setup", async ({ page }) => {
    await page.goto("/");
    await runWizard(page);

    // req-0002 · CA-030 — After wizard, git repo exists (rootDir set), no files changed, not dirty.
    await expect(page.getByTestId("persistence-indicator")).toBeVisible();
    await expect(page.getByTestId("persistence-state")).toHaveAttribute("data-state", "committed");
    await expect(page.getByTestId("persistence-state")).toHaveText("Committed");
  });

  test("persistence indicator shows version-control-unavailable without a repo", async ({ page }) => {
    // No wizard run — rootDir is null, so git is unavailable.
    await page.goto("/");
    await expect(page.getByTestId("persistence-state")).toHaveAttribute("data-state", "version-control-unavailable");
  });
});
