# REST Debug

A cross-platform desktop client for exploring, testing and debugging APIs — REST, gRPC and SOAP/WSDL — inspired by Insomnia.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) · [Issues](https://github.com/rodabarbosa/REST_Debug/issues) · [SonarCloud](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug)

> **Status:** the repository is being rebuilt from a legacy Qt/C++ prototype. The Rust + Tauri + Svelte foundation is not in place yet. Do not assume a build or test command exists; see the [Roadmap](#roadmap) and issue [#1](issues/1) before writing code.

## Vision

One workspace for every API style. Define a request once, reuse variables and environments across protocols, import existing API descriptions instead of retyping them, and inspect responses with the same ergonomics regardless of the transport.

## Capabilities

- **REST** — method, URL, query parameters, headers, bodies and authorization modes, with a response viewer for status, timing, headers and formatted body.
- **gRPC** — load `.proto` files or use server reflection, invoke unary and streaming methods, edit metadata and inspect status details.
- **SOAP/WSDL** — build SOAP envelopes, call SOAP endpoints and surface faults as structured errors.
- **Schema import** — import OpenAPI/Swagger and WSDL documents (including external schemas) and generate editable request templates.
- **Workspaces** — collections, environments and variables shared across all protocol slices.

Capabilities above describe the target product. Each one is tracked as an issue in the [Roadmap](#roadmap).

## Technology stack

| Layer | Technology |
| --- | --- |
| Core | Rust |
| Desktop shell | Tauri |
| UI | Svelte with TypeScript |
| Prototyping | Google Stitch |
| License | MIT |

## Architecture

The codebase follows **vertical slices** combined with **clean code**, **DRY** and **KISS**. Each feature owns its model, transport binding, Tauri command and UI components; dependencies point one way: Svelte UI → Tauri commands → Rust core. The core never depends on the UI. Shared primitives (transports, schema parsers, i18n catalogs, theme tokens) live in common modules so slices stay small without becoming coupled.

The architecture decision record is tracked in issue [#2](issues/2).

## Internationalization and theming

- Interface languages: English, Portuguese, Spanish and Italian. UI strings live in i18n catalogs, never inline in components; missing keys fall back to English. See issue [#8](issues/8).
- Themes: light, dark and system, driven by semantic design tokens. No hard-coded colors in components. See issue [#9](issues/9).

## Getting started

The project is pre-foundation. Prerequisites are expected to be a stable Rust toolchain, Node.js with npm and the Tauri system dependencies for your platform, but the authoritative setup steps and commands will be published with the scaffold in issue [#1](issues/1). Until then, do not invent or document build commands.

## Contributing

- **Language:** all code, comments, commit messages, documentation and issue descriptions are written in English.
- **Branches:** `main` is the default and protected branch. Work in a topic branch and open a pull request. Direct pushes, force pushes and deletions on `main` are blocked, and all conversations must be resolved. Only the repository owner has write access, so only the owner can merge pull requests. Merge requests do not exist on GitHub; the equivalent is a pull request.
- **Tags and releases:** the `Owner-only tags` ruleset allows only the repository owner to create or delete tags. Publishing a release requires write access, which only the owner holds. Do not grant write access to other collaborators.
- **Style:** vertical slices, clean code, DRY and KISS. Keep changes surgical and update documentation in the same change when behavior changes.
- **AI-assisted work:** allowed. Generated code must meet the same verification and review rules as human-written code and must follow these conventions.
- **Verification:** run the project's lint, type-check and test commands and report real output before declaring a change complete. No such commands are configured yet.
- **Pending work:** anything not handled in a session is filed as a GitHub issue with a clear English description of the problem.

Detailed contribution rules will live in `CONTRIBUTING.md` (issue [#12](issues/12)).

## CI/CD

- `.github/workflows/ci.yml` runs `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` and the Svelte `check` and `build` scripts on pull requests and pushes to `main`. Jobs emit a skip notice until the scaffold from issue [#1](issues/1) exists.
- **Code quality:** this project is registered on [SonarCloud](https://sonarcloud.io/project/overview?id=rodabarbosa_REST_Debug) as project `rodabarbosa_REST_Debug` in organization `rodabarbosa`. It is the authoritative source for code health: open issues, code smells, duplication, coverage and quality gate status. Review it before starting a fix and after verification on every change; file unresolved findings as GitHub issues with clear English descriptions.
- `.github/workflows/sonarcloud.yml` scans that SonarCloud project and waits for the quality gate. It requires the repository secret `SONAR_TOKEN`, set with `gh secret set SONAR_TOKEN` (issue [#16](issues/16)). The scan is skipped on pull requests from forks and while no analyzable sources exist. Analysis settings live in `sonar-project.properties`.
- Copilot code review runs on pull requests targeting `main` through the `Copilot code review` repository ruleset (including pushes to PR branches). Do not weaken the ruleset without explicit approval.
- Required status checks are not wired into branch protection yet; that is tracked in issue [#11](issues/11).

## Roadmap

| # | Work item | Issue |
| --- | --- | --- |
| 1 | Rust + Tauri + Svelte foundation | [#1](issues/1) |
| 2 | Vertical-slice architecture baseline | [#2](issues/2) |
| 3 | REST request/response engine | [#3](issues/3) |
| 4 | gRPC client with protobuf support | [#4](issues/4) |
| 5 | SOAP/WSDL client runtime | [#5](issues/5) |
| 6 | OpenAPI schema import | [#6](issues/6) |
| 7 | WSDL schema import | [#7](issues/7) |
| 8 | Internationalization (en, pt, es, it) | [#8](issues/8) |
| 9 | Light and dark themes | [#9](issues/9) |
| 10 | Google Stitch UI prototypes | [#10](issues/10) |
| 11 | CI/CD quality gates | [#11](issues/11) |
| 12 | Contribution standards and AI policy | [#12](issues/12) |
| 13 | Test strategy and acceptance criteria | [#13](issues/13) |
| 14 | Remove legacy Qt/C++ prototype files | [#14](issues/14) |
| 16 | Configure `SONAR_TOKEN` for SonarCloud analysis | [#16](issues/16) |

## License

Released under the [MIT License](LICENSE).
