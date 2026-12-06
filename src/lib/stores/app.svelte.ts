// req-0001 · RF-001..RF-009 · RN-017 · RN-018 · CA-001..CA-014 · CA-007 — Single frontend state container.
//
// Every command goes through the adapter; no component imports Tauri or decides
// which implementation is active. All mutable fields are Svelte 5 runes.

import {
  adapter,
  toAppError,
  type AppErrorShape,
  type BootstrapState,
  type CollectionEntry,
  type DebugEvent,
  type EnvironmentEntry,
  type ExecutionResult,
  type GitCommandOutput,
  type GitStatusSummary,
  type LoadedWorkspace,
  type NewWorkspaceInput,
  type RequestSpec,
  type WizardInput,
  type WorkspaceRef,
} from "../api";
import { redactTrail } from "../trail-redaction";
import { detectLocale, type Locale } from "../i18n";
import { loadStoredTheme, type Theme } from "../theme/theme";

/** req-0002 · RF-011 · RN-026 · CA-030 · RSK-07 — Observable persistence state shown in the workbench header. */
export type PersistenceState =
  | "unsaved-changes"
  | "saved-not-committed"
  | "committed"
  | "version-control-unavailable";

/** State and commands of the workbench. */
export class AppStore {
  bootstrap = $state<BootstrapState>({ first_run: true, data_root: null });
  workspaces = $state<WorkspaceRef[]>([]);
  activeWorkspace = $state<LoadedWorkspace | null>(null);
  collections = $state<CollectionEntry[]>([]);
  environments = $state<EnvironmentEntry[]>([]);
  activeEnvironment = $state<string>("");
  events = $state<DebugEvent[]>([]);
  result = $state<ExecutionResult | null>(null);
  error = $state<AppErrorShape | null>(null);
  busy = $state(false);
  /** True only while a request is in flight; drives the response loading state. */
  sending = $state(false);
  theme = $state<Theme>(loadStoredTheme());
  locale = $state<Locale>(detectLocale());
  gitStatus = $state<GitStatusSummary | null>(null);
  /** True when the last git-status read failed; the indicator must never show a false clean state. */
  gitStatusError = $state(false);
  gitOutput = $state<GitCommandOutput | null>(null);
  secrets = $state<string[]>([]);
  /** True when a collection was edited locally and not yet saved. */
  collectionsDirty = $state(false);

  /**
   * req-0002 · RF-011 · RN-026 · CA-030 · RSK-07 — Derived persistence state.
   * Priority: unreadable/missing git → unavailable; dirty → unsaved; changed files → saved-not-committed; clean repo → committed.
   */
  persistenceState = $derived.by((): PersistenceState => {
    if (this.gitStatusError || this.gitStatus === null || !this.gitStatus.is_repo) {
      return "version-control-unavailable";
    }

    if (this.collectionsDirty) {
      return "unsaved-changes";
    }

    if (this.gitStatus.files.length > 0) {
      return "saved-not-committed";
    }

    return "committed";
  });

  /** Reads git status without throwing so an unreadable repo never produces a false clean state. */
  private async readGitStatus(): Promise<void> {
    try {
      this.gitStatus = await adapter.gitStatus();
      this.gitStatusError = false;
    } catch {
      // req-0002 · RN-026 · RSK-07 — unreadable git state must surface as unavailable, never as clean.
      this.gitStatus = null;
      this.gitStatusError = true;
    }
  }

  /** Reads every document from the adapter, tolerating the first run. */
  private async loadAll(): Promise<void> {
    this.bootstrap = await adapter.getBootstrapState();
    this.workspaces = await adapter.listWorkspaces();

    try {
      this.activeWorkspace = await adapter.loadActiveWorkspace();
      this.activeEnvironment = this.activeWorkspace.active_environment_slug;
    } catch {
      this.activeWorkspace = null;
    }

    this.collections = await adapter.listCollections();
    this.environments = await adapter.listEnvironments();
    this.events = redactTrail(await adapter.getDebugEvents());
    await this.readGitStatus();
    this.secrets = this.environments.flatMap((entry) =>
      Object.values(entry.doc.variables)
        .filter((variable) => variable.sensitive)
        .map((variable) => variable.value),
    );
    this.collectionsDirty = false;
  }

