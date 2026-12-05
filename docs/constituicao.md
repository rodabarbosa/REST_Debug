---
type: constituicao
title: "Project Constitution — REST Debug"
description: "Non-negotiable governance principles binding every requirement triad of the REST Debug project."
resource: "./constituicao.md"
tags: [constituicao, governance]

sources:
  - type: document
    label: "Repository governance rules"
    url: "../AGENTS.md"
  - type: document
    label: "Project README"
    url: "../README.md"

generated:
  by: "Opencode — writer agent"
  timestamp: "2026-12-02T11:55:34Z"

verified:
  by: "Rodrigo Araujo Barbosa"
  timestamp: "2026-12-02T11:55:34Z"
  method: "inspection of repository governance sources"

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "constituicao"
  title_pt: "Project Constitution — REST Debug"
  version: 1.0.0
  skill_version: "documentation@2.0.1"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "02/12/2026"
  language: en
  language_note: "Repository AGENTS.md requires all project documentation in English; the documentation skill default (pt-BR) is overridden by the proximity rule (AGENTS.md, Section 5 — Resolution of Conflicts)."
---

# Project Constitution — REST Debug

## 1. Purpose

This document is the non-negotiable governance filter applied to every requirement triad (`req-XXXX.md`, `req-XXXX.spec`, `contract-XXXX.md`) produced for this project. When a local preference conflicts with a principle stated here, the principle prevails.

## 2. Principles of Architecture, Security, Data and Quality

### 2.1 Architecture

* **One-way dependencies:** the UI layer calls desktop-shell commands, which call the domain core. The domain core never imports, references or depends on the UI layer (`AGENTS.md`, "Working rules").
* **Vertical slices:** every feature owns its model, its transport binding, its shell command and its interface components. Shared primitives (transports, translation catalogs, theme tokens) live in common modules so slices stay small without becoming coupled (`README.md`, "Architecture").
* **Single owner per artifact:** each documentation artifact, decision record and source area has exactly one owning agent. Cross-artifact changes are coordinated through the root coordinator, never applied unilaterally.

### 2.2 Security and Privacy

* **No credentials in versioned files:** tokens, passwords and machine-local overrides are never committed. Local secret files are excluded from version control by the generated ignore file.
* **Secrets are masked in diagnostics only:** secret values are replaced by the redaction marker in trace output and never in what is actually transmitted.
* **No network calls from blocking threads:** long-running operations (network, version control) never execute on the thread that paints the interface.

### 2.3 Data

* **Textual, human-reviewable persistence:** the application stores its own state in plain-text documents that diff cleanly under version control, one document per significant entity.
* **Stable identifiers:** entities carry an identifier that survives renaming and reordering.
* **Deterministic ordering:** maps that are persisted or displayed are sorted by key, so opening and saving without edits produces no diff.
* **Versioned schema:** every persisted document carries a schema version so future format changes can be migrated.

### 2.4 Quality and Gates

* **Traceability:** every requirement keeps its business document, technical specification and executable contract synchronized, and every implemented symbol references the identifier of the requirement it serves.
* **Mandatory artifacts by applicability:** an application that exposes an interface keeps an interface-contract artifact; an application that persists data keeps a data dictionary; an application without a relational store states that explicitly instead of shipping an empty artifact.
* **Evidence, not assertion:** a change is only accepted when a deterministic observation command produces a real output.
* **Verification gates:** closing a requirement requires a cross-artifact analysis, a quality checklist and a `PASS` verdict from the specification readiness gate.
* **Language:** all project documentation, code, comments and issue descriptions are written in English (`README.md`, "Contributing").

## 3. Governance and Amendments

* **Approvers:** repository owner (project and scope decisions), architecture owner (structural decisions recorded as decision records), product owner (business acceptance).
* **Amendment procedure:** a change to this constitution is proposed as a decision record, reviewed by the owner, and applied here with a version increment and a history entry.
* **Precedence:** `constituicao.md` > `guardrails.md` > local preference > documentation-skill default.

## Change History

| Date | Author | Version | Change |
| :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 1.0.0 | Initial constitution for the REST Debug project |
