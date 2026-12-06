// req-0001 · RF-007 · RF-009 · RN-017 · RN-018 · CA-007 · CA-009 — Deterministic in-memory stand-in for the shell.
//
// This is a test double, not a second domain implementation: it returns the
// documented shapes and the documented error `kind` values, so the same
// components run in a plain browser with no IPC present.

import {
  REDACTED,
  type AppConfig,
  type AppErrorShape,
  type BootstrapState,
  type CollectionEntry,
  type CollectionInput,
  type DebugEvent,
  type EndpointInput,
  type EnvironmentEntry,
  type EnvironmentInput,
  type ExecutionResult,
  type GitCommandOutput,
  type GitStatusSummary,
  type LoadedWorkspace,
  type NewWorkspaceInput,
  type RequestSpec,
  type RestDebugAdapter,
  type Theme,
  type WizardInput,
  type WorkspaceRef,
} from "./adapter";
import { redactTrail } from "../trail-redaction";

/** Mutable state of the double, kept for the lifetime of the page. */
interface MockState {
  rootDir: string | null;
  workspaces: WorkspaceRef[];
  activeId: string;
  collections: CollectionEntry[];
  environments: EnvironmentEntry[];
  activeEnvironment: string;
  theme: Theme;
  events: DebugEvent[];
}

/** Fixed clock of the double: two events exactly 148 ms apart. */
const OUT_TIMESTAMP = 1767260102000;
const ELAPSED_MS = 148;

/** Initial state: no data root yet, but a sample workspace to explore. */
function initialState(): MockState {
  return {
    rootDir: null,
    workspaces: [{ id: "ws_core_api", name: "Core API", path: "workspaces/core-api" }],
    activeId: "ws_core_api",
    collections: [
      {
        file_stem: "sample",
        doc: {
          schema_version: 1,
          id: "collection_sample",
          name: "Sample collection",
          requests: [
            {
              id: "request_users",
              name: "List users",
              method: "GET",
              url: "https://example.com/users",
              query_params: [{ key: "page", value: "1", enabled: true }],
              headers: { Accept: "application/json" },
              body: { kind: "none" },
            },
          ],
        },
      },
    ],
    environments: [
      {
        slug: "dev",
        doc: {
          schema_version: 1,
          slug: "dev",
          name: "Development",
          variables: {
            base_url: { value: "https://example.com", sensitive: false },
            token: { value: "local-secret-token", sensitive: true },
          },
        },
      },
    ],
    activeEnvironment: "dev",
    theme: "system",
    events: [],
  };
}

/** The single shared state of the double. */
const state: MockState = initialState();

/** Raises a tagged error exactly like the shell would. */
function reject(kind: string, message: string): never {
  const shape: AppErrorShape = { kind, message, path: null, detail: null };
  throw shape;
}

/** Reads the active environment document, if any. */
function activeEnvironment() {
  return state.environments.find((entry) => entry.slug === state.activeEnvironment) ?? null;
}

/** Replaces known placeholders, collecting the names that stay unresolved. */
function interpolate(text: string, missing: string[]): string {
  const variables = activeEnvironment()?.doc.variables ?? {};

  return text.replace(/\{\{([A-Za-z0-9_]+)\}\}/g, (match, name: string) => {
    const variable = variables[name];

    if (!variable) {
      if (!missing.includes(name)) {
        missing.push(name);
      }
      return match;
    }

    return variable.value;
  });
}

/** Masks a value when it belongs to a sensitive variable. */
function mask(value: string): string {
  const variables = activeEnvironment()?.doc.variables ?? {};
  const sensitive = Object.values(variables)
    .filter((variable) => variable.sensitive)
    .map((variable) => variable.value);

  return sensitive.some((secret) => secret.length > 0 && value.includes(secret))
    ? REDACTED
    : value;
}

/** Builds the loaded workspace from the current state. */
function loaded(): LoadedWorkspace {
  const reference = state.workspaces.find((entry) => entry.id === state.activeId);

  if (!reference) {
    reject("no_active_workspace", "no workspace is active");
  }

  return {
    kind: "LoadedWorkspace",
    reference,
    root_path: `${state.rootDir ?? "workspaces"}/${reference.path}`,
    doc: {
      schema_version: 1,
      id: reference.id,
      name: reference.name,
      description: reference.name,
      default_environment: state.activeEnvironment,
      git: {
        enabled: state.rootDir !== null,
        auto_init: false,
        remote_name: "origin",
        remote_url: null,
        branch: "main",
      },
      endpoints: [{ id: "ep_default", label: "Local", base_url: "https://example.com" }],
    },
    collections: Object.fromEntries(state.collections.map((entry) => [entry.file_stem, entry.doc])),
    environments: Object.fromEntries(state.environments.map((entry) => [entry.slug, entry.doc])),
    active_environment_slug: state.activeEnvironment,
    warnings: [],
  };
}