  /** Runs one command and records its tagged error instead of throwing. */
  private async run(action: () => Promise<void>): Promise<void> {
    this.busy = true;

    try {
      await action();
      this.error = null;
    } catch (error) {
      this.error = toAppError(error);
    } finally {
      this.busy = false;
    }
  }

  /** Bootstraps the workbench; called once by the shell. */
  async initialize(): Promise<void> {
    await this.run(() => this.loadAll());
  }

  /** Opens the operating-system directory picker. */
  async pickDirectory(): Promise<string | null> {
    try {
      return await adapter.pickDirectory();
    } catch (error) {
      this.error = toAppError(error);
      return null;
    }
  }

  /** Completes the guided first run and reloads the workbench. */
  async runWizard(input: WizardInput): Promise<void> {
    await this.run(async () => {
      await adapter.runWizard(input);
      await this.loadAll();
    });
  }

  /** Leaves the first run without writing anything (browser exploration). */
  dismissWizard(): void {
    this.bootstrap = { ...this.bootstrap, first_run: false };
    this.error = null;
  }

  /** Adds a workspace without altering the existing ones. */
  async addWorkspace(input: NewWorkspaceInput): Promise<void> {
    await this.run(async () => {
      await adapter.addWorkspace(input);
      await this.loadAll();
    });
  }

  /** Switches workspace and persists the choice. */
  async switchWorkspace(id: string): Promise<void> {
    await this.run(async () => {
      await adapter.switchWorkspace(id);
      await adapter.setActiveWorkspace(id);
      await this.loadAll();
    });
  }

  /** Selects the active environment of the current workspace. */
  async setActiveEnvironment(slug: string): Promise<void> {
    await this.run(async () => {
      await adapter.setActiveEnvironment(slug);
      await this.loadAll();
    });
  }

  /** Sends a request and stores the captured answer and trail. */
  async sendRequest(spec: RequestSpec): Promise<void> {
    this.sending = true;

    try {
      await this.run(async () => {
        this.result = await adapter.sendRequest(spec);
        this.events = redactTrail(await adapter.getDebugEvents());
      });
    } finally {
      this.sending = false;
    }
  }

  /** Empties the activity trail. */
  async clearEvents(): Promise<void> {
    await this.run(async () => {
      await adapter.clearDebugEvents();
      this.events = [];
    });
  }

  /** Refreshes the version-control status. */
  async refreshGit(): Promise<void> {
    await this.run(async () => {
      await this.readGitStatus();
    });
  }

  /** Commits the current workspace. */
  async gitCommit(message: string): Promise<void> {
    await this.run(async () => {
      this.gitOutput = await adapter.gitCommit(message);
      await this.readGitStatus();
    });
  }

  /** Pulls from the configured remote. */
  async gitPull(remote: string | null, branch: string | null): Promise<void> {
    await this.run(async () => {
      this.gitOutput = await adapter.gitPull(remote, branch);
      await this.readGitStatus();
    });
  }

  /** Pushes to the configured remote. */
  async gitPush(remote: string | null, branch: string | null, setUpstream: boolean): Promise<void> {
    await this.run(async () => {
      this.gitOutput = await adapter.gitPush(remote, branch, setUpstream);
      await this.readGitStatus();
    });
  }

  /** Marks collections as edited locally but not yet saved. */
  markCollectionsDirty(): void {
    this.collectionsDirty = true;
  }

  /** Marks collections as saved (persisted) so the indicator can move past unsaved changes. */
  markCollectionsSaved(): void {
    this.collectionsDirty = false;
  }

  /** Persists and applies a new appearance. */
  async setTheme(theme: Theme): Promise<void> {
    this.theme = theme;
    await this.run(async () => {
      await adapter.setTheme(theme);
    });
  }

  /** Changes the active catalog. */
  setLocale(locale: Locale): void {
    this.locale = locale;
  }

  /** Dismisses the last error. */
  clearError(): void {
    this.error = null;
  }
}

/** The single store shared by the shell and every component. */
export const appStore = new AppStore();
