// req-0001 · RF-009 — Vite configuration of the frontend.
//
// The dev server listens on the fixed port that the desktop shell expects
// (`build.devUrl` of `src-tauri/tauri.conf.json`) and on the loopback
// interface only.

import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

/** Port of the development server, contracted by the desktop shell. */
export const DEV_PORT = 1420;

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: DEV_PORT,
    strictPort: true,
    headers: {
      "Cache-Control": "no-store",
    },
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
