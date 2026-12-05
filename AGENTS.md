# Repository instructions

## What this repository is

- REST Debug: cross-platform API client for REST, gRPC and SOAP/WSDL, inspired by Insomnia.
- Target stack: Rust core, Tauri shell, Svelte + TypeScript UI. Prototypes are made in Google Stitch.
- The repository uses Rust, Tauri and Svelte only: C++ and Qt are retired and MUST NOT be added, restored or reintroduced (including prototype files `RESTFUL_Debug.pro`, `main.cpp`, `mainwindow.cpp`, `mainwindow.h` and `mainwindow.ui`). The legacy files are already deleted on `feat/rest-client-mvp`; no build config, documentation or issue may instruct contributors to bring them back.

## Language

- All project documentation, code, comments, commit messages and issue descriptions are written in English.
- User-facing strings live in i18n catalogs (`en`, `pt`, `es`, `it`), never inline in components.

## Current state — check before acting

- No Cargo workspace, package manifest, CI workflow or build/test/lint/typecheck config exists yet. Do not invent commands; the scaffold is issue [#1](issues/1).
- `main` is the default branch and is protected: pull request required, conversation resolution required, direct pushes, force pushes and deletions blocked. Only the owner has write access, so only the owner can merge PRs. Use a topic branch and a PR.
- Tags can only be created or deleted by the owner (`Owner-only tags` ruleset). Releases require write access, which only the owner has; never grant write access to another collaborator.
- Work not completed in a session must be filed as a GitHub issue with a clear English problem description. Current outstanding work: issues [#1](issues/1)–[#16](issues/16).

## Working rules

- Architecture: vertical slices (a feature owns its model, transport binding, Tauri command and UI) + clean code + DRY + KISS. Dependency direction is Svelte → Tauri commands → Rust core; the core never imports the UI.
- Theming: use semantic tokens for light/dark/system; no hard-coded colors.
- AI-assisted work is allowed, but generated code must pass the same review and verification as human code and follow these rules.
- Update `README.md` and any affected docs in the same change when code changes behavior; if nothing applies, say so explicitly.
- Once verification commands exist, run lint, type-check and tests and report real output before declaring a change done. Self-reporting is not evidence.
- Code health is tracked on [SonarCloud](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug): project key `rodabarbosa_REST_Debug`, organization `rodabarbosa`. CI lives in `.github/workflows/ci.yml` (Rust + Svelte; jobs skip with a notice until issue #1 is done) and `.github/workflows/sonarcloud.yml` (requires the `SONAR_TOKEN` secret, skips fork PRs and repos without analyzable sources). Analysis settings are in `sonar-project.properties`.
- Copilot code review runs on pull requests targeting `main` through the `Copilot code review` repository ruleset. Do not weaken branch protection or the rulesets without explicit approval.
- For every fix or change, consult SonarCloud (UI or API with project key `rodabarbosa_REST_Debug`) for open issues and health signals — quality gate, coverage, code smells and duplication — both before starting and after verification. Unresolved SonarCloud findings must be filed as GitHub issues with clear English problem descriptions and linked from the related change; never dismiss them by silently lowering quality gates or adding exclusions.

## References

- `README.md` — product vision, stack, conventions and roadmap.
- [SonarCloud project](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug) — code health, issues and quality gate.
- `issues/1`–`issues/16` — authoritative list of outstanding work.
- `docs/decisions/` — ADRs, to be created by issue #2.
