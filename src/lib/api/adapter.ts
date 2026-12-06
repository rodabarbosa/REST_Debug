// req-0001 · RF-001..RF-009 · CA-001..CA-014 — Boundary between the interface and the shell.
//
// One camelCase method per contracted Tauri command (api-req-0001 §5.1). Both
// implementations return these exact shapes, so no component imports Tauri.

import type { Theme } from "../theme/theme";
export type { Theme };

/** Marker shown in place of a value flagged as sensitive. */
export const REDACTED = "***REDACTED***";

/** Tagged object returned by every failing command (api-req-0001 §4.2). */
export interface AppErrorShape {
  kind: string;
  message: string;
  path?: string | null;
  detail?: string | null;
}

/** State read at start-up to decide whether the guided first run is needed. */
export interface BootstrapState {
  first_run: boolean;
  data_root: string | null;
}

/** Version-control choice of the first run. */
export type WizardGitMode = "skip" | "use_existing" | "init_new";

/** One registered address of the first run. */
export interface EndpointInput {
  label: string;
  base_url: string;
}

/** Input of `run_wizard` (api-req-0001 §3.1). */
export interface WizardInput {
  root_dir: string;
  create_dir_if_missing: boolean;
  git_mode: WizardGitMode;
  git_remote_name: string;
  git_remote_url: string | null;
  git_branch: string;
  endpoints: EndpointInput[];
  workspace_name: string;
  workspace_description: string;
  initial_env_name: string;
  initial_base_url_var: string;
}

/** Version-control settings of a workspace. */
export interface GitConfig {
  enabled: boolean;
  auto_init: boolean;
  remote_name: string;
  remote_url: string | null;
  branch: string;
}

/** Persisted top-level configuration. */
export interface AppConfig {
  schema_version: number;
  data_root: string;
  active_workspace_id: string | null;
}

/** Lightweight reference to a workspace. */
export interface WorkspaceRef {
  id: string;
  name: string;
  path: string;
}

/** One address of a workspace. */
export interface EndpointEntry {
  id: string;
  label: string;
  base_url: string;
}

/** Persisted workspace document. */
export interface WorkspaceDoc {
  schema_version: number;
  id: string;
  name: string;
  description: string;
  default_environment: string;
  git: GitConfig;
  endpoints: EndpointEntry[];
}

/** Fully loaded workspace and its documents (api-req-0001 §3.3). */
export interface LoadedWorkspace {
  kind: "LoadedWorkspace";
  reference: WorkspaceRef;
  root_path: string;
  doc: WorkspaceDoc;
  collections: Record<string, CollectionDoc>;
  environments: Record<string, EnvironmentDoc>;
  active_environment_slug: string;
  warnings: Array<{ path: string; message: string }>;
}

/** Input of `add_workspace` (api-req-0001 §3.1). */
export interface NewWorkspaceInput {
  name: string;
  description: string;
  endpoints: EndpointInput[];
  initial_env_name: string;
  initial_base_url: string | null;
  git_config: GitConfig;
  set_as_active: boolean;
}

/** One query parameter and its on/off switch. */
export interface QueryParam {
  key: string;
  value: string;
  enabled: boolean;
}

/** The four mutually exclusive body kinds. */
export type BodyKind = "none" | "json" | "raw" | "form";

/** Body of a request or of a request definition. */
export interface RequestBody {
  kind: BodyKind;
  content?: string;
  fields?: Record<string, string>;
}

/** Transport-independent request specification. */
export interface RequestSpec {
  method: string;
  url: string;
  query_params: QueryParam[];
  headers: Record<string, string>;
  body: RequestBody;
}

/** A request kept inside a collection; the id is its stable identity. */
export interface RequestDoc extends RequestSpec {
  id: string;
  name: string;
}

/** Persisted collection document. */
export interface CollectionDoc {
  schema_version: number;
  id: string;
  name: string;
  requests: RequestDoc[];
}

/** A collection paired with its stable file key. */
export interface CollectionEntry {
  file_stem: string;
  doc: CollectionDoc;
}

/** Input of `save_collection`. */
export interface CollectionInput {
  file_stem: string;
  doc: CollectionDoc;
}

