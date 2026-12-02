// req-0001 · RF-001..RF-009 — Frontend entry point.
//
// The theme is applied before the first paint so the window never flashes the
// wrong appearance.

import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { applyTheme, loadStoredTheme } from "./lib/theme/theme";

applyTheme(loadStoredTheme());

const target = document.getElementById("app");

if (!target) {
  throw new Error("the root element with the id app is missing from the document");
}

mount(App, { target });