/** Builds the configuration from the current state. */
function config(): AppConfig {
  return {
    schema_version: 1,
    data_root: state.rootDir ?? "",
    active_workspace_id: state.activeId,
  };
}

/** Validates the addresses of the first run or of a new workspace. */
function validateEndpoints(endpoints: EndpointInput[]): void {
  if (endpoints.some((entry) => !/^https?:\/\/.+/.test(entry.base_url.trim()))) {
    reject("invalid_endpoint_url", "an endpoint is not an absolute http or https address");
  }
}

/** The deterministic browser adapter. */
export const mockAdapter: RestDebugAdapter = {
  async getBootstrapState(): Promise<BootstrapState> {
    return { first_run: state.rootDir === null, data_root: state.rootDir };
  },

  async pickDirectory(): Promise<string | null> {
    return null;
  },

  async runWizard(input: WizardInput): Promise<AppConfig> {
    if (input.root_dir.trim().length === 0) {
      reject("empty_root_dir", "the data folder path is empty");
    }

    if (input.workspace_name.trim().length === 0) {
      reject("empty_workspace_name", "the workspace name is empty");
    }

    validateEndpoints(input.endpoints);
    state.rootDir = input.root_dir.trim();

    const existing = state.workspaces.find((entry) => entry.name === input.workspace_name.trim());

    if (!existing) {
      state.workspaces.push({
        id: `ws_${state.workspaces.length + 1}`,
        name: input.workspace_name.trim(),
        path: `workspaces/workspace-${state.workspaces.length + 1}`,
      });
      state.activeId = state.workspaces[state.workspaces.length - 1]?.id ?? state.activeId;
    }

    if (input.initial_env_name.trim().length > 0) {
      state.activeEnvironment = input.initial_env_name.trim().toLowerCase().replace(/\s+/g, "-");
      state.environments.push({
        slug: state.activeEnvironment,
        doc: {
          schema_version: 1,
          slug: state.activeEnvironment,
          name: input.initial_env_name.trim(),
          variables: {
            base_url: { value: input.endpoints[0]?.base_url ?? "", sensitive: false },
          },
        },
      });
    }

    return config();
  },

  async listWorkspaces(): Promise<WorkspaceRef[]> {
    return state.workspaces.map((entry) => ({ ...entry }));
  },

  async addWorkspace(input: NewWorkspaceInput): Promise<WorkspaceRef> {
    if (input.name.trim().length === 0) {
      reject("empty_name", "the workspace name is empty");
    }

    validateEndpoints(input.endpoints);

    const reference: WorkspaceRef = {
      id: `ws_${state.workspaces.length + 1}`,
      name: input.name.trim(),
      path: `workspaces/workspace-${state.workspaces.length + 1}`,
    };

    state.workspaces.push(reference);

    if (input.set_as_active) {
      state.activeId = reference.id;
    }

    return { ...reference };
  },

  async loadActiveWorkspace(): Promise<LoadedWorkspace> {
    return loaded();
  },

  async switchWorkspace(id: string): Promise<LoadedWorkspace> {
    if (!state.workspaces.some((entry) => entry.id === id)) {
      reject("workspace_not_found", "the requested workspace does not exist");
    }

    state.activeId = id;
    return loaded();
  },

  async setActiveWorkspace(id: string): Promise<AppConfig> {
    if (!state.workspaces.some((entry) => entry.id === id)) {
      reject("workspace_not_found", "the requested workspace does not exist");
    }

    state.activeId = id;
    return config();
  },

  async listCollections(): Promise<CollectionEntry[]> {
    return state.collections.map((entry) => structuredClone(entry));
  },

  async saveCollection(input: CollectionInput): Promise<void> {
    const index = state.collections.findIndex((entry) => entry.file_stem === input.file_stem);
    const next = structuredClone({ file_stem: input.file_stem, doc: input.doc });

    if (index >= 0) {
      state.collections[index] = next;
    } else {
      state.collections.push(next);
    }
  },

  async deleteCollection(fileStem: string): Promise<void> {
    state.collections = state.collections.filter((entry) => entry.file_stem !== fileStem);
  },

  async listEnvironments(): Promise<EnvironmentEntry[]> {
    return state.environments.map((entry) => structuredClone(entry));
  },

  async saveEnvironment(input: EnvironmentInput): Promise<void> {
    const index = state.environments.findIndex((entry) => entry.slug === input.slug);
    const next = structuredClone({ slug: input.slug, doc: input.doc });

    if (index >= 0) {
      state.environments[index] = next;
    } else {
      state.environments.push(next);
    }
  },

  async deleteEnvironment(slug: string): Promise<void> {
    state.environments = state.environments.filter((entry) => entry.slug !== slug);
  },

  async setActiveEnvironment(slug: string): Promise<LoadedWorkspace> {
    if (!state.environments.some((entry) => entry.slug === slug)) {
      reject("workspace_not_found", "the requested environment does not exist");
    }

    state.activeEnvironment = slug;
    return loaded();
  },

  async sendRequest(spec: RequestSpec): Promise<ExecutionResult> {
    const missing: string[] = [];
    const activeParams = spec.query_params.filter(
      (param) => param.enabled && param.key.trim().length > 0,
    );
    const query = activeParams
      .map((param) => `${encodeURIComponent(param.key)}=${encodeURIComponent(param.value)}`)
      .join("&");
    const target = query.length > 0 ? `${spec.url}${spec.url.includes("?") ? "&" : "?"}${query}` : spec.url;
    const url = interpolate(target, missing);
    const headers: Record<string, string> = {};

    for (const [key, value] of Object.entries(spec.headers)) {
      headers[key] = mask(interpolate(value, missing));
    }

    const bodyText = spec.body.kind === "none" ? "" : interpolate(spec.body.content ?? "", missing);
    const isText = /\.txt($|\?)/.test(url);
    const responseBody = isText ? "plain response" : '{"ok":true,"items":[]}';
    const capturedRequest = { method: spec.method, url, headers, body: bodyText };
    const capturedResponse = {
      status: 200,
      headers: { "content-type": isText ? "text/plain" : "application/json" },
      body: responseBody,
      elapsed_ms: ELAPSED_MS,
    };
    // CA-007: only the trail copies are masked; `capturedRequest` keeps the
    // values actually transmitted.
    const events = redactTrail<DebugEvent[]>([
      {
        direction: "OUT",
        timestamp_ms: OUT_TIMESTAMP,
        method: spec.method,
        url,
        headers,
        body: bodyText,
      },
      {
        direction: "IN",
        timestamp_ms: OUT_TIMESTAMP + ELAPSED_MS,
        status: capturedResponse.status,
        headers: capturedResponse.headers,
        body: responseBody,
        elapsed_ms: ELAPSED_MS,
        error: null,
      },
    ]);

    state.events.push(...events);

    return {
      kind: "ExecutionResult",
      request: capturedRequest,
      response: capturedResponse,
      debug_events: events,
      missing_vars: missing,
    };
  },

  async getDebugEvents(): Promise<DebugEvent[]> {
    return redactTrail(state.events.map((event) => structuredClone(event)));
  },

  async clearDebugEvents(): Promise<void> {
    state.events = [];
  },

  async getTheme(): Promise<Theme> {
    return state.theme;
  },

  async setTheme(theme: Theme): Promise<void> {
    state.theme = theme;
  },

  async gitStatus(): Promise<GitStatusSummary> {
    return { is_repo: state.rootDir !== null, branch: state.rootDir ? "main" : null, files: [] };
  },

  async gitCommit(message: string): Promise<GitCommandOutput> {
    if (state.rootDir === null) {
      reject("not_a_repository", "the folder is not a git repository");
    }

    if (message.trim().length === 0) {
      reject("empty_commit_message", "the commit message is empty");
    }

    return { ok: true, stdout: "commit-created", stderr: "" };
  },

  async gitPull(remote: string | null, branch: string | null): Promise<GitCommandOutput> {
    if (state.rootDir === null) {
      reject("not_a_repository", "the folder is not a git repository");
    }

    return { ok: true, stdout: `pull:${remote ?? "origin"}:${branch ?? "main"}`, stderr: "" };
  },

  async gitPush(
    remote: string | null,
    branch: string | null,
    setUpstream: boolean,
  ): Promise<GitCommandOutput> {
    if (state.rootDir === null) {
      reject("not_a_repository", "the folder is not a git repository");
    }

    return {
      ok: true,
      stdout: `push:${remote ?? "origin"}:${branch ?? "main"}:${setUpstream}`,
      stderr: "",
    };
  },
};
