// req-0001 · RF-001..RF-009 — Adapter backed by the local IPC of the shell.
//
// The snake_case command names come from api-req-0001 §3.2. No component
// imports this module: they all go through the interface in `index.ts`.

import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { toAppError, type RestDebugAdapter } from "./adapter";
import type {
  AppConfig,
  BootstrapState,
  CollectionEntry,
  CollectionInput,
  DebugEvent,
  EnvironmentEntry,
  EnvironmentInput,
  ExecutionResult,
  GitCommandOutput,
  GitStatusSummary,
  LoadedWorkspace,
  NewWorkspaceInput,
  RequestSpec,
  Theme,
  WizardInput,
  WorkspaceRef,
} from "./adapter";

/** Invokes one shell command and normalises its tagged error object. */
function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(name, args).catch((error: unknown) => {
    throw toAppError(error);
  });
}

/** The single implementation that talks to the desktop shell. */
export const tauriAdapter: RestDebugAdapter = {
  getBootstrapState: (): Promise<BootstrapState> => command("get_bootstrap_state"),

  runWizard: (input: WizardInput): Promise<AppConfig> =>
    command("run_wizard", { input }),

  pickDirectory: async (): Promise<string | null> => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      return selected;
    }
    return null;
  },

  listWorkspaces: (): Promise<WorkspaceRef[]> => command("list_workspaces"),

  addWorkspace: (input: NewWorkspaceInput): Promise<WorkspaceRef> =>
    command("add_workspace", { input }),

  loadActiveWorkspace: (): Promise<LoadedWorkspace> => command("load_active_workspace"),

  switchWorkspace: (id: string): Promise<LoadedWorkspace> =>
    command("switch_workspace", { workspace_id: id }),

  setActiveWorkspace: (id: string): Promise<AppConfig> =>
    command("set_active_workspace", { workspace_id: id }),

  listCollections: (): Promise<CollectionEntry[]> => command("list_collections"),

  saveCollection: (input: CollectionInput): Promise<void> =>
    command("save_collection", { input }),

  deleteCollection: (fileStem: string): Promise<void> =>
    command("delete_collection", { file_stem: fileStem }),

  listEnvironments: (): Promise<EnvironmentEntry[]> => command("list_environments"),

  saveEnvironment: (input: EnvironmentInput): Promise<void> =>
    command("save_environment", { input }),

  deleteEnvironment: (slug: string): Promise<void> =>
    command("delete_environment", { slug }),

  setActiveEnvironment: (slug: string): Promise<LoadedWorkspace> =>
    command("set_active_environment", { slug }),

  sendRequest: (spec: RequestSpec): Promise<ExecutionResult> =>
    command("send_request", { spec }),

  getDebugEvents: (): Promise<DebugEvent[]> => command("get_debug_events"),

  clearDebugEvents: (): Promise<void> => command("clear_debug_events"),

  getTheme: (): Promise<Theme> => command("get_theme"),

  setTheme: (theme: Theme): Promise<void> => command("set_theme", { theme }),

  gitStatus: (): Promise<GitStatusSummary> => command("git_status"),

  gitCommit: (message: string): Promise<GitCommandOutput> =>
    command("git_commit", { message }),

  gitPull: (remote: string | null, branch: string | null): Promise<GitCommandOutput> =>
    command("git_pull", { remote, branch }),

  gitPush: (
    remote: string | null,
    branch: string | null,
    setUpstream: boolean,
  ): Promise<GitCommandOutput> =>
    command("git_push", { remote, branch, set_upstream: setUpstream }),
};