/** One environment value and its sensitivity flag. */
export interface EnvironmentVariable {
  value: string;
  sensitive: boolean;
}

/** Persisted environment document. */
export interface EnvironmentDoc {
  schema_version: number;
  slug: string;
  name: string;
  variables: Record<string, EnvironmentVariable>;
}

/** An environment paired with its stable file key. */
export interface EnvironmentEntry {
  slug: string;
  doc: EnvironmentDoc;
}

/** Input of `save_environment`. */
export interface EnvironmentInput {
  slug: string;
  doc: EnvironmentDoc;
}

/** The outgoing payload actually transmitted. */
export interface CapturedRequest {
  method: string;
  url: string;
  headers: Record<string, string>;
  body: string;
}

/** The captured answer; status is null on a transport failure. */
export interface CapturedResponse {
  status: number | null;
  headers: Record<string, string>;
  body: string;
  elapsed_ms: number;
}

/** One structured entry of the activity trail. */
export interface DebugEvent {
  direction: "OUT" | "IN";
  timestamp_ms: number;
  method?: string;
  url?: string;
  headers?: Record<string, string>;
  body?: string;
  status?: number | null;
  elapsed_ms?: number;
  error?: string | null;
}

/** Result of a request, including the trail collected for it. */
export interface ExecutionResult {
  kind: "ExecutionResult";
  request: CapturedRequest;
  response: CapturedResponse;
  debug_events: DebugEvent[];
  missing_vars: string[];
}

/** One changed file reported by `git_status`. */
export interface GitStatusEntry {
  status: string;
  path: string;
}

/** Summary returned by `git_status`. */
export interface GitStatusSummary {
  is_repo: boolean;
  branch: string | null;
  files: GitStatusEntry[];
}

/** Structured result of a version-control command. */
export interface GitCommandOutput {
  ok: boolean;
  stdout: string;
  stderr: string;
}

/** The complete frontend-facing command surface. */
export interface RestDebugAdapter {
  getBootstrapState(): Promise<BootstrapState>;
  runWizard(input: WizardInput): Promise<AppConfig>;
  pickDirectory(): Promise<string | null>;
  listWorkspaces(): Promise<WorkspaceRef[]>;
  addWorkspace(input: NewWorkspaceInput): Promise<WorkspaceRef>;
  loadActiveWorkspace(): Promise<LoadedWorkspace>;
  switchWorkspace(id: string): Promise<LoadedWorkspace>;
  setActiveWorkspace(id: string): Promise<AppConfig>;
  listCollections(): Promise<CollectionEntry[]>;
  saveCollection(input: CollectionInput): Promise<void>;
  deleteCollection(fileStem: string): Promise<void>;
  listEnvironments(): Promise<EnvironmentEntry[]>;
  saveEnvironment(input: EnvironmentInput): Promise<void>;
  deleteEnvironment(slug: string): Promise<void>;
  setActiveEnvironment(slug: string): Promise<LoadedWorkspace>;
  sendRequest(spec: RequestSpec): Promise<ExecutionResult>;
  getDebugEvents(): Promise<DebugEvent[]>;
  clearDebugEvents(): Promise<void>;
  getTheme(): Promise<Theme>;
  setTheme(theme: Theme): Promise<void>;
  gitStatus(): Promise<GitStatusSummary>;
  gitCommit(message: string): Promise<GitCommandOutput>;
  gitPull(remote: string | null, branch: string | null): Promise<GitCommandOutput>;
  gitPush(remote: string | null, branch: string | null, setUpstream: boolean): Promise<GitCommandOutput>;
}

/** Normalises any rejection into the tagged object the interface renders. */
export function toAppError(error: unknown): AppErrorShape {
  if (error !== null && typeof error === "object" && "kind" in error && "message" in error) {
    const shape = error as Partial<AppErrorShape>;

    return {
      kind: String(shape.kind),
      message: String(shape.message),
      path: shape.path ?? null,
      detail: shape.detail ?? null,
    };
  }

  return {
    kind: "io",
    message: error instanceof Error ? error.message : String(error),
    path: null,
    detail: null,
  };
}
