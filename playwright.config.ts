// req-0001 · RF-001..RF-009 — Configuration of the browser acceptance tests.
//
// The tests run against the Vite development server, exactly like the desktop
// shell does during development.

import { defineConfig } from "@playwright/test";

/** Port of the Vite development server. */
export const DEV_PORT = 1420;

/** Base URL of the application under test. */
export const BASE_URL = `http://127.0.0.1:${DEV_PORT}`;

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  reporter: "list",
  use: {
    baseURL: BASE_URL,
    trace: "on-first-retry",
  },
  projects: [
    {
      name: "chromium",
      use: {
        browserName: "chromium",
        viewport: { width: 1280, height: 800 },
      },
    },
  ],
  webServer: {
    command: "npm run dev",
    url: BASE_URL,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
