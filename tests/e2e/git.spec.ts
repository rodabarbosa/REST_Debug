// req-0001 · RF-008 · CA-008 · CA-014 — Git panel in a plain browser.
//
// The core half of `CA-008` (the UI runner keeps accepting input) is proven by
// the Rust tests. This file proves the browser half: while a git operation is
// pending, the page still renders frames and accepts interaction. The mock
// adapter is intercepted on the wire to hold `gitCommit` open; the file on disk
// is never modified.

import { expect, test } from "@playwright/test";

import { dismissWizard, runWizard } from "./helpers";

test.describe("wave 4 — git", () => {
  // req-0001 · RF-008 · CA-014 — an uninitialised folder is reported to the user.
  test("a commit before the first run surfaces a tagged error", async ({ page }) => {
    await page.goto("/");
    await dismissWizard(page);

    await page.getByTestId("git-commit-message").fill("init");
    await page.getByTestId("git-commit").click();

    await expect(page.getByTestId("app-error")).toBeVisible();
  });

  // req-0001 · RF-008 · CA-014 — commit, pull and push succeed after first run.
  test("git operations succeed once the data root exists", async ({ page }) => {
    await page.goto("/");
    await runWizard(page);

    await page.getByTestId("git-commit-message").fill("e2e commit");
    await page.getByTestId("git-commit").click();
    await expect(page.getByTestId("git-result")).toContainText("commit-created");

    await page.getByTestId("git-pull").click();
    await expect(page.getByTestId("git-result")).toContainText("pull:");

    await page.getByTestId("git-push").click();
    await expect(page.getByTestId("git-result")).toContainText("push:");
  });

  // req-0001 · RF-008 · CA-008 — the UI thread is not blocked by a pending git op.
  test("the interface stays responsive while a git operation is pending", async ({ page }) => {
    // Shape of the gate installed by the intercepted module in the browser.
    type GatedWindow = Window & { __releaseGit?: () => void };

    await page.route(
      (url) => url.pathname.endsWith("/src/lib/api/mock-adapter.ts"),
      async (route) => {
        const response = await route.fetch();
        const body = await response.text();
        const marker = "async gitCommit(message) {";

        expect(body, "the mock adapter must expose a gitCommit method to defer").toContain(marker);

        await route.fulfill({
          response,
          contentType: "text/javascript",
          body: body.replace(
            marker,
            `${marker}\n    await new Promise((done) => { window.__releaseGit = done; });`,
          ),
        });
      },
    );

    await page.goto("/");
    await runWizard(page);

    await page.getByTestId("git-commit-message").fill("deferred commit");
    await page.getByTestId("git-commit").click();

    // The injected gate is really holding the operation open.
    await page.waitForFunction(() => typeof (window as GatedWindow).__releaseGit === "function");
    await expect(page.getByTestId("git-result")).not.toContainText("commit-created");

    // A frame must still be rendered while the operation is pending: this is
    // the browser half of CA-008, independent of the Rust runner test.
    const responsive = await page.evaluate(
      () =>
        new Promise<boolean>((resolve) => {
          const started = performance.now();
          const frame = requestAnimationFrame(() => resolve(performance.now() - started < 500));
          setTimeout(() => {
            cancelAnimationFrame(frame);
            resolve(false);
          }, 1000);
        }),
    );
    expect(responsive, "the page must render a frame while git is pending").toBe(true);

    // The shell also keeps accepting keyboard input while the promise is open.
    await page.getByTestId("git-commit-message").fill("still editable");
    await expect(page.getByTestId("git-commit-message")).toHaveValue("still editable");

    await page.evaluate(() => (window as GatedWindow).__releaseGit?.());
    await expect(page.getByTestId("git-result")).toContainText("commit-created");
  });

  // req-0002 · RF-011 · RN-026 · CA-031 (T-206) — without version control configured, the UI shows
  // version-control-unavailable (no false clean state) and remains responsive.
  test("git unavailable shows version-control-unavailable and UI remains responsive", async ({ page }) => {
    await page.goto("/");
    // No wizard — rootDir is null, so git is unavailable.
    await expect(page.getByTestId("persistence-state")).toHaveAttribute("data-state", "version-control-unavailable");

    // The UI is still responsive (can type and interact).
    await page.getByTestId("git-commit-message").fill("still works");
    await expect(page.getByTestId("git-commit-message")).toHaveValue("still works");
  });
});
