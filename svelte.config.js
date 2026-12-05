// req-0001 · RF-009 — Svelte configuration shared by the Vite build and by the
// type checker.

import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
};
