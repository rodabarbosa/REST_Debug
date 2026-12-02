// req-0001 · RF-009 · CA-009 — Runtime selection of the adapter.
//
// The shell installs `__TAURI_INTERNALS__`; a plain browser does not. Only this
// module decides which implementation the interface receives.

import type { RestDebugAdapter } from "./adapter";
import { mockAdapter } from "./mock-adapter";
import { tauriAdapter } from "./tauri-adapter";

/** True when the page is hosted by the desktop shell. */
function hasShell(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

/** The adapter every component talks to. */
export const adapter: RestDebugAdapter = hasShell() ? tauriAdapter : mockAdapter;

export * from "./adapter";
