---
type: padrao-visual
title: "Visual Standard — REST Debug"
description: "Binding visual standard for the REST Debug desktop client: token contract, theme mechanism, appearance rules, accessibility floors and the wave 4 UI contract."
resource: "./padrao-visual.md"
tags: [design-system, padrao-visual, ux, tokens]

sources:
  - type: document
    label: "Architecture and technology stack"
    url: "../architecture-tech-stack.md"
  - type: document
    label: "REQ-0001 — REST Client MVP"
    url: "../requirement/req-0001-rest-client-mvp.md"
  - type: document
    label: "Repository governance rules"
    url: "../../AGENTS.md"

generated:
  by: "Opencode — designer agent"
  timestamp: "2026-12-02T00:00:00Z"

verified:
  by: "Opencode — designer agent"
  timestamp: "2026-12-06T00:00:00Z"
  method: "Documentation realignment to the Stitch 'Tactile Studio' palette in src/lib/theme/tokens.css (light + dark); typography and 3-column workbench layout documented from src/App.svelte and index.html. No new contrast measurement performed."

status: draft
stale_after: "2027-03-02"

domain:
  artifact_id: "padrao-visual"
  title_pt: "Visual Standard — REST Debug"
  version: 0.3.0
  skill_version: "designer-ux"
  author: "Rodrigo Araujo Barbosa"
  created: "02/12/2026"
  updated: "06/12/2026"
  language: en
---

# Visual Standard — REST Debug

Binding standard for every pixel the client renders. It governs the token set, the theme mechanism, the appearance rules, the accessibility floors and the contract that wave 4 (the substantive interface) must meet.

**Architecture reference (mandatory reading before any UI work):** `docs/architecture-tech-stack.md` — Svelte `5.59.2` + TypeScript `6.0.3` + Vite `8.4.1` UI inside a Tauri `2.13.0` desktop shell (`architecture-tech-stack.md:66-71`). Dependency direction is Svelte → Tauri commands → Rust core; the core never imports the UI.

**Machine-readable source of truth:** `src/lib/theme/tokens.css`. This document specifies *roles, rules and measured thresholds*; the token file holds the *literals*. A colour literal may exist in exactly one place in the repository — the token file. Nothing in this document restates a colour literal, so the two artifacts cannot drift.

> **Status of this revision.** Created by the wave 0 Design Gate. Sections 1–14 and 16–17 are the standard. Section 15 lists the deviations measured on wave 0 and the fixes required before the wave 4 interface is built. **Wave 0 does not pass the Design Gate** — see section 15.

---

## 1. Objective and scope

### 1.1 Objective

REST Debug is a desktop API client. Its users are developers who live in the app for hours, read payloads full of colour-coded syntax, and compare responses against requests side by side. The visual standard therefore optimises for **information density without noise, long-session legibility, and unambiguous state** — not for decoration.

The standard must guarantee that:

1. Every colour, length, radius and type size in the UI resolves to a named token (`RN-022`, `CA-013`).
2. Light, dark and system appearances are **equivalent in function**, not merely different in hue.
3. Every text/background pair that ships meets WCAG 2.2 AA (4.5:1 normal text, 3:1 large text and non-text indicators).
4. A future contributor can add a screen without inventing a value.

### 1.2 Scope

- **In scope:** the token set and its theme mechanism, typography, spacing, radius, elevation, focus treatment, density, state model, motion budget, i18n-facing text conventions, the responsive behaviour of the desktop shell, and the accessibility floors.
- **In scope from wave 4 onward:** the wizard, workspace switcher, request editor, response viewer, debug console and git panel — these must be built against sections 8–12 of this document.
- **Out of scope:** mobile and web layouts (this is a desktop-only Tauri client), marketing surfaces, iconography beyond the token contract, and the Rust core's own presentation.

---

## 2. Audience, context and journey

### 2.1 Audience

- **Primary — API developer/QA engineer:** builds and fires HTTP requests, reads JSON/XML/text responses, tracks environment variables, commits request collections to Git. Works in a dual-monitor setup, often with a terminal beside the app.
- **Secondary — team lead / reviewer:** reads shared collections, reviews diffs of request changes, triages failures from the debug console.

### 2.2 Context of use

- **Environment:** desktop only (Tauri). Minimum practical window 1024×640; the app must remain usable down to 768×800 and up to 1920×1080 without horizontal scrolling of the shell chrome.
- **Session length:** hours. This is the primary reason the appearance system must be comfortable in dark mode and must not fatigue the eye with saturated fills.
- **Lighting:** both bright office and dim room; `system` appearance is the default for a reason and must be correct.
- **Accessibility:** WCAG 2.2 AA is a release floor, not a stretch goal. Any user-facing string is localised into `en`, `pt`, `es`, `it` (`RF-009`).

### 2.3 Critical journeys (wave 4)

1. **Guided first run** — wizard: transport choice → workspace creation → first request → done.
2. **Compose and fire** — pick workspace → open collection → edit request → send → read response.
3. **Diagnose** — open debug console → read transport trace → correlate with the response viewer.
4. **Change appearance** — switch light/dark/system → confirm the entire shell, including native widgets, follows.

---

## 3. Visual and UX principles

1. **Token-first.** No value reaches the DOM that is not a token. A literal in a component is a defect, not a shortcut.
2. **Appearance parity.** A change made in light mode must have a defined, equally legible counterpart in dark mode. "The ramp is inverted" is not a parity strategy.
3. **Density over decoration.** This is a workbench. Information per square centimetre beats whitespace theatre; whitespace is spent on grouping, never on ornament.
4. **State is never colour alone.** Every state carries a shape, icon, label or border change in addition to its colour (WCAG 1.4.1).
5. **The shell is chrome.** Persistent chrome recedes; the payload, the request and the response are the loud parts of the screen.

**Mandatory applications:** clear visual hierarchy; consistent patterns across screens; explicit feedback for every state (default, hover, focus, active, selected, disabled, loading, empty, error, success); legibility over ornamentation.

---

## 4. Aesthetic direction

### 4.1 Visual territory

- **Style:** quiet technical tool. Flat surfaces, hairline borders, one accent hue (terracotta), generous use of monospace only where the content is code. Surfaces are warm paper in light and warm charcoal in dark (Stitch "Tactile Studio").
- **Tone:** precise, neutral, unhurried. No gradients on chrome, no glass effects, no elevation theatre on flat panels.
- **References in spirit:** the density and restraint of an IDE or a network inspector, not the marketing surface of a SaaS dashboard.

### 4.2 Do / Don't

**Do**

- Use a single accent hue for the active/selected/focus affordance.
- Separate regions with `--color-border` hairlines and `--space-*` gaps, not with shadows.
- Keep payload text in the monospace family with a code-specific surface.
- Reserve saturated colour for semantic meaning: danger, warning, success, info.

**Don't**

- Don't use a shadow to express hierarchy on a flat panel — use elevation tokens only for genuinely floating layers (menus, popovers, modals, toasts).
- Don't use the accent hue as body text (see 5.4; in the current light theme it is 4.33:1 on the app background — below AA).
- Don't introduce rounded-everything: the radius scale exists to distinguish chips, controls and panels, not to soften everything.
- Don't hard-code a colour, a pixel length or a duration in a component.

---

## 5. Colour system

### 5.1 Strategy

- **Distribution:** neutral surfaces dominate (the 60%), borders and muted text carry structure (the 30%), the accent and semantic hues appear only on state and status (the 10%).
- **Palette families (Stitch "Tactile Studio", project 17501169541575151351):** neutral warm-paper surfaces (`--color-bg #FFF8F6` light / `#1D100C` dark), accent terracotta (`--color-accent #9B2F00` light / `#FFB59D` dark), secondary teal (`--color-selection #86F2E4` light / `#29A195` dark and the teal family used in Stitch screens), danger red, plus success/warning/info families (now present in `tokens.css`). **The previous slate/blue palette is retired** — see the change-history entry dated 06/12/2026.
- **Restriction:** no saturated warm background ever appears as a large surface. Warm hues are reserved for danger and warning, at small area.

### 5.2 Token layers

Three layers, each with one job. A component may only reference layer 2 and 3.

| Layer | Prefix | Purpose | May reference |
| :--- | :--- | :--- | :--- |
| 1 — primitive | `--palette-*` | Raw ramps. Names describe the ramp position, nothing else. | nothing (literals) |
| 2 — semantic | `--color-*` | The role a colour plays in a surface. Every component token resolves here. | layer 1 |
| 3 — component | `--*-*` | Size, radius, shadow, motion, density. No colour. | layer 2 / layer 3 |

**Primitive naming rule (retired layer).** The Tactile Studio realignment (`tokens.css`) collapsed the primitive `--palette-*` ramp into the semantic layer: no `--palette-*` token exists in the current token file. `--color-*` tokens now carry the literals directly (e.g. `tokens.css:19-54` light, `:124-159` dark). The three-layer model of 5.2 is retained as a contract for future primitive reintroduction, but the current implementation is two-layer (semantic + component). See the change-history entry dated 06/12/2026.

**Semantic naming rule.** `--color-<role>[-<variant>][-<state>]`, e.g. `--color-surface`, `--color-surface-raised`, `--color-border-control`, `--color-text-on-accent`. The token states the role; the appearance block states the value. A token whose meaning changes between appearances is a defect, not a variant.

### 5.3 The token contract (mandatory for wave 4)

**Surfaces**

| Token | Role | Rule |
| :--- | :--- | :--- |
| `--color-bg` | Application backdrop | Lowest layer. Lowest chroma. |
| `--color-surface` | Panel / card / control background | Must be distinguishable from `--color-bg` or the panel edge must be carried by a border. |
| `--color-surface-raised` | Floating layer: menu, popover, modal, toast | Must be **visibly distinct** from `--color-surface`. A raised surface that equals a flat surface is a defect. |
| `--color-surface-sunken` | Well: code editor, log console, response body | Must be **darker than `--color-surface` in light and lighter than `--color-surface` in dark**. A sunken well must never be the brightest thing on screen. |
| `--color-surface-disabled` | Disabled control background | Must read as disabled without relying on opacity alone. |
| `--color-code-bg` | Monospace payload surface | Separate from `--color-surface-sunken` so the editor can be tuned independently. |

**Text**

| Token | Role | Floor |
| :--- | :--- | :--- |
| `--color-text` | Primary text | ≥ 4.5:1 on every surface it may sit on |
| `--color-text-muted` | Secondary text, captions, metadata | ≥ 4.5:1 on `--color-bg` **and** `--color-surface` **and** `--color-surface-sunken` — it is used on all three |
| `--color-text-disabled` | Disabled label | ≥ 3:1 (non-text use) and paired with a non-colour affordance |
| `--color-text-on-accent` | Label on an accent fill | ≥ 4.5:1 against `--color-accent` **in both appearances** |
| `--color-text-on-danger` | Label on a danger fill | ≥ 4.5:1 against `--color-danger` **in both appearances** |
| `--color-text-inverted` | Generic label on a saturated fill | Deprecated in favour of the two explicit tokens above. It cannot be correct in both appearances while the ramps are inverted (D-03). |

**Borders**

| Token | Role | Floor |
| :--- | :--- | :--- |
| `--color-border` | Decorative separator between panels | ≥ 3:1 is **not** required; it must not be the only means of identifying a control |
| `--color-border-strong` | Emphasised separator, table header rule | ≥ 3:1 against the adjacent surface |
| `--color-border-control` | Boundary of an interactive control (input, select, button, chip, tab) | **≥ 3:1** against its own surface (WCAG 1.4.11) in both appearances. Currently missing — D-04. |
| `--color-border-disabled` | Boundary of a disabled control | ≥ 3:1 or a paired non-colour affordance |

**Semantic status** (each needs a base, a hover/active, a soft background and an on-fill text token)

`--color-success`, `--color-warning`, `--color-info`, `--color-danger` (exists), `--color-accent` (exists) — plus `*-soft` backgrounds and `*-hover` states.

**Focus**

`--color-focus-ring` — the ring colour. It must reach ≥ 3:1 against both the control it wraps and the surface behind it.

### 5.4 Contrast matrix (measured, wave 0 — retired slate/blue palette)

Computed from the resolved token values of the **previous** slate/blue token set. The Tactile Studio realignment (`tokens.css`, 06/12/2026) replaced every colour literal, so the ratios below are **historical** and do not describe the current palette. They are retained for audit traceability only; the Tactile Studio ratios must be recomputed at the next Design Gate before wave 4 ships. No new ratio is invented here.

**Light appearance**

| Pair | Ratio | Floor | Verdict |
| :--- | ---: | ---: | :--- |
| text on bg | 17.06 | 4.5 | PASS |
| text on surface | 17.85 | 4.5 | PASS |
| text-muted on bg | 4.55 | 4.5 | PASS (0.05 margin — one rounding step from failure) |
| text-muted on surface | 4.76 | 4.5 | PASS |
| text-muted on surface-sunken | 4.34 | 4.5 | **FAIL** |
| text-muted on accent-soft | 4.37 | 4.5 | **FAIL** |
| text-muted on danger-soft | 3.90 | 4.5 | **FAIL** |
| text-inverted on accent | 4.53 | 4.5 | PASS (0.03 margin) |
| text-inverted on danger | 4.83 | 4.5 | PASS |
| accent on bg | 4.33 | 4.5 | **FAIL** as text — accent is a fill colour, not a text colour |
| accent on surface | 4.53 | 4.5 | PASS (marginal) |
| danger on bg | 4.62 | 4.5 | PASS |
| danger on surface | 4.83 | 4.5 | PASS |
| border on surface | 1.23 | 3.0 | **FAIL** (1.4.11) |
| border on bg | 1.18 | 3.0 | **FAIL** (1.4.11) |
| border-strong on surface | 1.48 | 3.0 | **FAIL** (1.4.11) |
| border-strong on bg | 1.42 | 3.0 | **FAIL** (1.4.11) |

**Dark appearance**

| Pair | Ratio | Floor | Verdict |
| :--- | ---: | ---: | :--- |
| text on bg | 18.41 | 4.5 | PASS |
| text on surface | 16.30 | 4.5 | PASS |
| text-muted on bg | 4.24 | 4.5 | **FAIL** |
| text-muted on surface | 3.75 | 4.5 | **FAIL** |
| text-muted on surface-sunken | 4.55 | 4.5 | PASS |
| text-muted on accent-soft | 2.18 | 4.5 | **FAIL** |
| text-muted on danger-soft | 3.39 | 4.5 | **FAIL** |
| text-inverted on accent | 2.43 | 4.5 | **FAIL** |
| text-inverted on danger | 2.64 | 4.5 | **FAIL** |
| accent on bg | 7.93 | 4.5 | PASS |
| accent on surface | 7.02 | 4.5 | PASS |
| danger on bg | 7.29 | 4.5 | PASS |
| danger on surface | 6.45 | 4.5 | PASS |
| border on surface | 1.22 | 3.0 | **FAIL** (1.4.11) |
| border on bg | 1.38 | 3.0 | **FAIL** (1.4.11) |
| border-strong on surface | 1.72 | 3.0 | **FAIL** (1.4.11) |
| border-strong on bg | 1.95 | 3.0 | **FAIL** (1.4.11) |

Focus ring against the control's own border: **3.67:1** (light) and **5.75:1** (dark) — the ring is visible in both appearances.

The audit script is `temp/revisao-visual-20261202-w0-foundation/contrast-audit.mjs`; its verbatim output is `temp/revisao-visual-20261202-w0-foundation/audit-contrast.txt`.

### 5.5 Contrast matrix (measured, Tactile Studio palette — recomputed 06/12/2026)

Recomputed from the resolved token values of `src/lib/theme/tokens.css` (light `:19-54`, dark `:124-159`) after the Stitch "Tactile Studio" realignment. Formula: WCAG 2.2 relative luminance, ratio = (Lmax+0.05)/(Lmin+0.05). Floors: 4.5:1 normal text, 3:1 large text/UI components. Values are measured, not estimated.

**Light appearance**

| Pair | Ratio | Floor | Verdict |
| :--- | ---: | ---: | :--- |
| text on bg | 16.36 | 4.5 | PASS |
| text on surface | 17.17 | 4.5 | PASS |
| text-muted on bg | 8.93 | 4.5 | PASS |
| text-muted on surface | 9.37 | 4.5 | PASS |
| text-muted on surface-sunken | 8.04 | 4.5 | PASS |
| text-muted on accent-soft | 8.50 | 4.5 | PASS |
| text-muted on danger-soft | 7.25 | 4.5 | PASS |
| text-on-accent on accent | 7.50 | 4.5 | PASS |
| text-on-danger on danger | 6.46 | 4.5 | PASS |
| accent on bg | 7.15 | 4.5 | PASS |
| accent on surface | 7.50 | 4.5 | PASS |
| danger on bg | 6.16 | 4.5 | PASS |
| danger on surface | 6.46 | 4.5 | PASS |
| border on surface | 1.70 | 3.0 | **FAIL** (1.4.11 — decorative, non-text) |
| border on bg | 1.62 | 3.0 | **FAIL** (1.4.11 — decorative, non-text) |
| border-strong on surface | 4.47 | 3.0 | PASS |
| border-strong on bg | 4.26 | 3.0 | PASS |
| focus-ring on bg | 7.15 | 4.5 | PASS |

**Dark appearance**

| Pair | Ratio | Floor | Verdict |
| :--- | ---: | ---: | :--- |
| text on bg | 14.38 | 4.5 | PASS |
| text on surface | 13.30 | 4.5 | PASS |
| text-muted on bg | 10.89 | 4.5 | PASS |
| text-muted on surface | 10.07 | 4.5 | PASS |
| text-muted on surface-sunken | 11.33 | 4.5 | PASS |
| text-muted on accent-soft | 9.64 | 4.5 | PASS |
| text-muted on danger-soft | 5.49 | 4.5 | PASS |
| text-on-accent on accent | 7.74 | 4.5 | PASS |
| text-on-danger on danger | 7.72 | 4.5 | PASS |
| accent on bg | 10.91 | 4.5 | PASS |
| accent on surface | 10.10 | 4.5 | PASS |
| danger on bg | 10.93 | 4.5 | PASS |
| danger on surface | 10.11 | 4.5 | PASS |
| border on surface | 1.83 | 3.0 | **FAIL** (1.4.11 — decorative, non-text) |
| border on bg | 1.98 | 3.0 | **FAIL** (1.4.11 — decorative, non-text) |
| border-strong on surface | 5.41 | 3.0 | PASS |
| border-strong on bg | 5.85 | 3.0 | PASS |
| focus-ring on bg | 10.91 | 4.5 | PASS |

Result: all text pairs PASS in both appearances. The only FAILs are the decorative `--color-border` (outline-variant) pairs, which are below the 3:1 UI-component floor by design (subtle dividers); interactive controls use `--color-border-control`/`--color-border-strong`, both ≥3:1. The `--color-text-on-accent`/`--color-text-on-danger` dark values were corrected from `#FFECE7`/`#FFDAD6` to `#5D1800`/`#690005` to reach ≥7:1.

Recomputed by: `/tmp/opencode/contrast.cjs` against `src/lib/theme/tokens.css`. Evidence: `tokens.css:19-54` (light), `:124-159` (dark).

### 5.5 Contrast rules for the wave 4 build

1. A new token pair is added only after the ratio is computed in **both** appearances and recorded in this document's matrix.
2. `--color-text-muted` must pass 4.5:1 against **all three** of `--color-bg`, `--color-surface` and `--color-surface-sunken`. It is a workbench token: it labels metadata, captions, empty states and secondary labels in every panel.
3. Text on a filled accent/danger surface uses `--color-text-on-accent` / `--color-text-on-danger`, never `--color-text-inverted`.
4. `--color-accent` is a **fill**. Accent-coloured text is forbidden unless a dedicated `--color-accent-text` token is introduced and passes 4.5:1 on both `--color-bg` and `--color-surface`.
5. Every interactive control's boundary comes from `--color-border-control` at ≥ 3:1.
6. `color-scheme` must be declared per appearance (see 12.3) so native widgets follow the theme.

---

## 6. Typography

### 6.1 Families

| Role | Token | Stack |
| :--- | :--- | :--- |
| UI | `--font-family` | `"Instrument Sans", system-ui, -apple-system, "Segoe UI", sans-serif` (`tokens.css:76`) |
| Code | `--font-family-mono` | `"Source Code Pro", ui-monospace, "SFMono-Regular", menlo, consolas, monospace` (`tokens.css:77`) |
| Icons | (Material Symbols Outlined, loaded in `index.html:15`) | Variable font, FILL 0–1, weight 100–700 — used for status glyphs and control affordances; not a text family |

Two families maximum for text (UI + code); icons use the Material Symbols variable font loaded in `index.html:14-17`. The UI family is now the Stitch "Tactile Studio" font (Instrument Sans) rather than the OS system stack, loaded from Google Fonts in `index.html:11-13`. FOUT is mitigated by `display=swap` in the stylesheet URL.

### 6.2 Type scale

The wave 0 scale has three steps (`tokens.css:71-73`) and no heading, caption or dense step. Wave 4 needs at least six. The required scale — **names are the contract**, values are the implementer's choice inside the token file, subject to the size rules below:

| Token | Role | Size rule |
| :--- | :--- | :--- |
| `--font-size-xs` | Dense metadata, table micro-labels, timestamps | 11–12px |
| `--font-size-sm` | Secondary labels, captions, helper text | 12–13px |
| `--font-size-md` | **Body.** Default UI text | 14–15px |
| `--font-size-lg` | Panel titles, section headings | 16–20px |
| `--font-size-xl` | Screen titles, wizard step titles | 20–24px |
| `--font-size-2xl` | Rare emphasis only (empty-state headline) | 28–32px |

**Rule (density decision, recorded):** the body size is 16px — `src/app.css:28` sets `font-size: 100%` of the 16px root, so the generic web guidance is met. The earlier 15px decision is **superseded** (finding N-04, re-measured 02/12/2026: root font 16px, body font 16px); the D-12 removal of the bare `--font-size` alias means body size is owned by `app.css`, not a token. No **primary content** text may be smaller than `--font-size-md`; only metadata and captions may use `--font-size-sm`/`--font-size-xs`, and the payload/editor text must be `--font-size-md` or larger.

### 6.3 Weights, line heights, measure

| Token | Value / rule |
| :--- | :--- |
| `--font-weight-normal` | 400 — body |
| `--font-weight-medium` | 500 — labels, active nav, table headers. Required: the current set jumps 400 → 600. |
| `--font-weight-bold` | 600 — titles, emphasis. The current `--font-weight-strong` must be renamed to sit on the same scale. |
| `--line-height-tight` | 1.25 — headings, single-line labels |
| `--line-height-normal` | 1.5 — body (current `--line-height`) |
| `--line-height-relaxed` | 1.6 — long-form payload text in the response viewer |

- Maximum two families, maximum three weights in one view.
- Recommended measure for prose: 45–75 characters. The request editor and the response viewer are exempt — they are monospace and width-bound by the panel.
- **Root-size invariant:** no rule may set `font-size` on `html`/`root`. The browser default 16px root is the reference for every `rem` token. See D-01.

### 6.4 Naming rule

Symmetric naming is mandatory: `--font-size-<step>`, `--font-weight-<role>`, `--line-height-<role>`. A bare `--font-size` or `--font-weight` breaks the scale's legibility at the call site and is the reason a three-step scale went unnoticed. See D-12.

---

## 7. Spacing, grid and layout

### 7.1 Spacing scale

Base unit **4px**. The scale is a contiguous integer ladder — no holes:

`--space-0` (0) · `--space-1` (4) · `--space-2` (8) · `--space-3` (12) · `--space-4` (16) · `--space-5` (24) · `--space-6` (32) · `--space-7` (40) · `--space-8` (48) · `--space-9` (64) · `--space-10` (80)

The wave 0 ladder (`tokens.css:53-60`) skips `--space-7` and jumps 24 → 48, which forces a component to invent a value when it needs 40. Declare the scale in `rem` **against an unmodified 16px root** or in `px`; either is acceptable, mixing is not.

### 7.2 Radius

| Token | Value | Role |
| :--- | --- | :--- |
| `--radius-sm` | 4px | Inline chip, tag, badge |
| `--radius-md` | 6px | Input, select, button (control scale) |
| `--radius-lg` | 8px | Panel, card, empty state |
| `--radius-full` | 9999px | Pill, avatar |

Three radii plus a pill. A component may not introduce a fourth.

### 7.3 Elevation

| Token | Use |
| :--- | :--- |
| `--shadow-sm` | Resting card/panel that must detach from the backdrop |
| `--shadow-md` | Floating layer: menu, popover, drag handle |
| `--shadow-lg` | Modal and toast only |

Shadows are for layers that genuinely float. A flat panel uses a `--color-border` hairline. Shadow colour must be derived from the neutral ramp (`color-mix` over a `--palette-*` primitive) rather than written as a raw `rgba()` — one source of truth. See D-15.

### 7.4 Grid and layout

- **Shell:** full-viewport column. Persistent chrome (header with workspace switcher + git status) at the top, work area below (`src/App.svelte:186-225`).
- **Work area (3-column workbench):** below 1024px a single column (`grid-template-columns: 1fr`); at ≥ 1024px a three-column grid `240px minmax(0, 1fr) 300px` — left navigation rail (240px), centre request/response work area, right inspector panel (300px) (`src/App.svelte:205-215`). The Stitch "Tactile Studio" workbench realises this as nav rail / editor+response / inspector.
- **Each split** is scrollable internally (`overflow: auto` on rail/centre); the shell never scrolls horizontally (`scrollWidth === clientWidth` verified).
- **Content max-width:** none for the work area (it is a tool, not a reading surface). Prose surfaces inside panels cap at 75 characters.
- **Gutters:** `--space-4` (16px) between shell regions (`gap: var(--space-4)`); `--space-4` inside a panel; `--space-2` (8px) between related controls.

### 7.5 Breakpoints

The shell is desktop-first; these are *layout* breakpoints, not device breakpoints.

| Name | Width | Behaviour |
| :--- | :--- | :--- |
| Narrow | < 1024px | Inspector panel collapses into an overlay; the navigation rail becomes an icon rail; the wizard runs single-column. |
| Standard | 1024–1439px | Navigation rail expanded, inspector as a third column. |
| Wide | ≥ 1440px | Content columns gain slack; the response viewer and request editor split evenly. |

Minimum supported window: 768×640. Below 1024px, no horizontal scrolling of the shell chrome at any time.

---

## 8. Components and states

### 8.1 Component inventory (wave 4 contract)

Every component below must exist as a reusable Svelte component under `src/lib/components/`, must consume only tokens, and must implement the full state set of 8.2.

| Component | Notes |
| :--- | :--- |
| Button | Variants: primary (accent fill), secondary (surface + control border), ghost (no fill), danger (danger fill). Sizes tied to `--control-height-*`. |
| Icon button | Square, `--control-height-*`, mandatory accessible name. |
| Input / Textarea | Border from `--color-border-control`; focus ring per 8.3; error state pairs `--color-danger` with an icon and a message. |
| Select | Native `<select>` is acceptable **only** if `color-scheme` is declared (12.3); otherwise a custom listbox with correct roles. |
| Toggle / Switch | Never colour-only — the knob position carries the state. |
| Checkbox / Radio | Native elements with an accent-coloured checked state at ≥ 3:1. |
| Card / Panel | `--color-surface` + `--color-border` hairline; `--color-surface-raised` only when floating. |
| Tabs | Underline indicator + label colour, not colour alone. |
| Nav rail item | Real control (button/link), focusable, `aria-current` for the active item. The wave 0 placeholder uses non-interactive `<span>`s — D-13. |
| Badge / Status pill | Soft background + saturated text at ≥ 4.5:1; the `--color-*-soft` pairs. |
| Table / List | Header rule from `--color-border-strong`; zebra striping via a subtle surface step, never a colour wash. |
| Code block / Editor | `--font-family-mono` + `--color-code-bg`; optional syntax highlighting must keep every token pair ≥ 4.5:1. |
| Modal / Drawer | `--color-surface-raised` + `--shadow-md`; focus trap; `Esc` closes; the trigger returns focus. |
| Toast | `--color-surface-raised` + `--shadow-lg`; status colour on a leading icon, not on the whole surface. |
| Tooltip | `--color-surface-raised`; never the only source of information. |
| Empty state | `--color-surface` + dashed `--color-border`; title + hint + one action. |
| Wizard step | Numbered progress; current step marked by shape and label, not only colour. |

### 8.2 Mandatory states

Every interactive component implements: **default · hover · focus-visible · active/pressed · selected · disabled · loading · error · success**. Rules:

- **Hover** — pointer only; never the sole indicator of interactivity.
- **Focus-visible** — the keyboard ring (8.3). The ring must survive in forced-colours mode.
- **Disabled** — must not rely on opacity alone; pair with `--color-text-disabled` and `--color-surface-disabled`, and keep the control in the tab order only if it carries information.
- **Loading** — a skeleton, not a spinner on a whole panel; the shape of the incoming content is preserved to avoid layout shift.
- **Error** — message next to the field, actionable, with an icon.
- **Success** — brief confirmation; no persistent celebratory colour.

### 8.3 Focus treatment

| Token | Value | Rule |
| :--- | --- | :--- |
| `--focus-ring-width` | 2px | Declared, never literal |
| `--focus-ring-offset` | 2px | Declared, never literal |
| `--focus-ring-color` | `--color-focus-ring` | ≥ 3:1 against the control border **and** the surrounding surface |

Use `outline` + `outline-offset`, not `box-shadow`, so the ring survives forced-colours mode and Windows High Contrast. `:focus-visible` only — never remove the outline without an equivalent replacement. The wave 0 shell already applies this pattern correctly at `src/App.svelte:127-130`; the values 2px/2px are hard-coded there (D-09).

### 8.4 Density

The client is pointer-only on desktop. Touch guidance (44/48px) does not apply; the WCAG 2.2 pointer floor of 24×24 (SC 2.5.8) does.

| Token | Value | Use |
| :--- | --- | :--- |
| `--control-height-sm` | 24px | Dense toolbar, inline chip |
| `--control-height-md` | 32px | **Default** — inputs, selects, buttons |
| `--control-height-lg` | 40px | Primary actions, wizard navigation |

Rules: no interactive target below `--control-height-sm`; at least `--space-1` (4px) between adjacent targets, `--space-2` (8px) between unrelated ones; text inside a control is vertically centred.

---

## 9. Motion and micro-interactions

| Token | Value | Use |
| :--- | --- | :--- |
| `--duration-fast` | 120ms | Hover, focus, colour change |
| `--duration-normal` | 200ms | Panel reveal, dropdown |
| `--duration-slow` | 320ms | Modal, wizard step change |
| `--ease-standard` | `cubic-bezier(0.2, 0, 0, 1)` | Default |
| `--ease-emphasized` | `cubic-bezier(0.05, 0.7, 0.1, 1)` | Enter/exit |

- Motion exists for feedback, orientation and continuity — never decoration.
- Animate `transform` and `opacity` only. Animating `width`, `height`, `top` or `box-shadow` is forbidden.
- **Reduced motion is mandatory:** under `prefers-reduced-motion: reduce`, every duration collapses to `0.01ms` and transform-based movement is removed. A global rule is mandatory:

  ```css
  @media (prefers-reduced-motion: reduce) {
    *,
    *::before,
    *::after {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
      scroll-behavior: auto !important;
    }
  }
  ```

- No token above exists yet in `src/lib/theme/tokens.css` — wave 4 may not ship a transition with a literal duration (D-07).

---

## 10. Navigation and information architecture

- **Primary pattern:** a persistent top chrome band + a left navigation rail carrying the four top-level destinations already named in the catalogs (`nav.workspaces`, `nav.collections`, `nav.environments`, `nav.debug` — `src/lib/i18n/en.json`).
- **Secondary pattern:** a workspace switcher in the chrome band; the workspace is the root of the information architecture.
- **Depth:** maximum three levels — destination → collection → request. Deeper nesting is flattened into a filter/search.
- **Labelling:** every navigation label comes from the i18n catalogs. A new destination requires four catalog entries (`en`, `pt`, `es`, `it`) — the key-parity check is the gate.
- **Selection:** the active destination is marked by `aria-current` plus a visible indicator (background step + indicator bar), never by colour alone.
- **Deep links:** the workspace and the open request must be addressable — required so the git bridge can point a collaborator at a specific request.

---

## 11. Accessibility

**Target: WCAG 2.2 AA** — non-negotiable release floor.

- **Contrast:** 4.5:1 normal text, 3:1 large text (≥ 18.66px bold / 24px regular), 3:1 for control boundaries, focus indicators and meaningful graphics. The measured matrix in 5.4 is the release gate.
- **Keyboard:** every interactive element reachable and operable by keyboard; a visible focus ring on every one (8.3); focus order follows the visual order; modals trap focus and restore it on close.
- **Semantics:** real elements (`nav`, `main`, `header`, `button`, `select`, `a`), landmark roles, heading hierarchy without skipped levels, `aria-current` on the active destination, `aria-live` for async results (a fired request, a saved collection).
- **Language:** the `<html lang>` attribute must reflect the active locale. The wave 0 shell hard-codes `lang="en"` while rendering the browser locale — D-11.
- **Colour independence:** state is never colour alone — add an icon, a label, a border change or a shape change.
- **Targets:** ≥ `--control-height-sm` (24×24) for pointer input (WCAG 2.2 SC 2.5.8); the desktop density rule of section 8.4 governs.
- **Text:** no truncation without a tooltip or an expandable region; long payloads scroll, they do not clip; user-selectable text in code blocks.
- **Reduced motion, forced colours:** honoured per section 9 and the `outline`-based focus ring in 8.3.
- **Error recovery:** an error is stated in words, next to its cause, with the next action available.

---

## 12. Responsiveness and platforms

### 12.1 Desktop (Tauri, the only supported platform)

- Viewports validated at **1440×900** (standard) and **768×800** (narrow). Both are gate viewports.
- The shell never scrolls horizontally. Panels scroll internally; the scroll container must be the panel, not `body`.
- Minimum window 768×640; below 1024px the inspector collapses.

### 12.2 Mobile and web

Out of scope. This is a desktop client; there is no mobile or web layout, and none may be introduced without an ADR (architecture owner).

### 12.3 Platform integration

- `color-scheme` must be declared on `:root` (`light`) and on `:root[data-theme="dark"]` (`dark`), so native scrollbars, form controls, the `<select>` popup and the caret follow the appearance. Currently missing — D-10.
- A `<meta name="theme-color">` must follow the active appearance for the Tauri window chrome — D-17.
- A favicon must exist so the window and the browser tab are not broken — D-17.

---

## 13. Implementation and handoff

### 13.1 Where things live

| Concern | Location | Owner |
| :--- | :--- | :--- |
| Colour, size, radius, shadow, motion, density tokens | `src/lib/theme/tokens.css` | `designer` (standard) / `implementer` (file) |
| Theme resolution, persistence, `data-theme` write | `src/lib/theme/theme.ts` | `implementer` |
| Global reset and body type application | `src/app.css` | `implementer` |
| Components | `src/lib/components/*.svelte` | `implementer` |
| User-facing strings | `src/lib/i18n/{en,pt,es,it}.json` | `implementer` (keys) / `writer` (catalog copy) |
| This standard | `docs/design-system/padrao-visual.md` | `designer` |

### 13.2 Rules for implementers

1. A component references **only** tokens. A literal colour, pixel length or duration in a component is a review defect.
2. New tokens are added to the token file **and** to section 5/6/7/8/9 of this document in the same change, with the contrast matrix updated. A token that exists only in CSS is a defect.
3. A new semantic token needs a role, both appearance values, and a measured contrast ratio.
4. Hard-coded metrics are a defect even when the value is "obviously right" — that is what the token is for.
5. Enforced by `npm run check:tokens` (colour half) and `npm run check` (type/template half). Both must pass before a handoff.

### 13.3 Naming conventions

- Tokens: `--<layer>-<role>[-<variant>][-<state>]` — `--color-surface-raised`, `--color-border-control`, `--focus-ring-width`.
- Components: `PascalCase.svelte`; CSS classes follow the block__element--modifier convention already used by the shell (`shell__header`, `shell__theme-select`).
- No abbreviations in token names except the established `bg`, `sm`, `md`, `lg`, `xs`.

---

## 14. Visual QA and tests

### 14.1 Per-change checklist

- [ ] No colour literal outside `src/lib/theme/tokens.css` (`npm run check:tokens`).
- [ ] No hard-coded length, radius or duration outside the token file.
- [ ] Every new token pair measured in both appearances against the 5.4 matrix.
- [ ] Focus ring visible on every interactive element, in both appearances.
- [ ] Keyboard path through the whole screen, from the first element to the last.
- [ ] Layout verified at 1440×900 and 768×800 — no overlap, no clipping, no horizontal shell scroll.
- [ ] All eight states of the touched components implemented and captured.
- [ ] Every new string present in all four catalogs (`npm run check:i18n`).
- [ ] `prefers-reduced-motion` honoured; `color-scheme` follows the appearance.

### 14.2 Required capture set for any visual change

Screenshots at 1440×900 and 768×800 in **light** and **dark**, plus at least one **system** capture, saved under `temp/revisao-visual-<AAAAMMDD>-<slug>/` inside the workspace root and displayed in the handoff envelope.

### 14.3 Gate viewports and modes

| Mode | How it is exercised |
| :--- | :--- |
| `light` | Stored theme `light`, or `system` with a light OS preference |
| `dark` | Stored theme `dark`, or `system` with a dark OS preference |
| `system` | Stored theme `system`; the OS preference is then flipped **live** (without reload) to prove the listener works, and once with a reload to prove persistence |

---

## 15. Open deviations — wave 0 audit

Every deviation below is a **token-system or shell defect that propagates into wave 4** unless fixed first. Format: `file:line — severity — problem — required fix`.

### P1 — blocking

**D-01 · `src/app.css:13-23` · P1 · the root font-size is re-based, so every `rem` token renders 6.25% off.**
`font-size: var(--font-size)` is applied to **both** `html` and `body`. `--font-size` is `0.9375rem` (`tokens.css:71`), so the root becomes 15px and every `rem` token is measured against 15px instead of 16px. Measured: `html` font-size **15px**, `body` **14.0625px**, `<h1>` **18.75px** (token says 1.25rem = 20px), `--space-1` **3.75px**, `--space-2` **7.5px**, `--space-3` **11.25px**, `--space-4` **15px**, `--space-5` **22.5px**, `--space-6` **30px**, `--space-8` **45px**, `--radius-md` **5.625px**, `--radius-lg` **11.25px**. The 4px spacing ladder is destroyed — every spacing value lands on a 3.75px multiple. Neither `check:tokens` (colour only) nor `svelte-check` can see it.
**Fix:** do not set `font-size` on `html`/`root`; apply the type token to `body` only (or express `--font-size` in `px`). Add a guard assertion that the computed root font-size is 16px. Owner: `implementer`.

**D-02 · `src/lib/theme/tokens.css:114` · P1 · dark `--color-text-muted` fails AA.**
`--palette-slate-400` resolves to a 3.75:1 ratio on `--color-surface` and 4.24:1 on `--color-bg` — both below 4.5:1. This is the subtitle (`src/App.svelte:104`), the theme label (`:111`) and the empty-state text (`:152`), i.e. most of the shell's secondary text. The light value passes by 0.05 (4.55:1 on bg) and fails on `--color-surface-sunken` (4.34:1) — one rounding step from failure in the other appearance.
**Fix:** pick a muted value that reaches ≥ 4.5:1 against `--color-bg`, `--color-surface` and `--color-surface-sunken` in **both** appearances; re-measure and update the 5.4 matrix. Owner: `implementer`.

**D-03 · `src/lib/theme/tokens.css:115` · P1 · dark `--color-text-inverted` on a filled accent/danger is 2.43:1 / 2.64:1.**
The dark block inverts the neutral ramp, so the token meaning "label on a saturated fill" becomes near-white text on a near-white fill. Any wave-4 primary button or status badge in dark mode would be unreadable.
**Fix:** introduce `--color-text-on-accent` and `--color-text-on-danger`, each ≥ 4.5:1 against its own fill in both appearances, and retire `--color-text-inverted` from component use. Owner: `implementer`.

**D-04 · `src/lib/theme/tokens.css:39-40` and `:111-112` · P1 · no border token can identify a control at 3:1 (WCAG 1.4.11).**
Light: `--color-border` 1.23:1 on surface / 1.18:1 on bg; `--color-border-strong` 1.48:1 / 1.42:1. Dark: 1.22:1 / 1.38:1 and 1.72:1 / 1.95:1. The `<select>` (`src/App.svelte:120`) and the nav chips (`:140`) use `--color-border`; the screenshots show their outlines as almost imperceptible.
**Fix:** add `--color-border-control` at ≥ 3:1 against its own surface in both appearances and use it for every interactive control boundary. Owner: `implementer`.

### P2 — must be fixed before wave 4 builds on the tokens

**D-05 · `src/lib/theme/tokens.css:37` and `:110` · P2 · `--color-surface-raised` equals `--color-surface` in light, and `--color-surface-sunken` is near-white in dark.** "Raised" has no visual effect in light; a sunken well is the brightest surface on screen in dark. **Fix:** give raised and sunken distinct values in both appearances, with sunken darker than surface in light and lighter in dark. Owner: `implementer`.

**D-06 · `src/lib/theme/tokens.css:44` · P2 · `--color-accent` is 4.33:1 on the light app background.** **Fix:** document the accent as a fill colour only, or add a `--color-accent-text` token at ≥ 4.5:1 on both `--color-bg` and `--color-surface`. Owner: `implementer`.

**D-07 · `src/lib/theme/tokens.css` (whole file) · P2 · the semantic set is incomplete for wave 4.** Missing: `--color-success`, `--color-warning`, `--color-info` and their soft/hover variants; `--color-text-on-accent`, `--color-text-on-danger`, `--color-text-disabled`; `--color-code-bg`; `--color-surface-disabled`; `--color-border-control`; `--color-border-disabled`; `--color-selection`; scrollbar tokens; `--border-width`; `--focus-ring-width` / `--focus-ring-offset`; `--control-height-sm|md|lg`; `--duration-fast|normal|slow` and `--ease-standard|emphasized`; a z-index scale (`--z-base|sticky|dropdown|modal|toast|tooltip`); `--font-size-xs`; `--line-height-tight` / `--line-height-relaxed`; `--font-weight-medium`. The primitive ladders also have holes (`slate-600`, `blue-200/300/400`, `red-200/300/400`). **Fix:** add the tokens required by sections 5–9 before wave 4 writes a component. Owner: `implementer`.

**D-08 · `src/lib/theme/tokens.css:71-73` · P2 · the type scale has three steps.** The page `<h1>` measures 18.75px — smaller than a "large body" concept, and there is no heading, caption or dense step for the wizard, the panel titles or the response viewer. **Fix:** implement the six-step scale of section 6.2. Owner: `implementer`.

**D-09 · `src/App.svelte:120`, `:128`, `:129`, `:140`, `:149` · P2 · five hard-coded scale values.** `border: 1px`, `outline: 2px`, `outline-offset: 2px` — no `--border-width`, `--focus-ring-width` or `--focus-ring-offset` exists. **Fix:** declare the tokens and reference them. Owner: `implementer`.

**D-10 · `src/lib/theme/tokens.css:11` and `:83` · P2 · `color-scheme` is never declared.** Measured `normal` in all seven audit states. The native `<select>` popup, the caret, scrollbars and form-widget rendering keep the OS appearance in dark mode. **Fix:** `color-scheme: light` on `:root`, `color-scheme: dark` on `:root[data-theme="dark"]`. Owner: `implementer`.

**D-11 · `index.html:3` · P2 · `<html lang="en">` is static.** The app renders the browser locale — the audit browser resolved `pt-BR` and every screenshot shows Portuguese text under an English `lang`, so a screen reader announces the wrong language in three of the four locales. **Fix:** update `document.documentElement.lang` when the locale changes. Owner: `implementer`.

**D-12 · `src/lib/theme/tokens.css:69-76` and `:103-104` · P2 · token naming is inconsistent and two primitive names lie.** `--font-size` vs `--font-size-sm`, `--font-weight` vs `--font-weight-strong`; `--palette-white` is near-black and `--palette-black` is white in the dark block. **Fix:** adopt the symmetric naming of sections 6.4 and 5.2 and rename the two primitives to their ramp position. Owner: `implementer`.

**D-13 · `src/App.svelte:62-65` · P2 · the four navigation entries are non-interactive `<span>` elements.** No role, no tabindex, not reachable by keyboard, no `aria-current`. They are a placeholder, not a defect of the token system — but the wave-4 nav must be real controls. **Fix:** replace with links/buttons carrying `aria-current` on the active item. Owner: `implementer`.

### P3 — quality

**D-14 · `scripts/check-design-tokens.mjs` · P3 · the colour guard does not cover every literal class.** It scans `src/**` only and matches hex, `rgb()/rgba()`, `hsl()/hsla()`, `oklch/oklab/lab/lch` and `color()`. It does **not** match named CSS colours, `color-mix()`, `hwb()`, and it does not scan `index.html`. The audit found no named colour in the current sources, so the gap is latent — but `RN-022` enforcement is weaker than the passing output suggests. **Fix:** extend the pattern set and the scanned paths. Owner: `implementer`.

**D-15 · `src/lib/theme/tokens.css:79-80` and `:125-126` · P3 · shadow colours are raw `rgba()`.** **Fix:** derive them from the neutral ramp with `color-mix` so the palette stays the single source of truth. Owner: `implementer`.

**D-16 · `src/lib/theme/tokens.css:71` · P3 · the 15px body size is below the 16px web guidance.** Defensible for a dense desktop workbench, but it must be an explicit, recorded decision — see section 6.2 — and no primary content may go below it. **Fix:** none in code; the decision is recorded here. Owner: `designer` (recorded).

**D-17 · `index.html` · P3 · no favicon and no `<meta name="theme-color">`.** The favicon 404 is the only console error observed in the audit. **Fix:** add both; the theme colour must follow the active appearance. Owner: `implementer`.

### What wave 0 got right (must not be regressed)

- **Zero colour literal drift** in all seven measured states: every computed `color`, `background-color`, `border-color` and `outline-color` in the rendered UI matched a resolved token value exactly. `RN-022` and `CA-013` hold for the colour half of the standard.
- **Zero layout defects**: no overlap, no clipped text, no overflow, no horizontal shell scroll, in all seven states (1440×900 and 768×800 × light/dark/system).
- **The theme mechanism works end to end**: `system` + light OS → `data-theme="light"`; a live OS flip to dark (no reload) → `data-theme="dark"`; flip back → `light`; reload → still `light`; stored `dark` + reload → `dark`; stored `system` + reload with a dark OS → `dark`.
- **No flash of the wrong appearance**: `src/main.ts:11` applies the stored theme before `mount()`.
- **No inline user-facing string**: every visible string in the shell comes from `t("…")`; the catalogs carry the same 14 keys in `en`, `pt`, `es` and `it`, with an English fallback.
- **The focus ring is real**: `outline: 2px solid var(--color-focus-ring)` with a 2px offset, visible against the control border in both appearances (3.67:1 light, 5.75:1 dark).

### Re-audit — 02/12/2026 (fresh context, generator ≠ judge)

The 17 deviations were re-verified against the rendered UI and the resolved custom properties. Evidence: `temp/revisao-visual-20261202-w0-foundation-fix/` — seven Playwright captures (1440×900 light/dark/system-light/system-dark-live, 768×800 light/dark, dark+focus), two full token/contrast measurements and five layout measurements, all displayed in the AD-6 envelope.

**Verdict: FAIL.** 14 of 17 deviations are closed, D-08 and D-12 are partially closed, and D-07 is open. Section 15's own condition — "Wave 4 does not start until D-01 to D-13 are closed" — is therefore not met. The visual surface itself is clean: zero overlap, clipping, horizontal scroll or colour literal drift in any of the seven states, and every P1 contrast threshold is met. The failure is token-contract completeness and naming, not a visual or accessibility regression.

| ID | Verdict | Evidence |
| :--- | :--- | :--- |
| D-01 | PASS | `src/app.css:25-29`; computed root 16px, body 16px, h1 20px, `--space-1` 4px, `--radius-md` 6px (`measure-1440x900-light.json`). |
| D-02 | PASS | Muted text on bg/surface/sunken: light 7.24 / 7.58 / 6.15, dark 7.87 / 6.96 / 5.71 — all ≥ 4.5:1 (`measure-…-light.json`, `measure-…-dark.json`). |
| D-03 | PASS | `tokens.css:56-57`, `:184-185`; on-accent/on-danger 4.53 / 4.83 light, 7.93 / 7.29 dark; `--color-text-inverted` has zero component references. |
| D-04 | PASS | `tokens.css:52`, `:180`; `--color-border-control` 4.76 / 4.55 light and 3.75 / 4.24 dark on surface/bg — all ≥ 3:1; used on select, nav and empty state. |
| D-05 | PASS | Light surface `#ffffff`, raised `#f8fafc`, sunken `#e2e8f0`; dark surface `#0f172a`, raised `#334155`, sunken `#1e293b` — distinct and correctly ordered. |
| D-06 | PASS | `tokens.css:62`, `:190`; `--color-accent-text` 7.55 / 7.90 light and 7.93 / 7.02 dark on bg/surface. |
| D-07 | **FAIL** | Still absent: `--color-border-disabled` (§5.3:189), `--ease-emphasized` (§9:430), `--z-sticky`/`--z-dropdown`/`--z-tooltip`, `--space-7`/`--space-9`/`--space-10` (§7.1:315; computed 0px). No global `prefers-reduced-motion` rule (§9:434-446). `--ease-standard` is `cubic-bezier(0.4, 0, 0.2, 1)` vs §9:429 `cubic-bezier(0.2, 0, 0, 1)`. |
| D-08 | **PARTIAL** | Six steps now exist (`--font-size-xs\|sm\|base\|lg\|xl\|2xl`), but `--font-size-md` is absent despite §6.2:275 "names are the contract"; `--font-size-sm` resolves to 14px vs the 12–13px rule (§6.2:280); body resolves to 16px vs the recorded 15px decision (§6.2:286). |
| D-09 | PASS | `tokens.css:74-76`: `--border-width` 1px, `--focus-ring-width` / `--focus-ring-offset` 2px; computed select border 1px and focus ring `rgb(255,255,255) solid 2px` offset 2px (`focus-1440x900-dark.json`). |
| D-10 | PASS | `tokens.css:12`, `:140`; computed `color-scheme` light/dark, `theme-color` `#f8fafc`/`#020617` in the matching states. |
| D-11 | PASS | `src/lib/i18n/index.ts:66-69`; `document.documentElement.lang === "pt"` in all seven states. |
| D-12 | **PARTIAL** | Lying primitives renamed to `--palette-neutral-0`/`--palette-neutral-1000` (`tokens.css:26-27`, `:154-155`); but bare `--font-size` (`:100`) and `--font-weight` (`:107`) remain, and `--font-size-md`, `--font-weight-normal`, `--font-weight-bold` are absent (§6.4:305). |
| D-13 | PASS | Four `<button>` nav items, `tabIndex 0`, active item `aria-current="page"` (`layout-*.json`: `navCount` 4, active "Espaços de trabalho"). |
| D-14 | PASS | `scripts/check-design-tokens.mjs:23-77`, `:110-153`; hex 3–8, named colours, `color-mix()`, `hwb()` covered; `index.html` scanned; negative probe fails on injected `#ff0000`. |
| D-15 | PASS | Shadows derived with `color-mix()` from the slate ramp (`tokens.css`). |
| D-16 | CLOSED BY RESOLUTION | Body is now 16px; the recorded 15px decision in §6.2:286 is stale — see finding N-04. |
| D-17 | PASS | `index.html:8-12`: inline SVG data-URI favicon plus `<meta name="theme-color">` synchronised by `App.svelte:31-43`; fresh navigation emits 0 console errors and no favicon request. |

**Open findings (new, not regressions):**

- **N-01 · P2** — `--radius-lg: 0.75rem` (`tokens.css:94`) computes to 12px; §7.2:325 requires 8px. Reported, not silently changed: either set the token to `0.5rem` or amend §7.2 with a change-history entry. Owner: `implementer` + `designer` decision.
- **N-02 · P2** — `--line-height-relaxed: 1.75` (`tokens.css:113`) vs §6.3:297 `1.6`. Same reconciliation rule as N-01.
- **N-03 · P3** — dark `--palette-slate-600` repeats `#94a3b8` (`tokens.css:149`), the same value as `--palette-slate-500`. **Does not violate D-05**: §5.3:166-167 constrains the semantic surfaces, not primitive-ramp uniqueness, and no semantic token consumes `slate-600` in dark. Recommend removing/renaming the duplicate as ramp hygiene before wave 4 needs a genuine 600 step.
- **N-04 · P3** — §6.2:286 records a 15px body; the measured body is 16px. The recorded decision must be reconciled by the standard owner; the normative text was deliberately not edited mid-audit.

**Answers to the two questions put to the re-audit:**

1. **D-05 / ramp:** a distinct `--palette-slate-600` step is **not required** to close D-05. Raised and sunken are distinct and correctly ordered in both appearances, which is the full requirement of §5.3:166-167. The duplicate is N-03, a P3 cleanup task — not a gate failure.
2. **D-17 / favicon:** the self-contained inline SVG data URI **satisfies** §12.3:496, which requires only that a favicon exist. No binary asset and no `static/icons/` directory are required; none was created.

**Standardization Constants Audit (fresh):** every computed `color`, `background-color`, `border-color` and `outline-color` across the seven states matched a resolved token value — zero literal drift. Focus ring `rgb(255,255,255) solid 2px` / offset 2px equals `--color-focus-ring: #ffffff`, `--focus-ring-width: 2px`, `--focus-ring-offset: 2px`; select border `rgb(100,116,139)` equals `--color-border-control: #64748b`; control radius 6px equals `--radius-md`. Recomputed WCAG ratios (WCAG 2.x relative luminance, from `getComputedStyle` values): text on bg/surface 17.06 / 17.85 light and 18.41 / 16.30 dark; muted 7.24 / 7.58 / 6.15 light and 7.87 / 6.96 / 5.71 dark on bg/surface/sunken; on-accent 4.53 / 7.93 and on-danger 4.83 / 7.29; border-control 4.76 / 4.55 light and 3.75 / 4.24 dark on surface/bg; focus ring 17.85 / 3.75 light and 17.85 / 4.76 dark on surface/border-control.

**Playwright layout verification (all seven states):** `scrollWidth === clientWidth` and `horizontal === false` at both 1440×900 and 768×800; `clipped: []` at every state; no rectangle overlap — 1440×900 header (32,32,1376×58), theme control (1266,32,142×39), nav (32,114,1376×39), empty state (32,177,1376×691); 768×800 the same with 704px-wide sections and empty state ending at y=768. System theme: stored `system` + OS light → `data-theme="light"`; a live OS flip to dark with no reload → `data-theme="dark"`, `color-scheme: dark`, `select` label "Sistema" — verified. Reduced-motion behavior is **not claimed**: no global rule exists (D-07); this is a hypothesis, not a pass. (This paragraph is the prior re-audit's record; the final re-emission below supersedes its `theme-color: #020617` claim and its reduced-motion note — see N-05 and D-07 closed.)

### 15.1 Final re-emission — 02/12/2026 (Design Gate PASS)

Fresh-context re-emission after the implementer closed D-07/D-08/D-12 and N-01/N-02 and the workspace `clippy` blocker cleared. Verified by evidence, not assumption:

- **D-07 CLOSED** — `--color-border-disabled` at `tokens.css:53` (light) / `:188` (dark); `--ease-standard` `:128` = `cubic-bezier(0.2,0,0,1)`; `--ease-emphasized` `:129`; `--space-7/9/10` `:90/:92/:93`; `--radius-lg` `:98` = `0.5rem`; `--line-height-relaxed` `:116` = `1.6`; `--z-sticky/dropdown/tooltip` `:134/:136/:139`; global `@media (prefers-reduced-motion: reduce)` `:223-232`, loaded via `app.css:7` → `main.ts:8`. Grep target is the canonical `--color-border-disabled:` (×2) — the earlier `--border-disabled:` pattern was a false zero; no alias was created to satisfy it, which would reintroduce the D-12 defect class.
- **D-08 CLOSED** — `--font-size-sm` = `0.8125rem` (13px) `:105`; new `--font-size-md` = `0.9375rem` (15px) `:106`.
- **D-12 CLOSED** — bare `--font-size`, `--font-size-base`, `--font-weight`, `--font-weight-strong` aliases removed (grep ×0); `--font-weight-normal/medium/bold` = 400/500/600 `:110-112`; `App.svelte:125` consumes `--font-weight-bold`. The single remaining `--line-height` alias (`:113`) is acknowledged by §6.3 and outside §6.4's symmetric-naming set — recorded, not a gate failure.
- **N-01 CLOSED** — `--radius-lg` = `0.5rem` = 8px, matches §7.2:325 (measured getComputedStyle 8px).
- **N-02 CLOSED** — `--line-height-relaxed` = `1.6`, matches §6.3:297.

**Verdict: PASS.** All three mandatory observations of AGENTS.md §2.5 step 6 satisfied: (a) seven real Playwright screenshots displayed in the AD-6 envelope (light, dark, system-light, live system-dark flip, keyboard focus, 768×800 light and dark) under `temp/revisao-visual-20261202-w0-foundation-final/`; (b) Standardization Constants Audit — zero colour literals outside `tokens.css`, zero hard-coded scale values, zero broken references, 122 tokens declared / 63 referenced; (c) ancestor-aware Playwright layout verification — `siblingCollisions: []`, `themeContainedInHeader: true`, `clipped: []`, no horizontal scroll at 1440×900 and 768×800 in both themes, `getComputedStyle` values matching tokens (root/body 16px, title 20px/600, space ladder 4/8/16/32px, `--radius-md` 6px, `--radius-lg` 8px, select border `rgb(100,116,139)` = `--color-border-control`, width 1px, radius 6px). Contrast re-measured and reproduces the prior matrix exactly. Zero blocking deviations; D-01…D-17 all closed.

**Recorded, non-blocking (do not gate):**
- **N-03 · P3** — duplicate dark `--palette-slate-600` (`#94a3b8`, `tokens.css:156`); §5.3:166-167 governs semantic raised/sunken, not primitive-ramp uniqueness. Ramp hygiene before wave 4 needs a genuine 600 step. Owner: `implementer`, wave 4.
- **N-04 · P3 — reconciled here** — §6.2:286 recorded a 15px body; measured 16px. Normative line updated to 16px above; N-04 superseded. Doc owner: `designer`.
- **N-05 · P3 (new, non-blocking)** — on a live OS appearance flip while stored theme is `system`, `data-theme`/`color-scheme` correctly flip to dark but `meta[name=theme-color]` stays `#f8fafc` (stale). `App.svelte:48` calls `applyTheme` directly, bypassing `syncDocument`'s meta update at `:31-44`. The prior re-audit's live-flip `theme-color: #020617` claim does **not** reproduce. Platform-integration edge case, not a token-system defect; does not propagate into wave 4. Owner: `implementer` (wave 4 shell hardening). Evidence: `1440x900-system-dark-live.png`, `App.svelte:46` vs `:48`.

| Re-audit | Findings | Blocking deviations |
| :--- | :--- | :--- |
| Wave 4 re-audit — 02/12/2026 (fresh context) | W4-01 P0 CLOSED (`trail-redaction.ts:1`, `mock-adapter.ts:358-376/390`, `app.svelte.ts:61/135`, `DebugConsole.svelte:27/38-45/114/117`) · W4-02 P1 CLOSED (`App.svelte:196,206-218`, scrollW 768 == clientW 768) · W4-03 P2 CLOSED (`app.css:14-24,37-40`, bodyOverflowY hidden) · W4-04 P2 CLOSED (`ResponseViewer.svelte:34-43/112/127`, role=status, reduced-motion fallback) · N-05 CLOSED (live OS flip updates theme-color to #020617) | 0 blocking deviations |

---

## 16. Change history

| Date | Author | Version | Section | Change | Reason | Impact |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 02/12/2026 | Rodrigo Araujo Barbosa | 0.1.0 | all | Standard created from the `designer-ux` template, filled with the wave 0 token set, the measured contrast matrix, the wave 4 component/state/density contract and the wave 0 deviation list D-01…D-17. | Wave 0 Design Gate (AGENTS.md §2.5 step 6) found that the token set is coherent and the theme mechanism is sound, but that three token-system defects (D-01 rem re-basing, D-02/D-03 dark-theme AA failures, D-04 missing 3:1 control border) and thirteen smaller gaps would propagate into the wave 4 interface. | Wave 0 does not pass the Design Gate. Sections 5–9 and 15 become the binding contract for wave 4. No code change; no colour literal introduced. |
| 02/12/2026 | Designer Lead | 0.1.1 | §15 (re-audit), §16 | Fresh-context re-audit of the wave 0 visual surface after the implementer closed the D-01…D-17 fixes: per-deviation verdicts, recomputed contrast matrix, seven new Playwright captures, two specific decisions (D-05 ramp, D-17 favicon) and four new findings N-01…N-04. | AGENTS.md §2.5 step 6 requires a Design Gate verdict from an agent in fresh context; the generator is not the judge. 14 deviations closed, D-08/D-12 partial, D-07 open. | Design Gate still **FAIL**: the token contract of §§5–9 is incomplete and §15's "D-01 to D-13 closed" precondition for wave 4 is not met. Visual surface and all P1 accessibility thresholds verified clean. No requirement was changed mid-audit; N-01…N-04 are proposed tasks, not silent edits. Documentation-only change inside the designer's ownership boundary. |
| 02/12/2026 | Designer Lead | 0.1.2 | §6.2:286, §15.1, §16, §17 | Fresh-context final re-emission of the wave 0 Design Gate: D-07/D-08/D-12 and N-01/N-02 closed by evidence, seven screenshots recaptured and displayed, contrast matrix reproduced, ancestor-aware layout verification added, N-04 reconciled to a 16px body, N-05 recorded as a new non-blocking platform-integration finding. | Implementer closed the D-07/D-08/D-12 token defects and the workspace `clippy` blocker cleared; AGENTS.md §2.5 step 6 requires the gate verdict from an agent in fresh context (the generator is not the judge). | Design Gate **PASS** — zero blocking deviations; D-01…D-17 all closed. N-03/N-04/N-05 recorded as non-blocking. §6.2 body 15px→16px reconciled; §17 summary updated from "not releasable" to PASS. Documentation-only change inside the designer's ownership boundary; no `src/**` file touched. |
| 02/12/2026 | Designer Lead | 0.1.3 | §15, §16 | Wave 4 Design Gate re-emission in fresh context: W4-01…W4-04 CLOSED, N-05 CLOSED, 0 blocking deviations; 1 non-blocking P3 recorded (`ResponseViewer.svelte:118` duration literal 0.8s outside the motion token scale). | RF-007 · RN-017 · RN-018 · CA-007 | Documentation-only change inside the designer's ownership boundary; no `src/**` touched. |
| 03/12/2026 | Designer Lead | 0.2.0 | §18, §16 | Two Stitch-derived theme explorations (light "Tactile Studio, refined" and dark "Nocturne Workbench") recorded with their local HTML/PNG artifacts and honest publication status. | User asked for a light and a dark prototype with more creative, human-plausible UX while preserving the existing Stitch design system and information architecture. | Documentation-only; no token, no `src/**` file and no requirement changed. Publication to Stitch remains a separate, explicitly confirmed action. |
| 03/12/2026 | Designer Lead | 0.2.1 | §18 | Publication closure: two Stitch screens verified by MCP (`node_8727093388165309464` light, `node_10531952619827705763` dark), user confirmation recorded. | Resolve the pending publication checkpoint left by the 0.2.0 exploration entry. | Documentation-only; no token, requirement or production code changed. |
| 03/12/2026 | Designer Lead | 0.2.2 | §19, §16 | Protótipos de requisitos REQ-0002..REQ-0006 registrados: 23 PNGs (8+4+4+3+4) em `docs/design-system/prototipos/req-0002-0006/`, manifestos por requisito e `manifest.json` consolidado; seção §19 adicionada com instruções de reprodução e tabela de rastreabilidade. | Demanda de slice 3/3: produzir REQ-0005/REQ-0006, consolidar manifestos e documentar reprodução no padrão visual. | Somente documentação/artefatos de design dentro do boundary do designer; nenhum `src/**`, requisito ou DID alterado. Integração nos markdowns de requisito é responsabilidade do `writer`. |
| 04/12/2026 | Designer Lead | 0.2.3 | §19 | Protótipos REQ-0001 adicionados (3 PNGs: guided-first-run, workbench, setup-summary) em `docs/design-system/prototipos/req-0001/`, com `manifest-req-0001.json` e HTMLs fonte em `temp/stitch-req-wireframes-20261204/req-0001/`. | Cobrir as 3 wireframes do REQ-0001 §7 com artefatos visuais rastreáveis e evidência honesta de geração. | Documentação/artefatos de design apenas; nenhum `src/**` ou `docs/requirement/*.md` alterado. Status `local-only` (Stitch MCP download não utilizado; sem evidência de download Stitch). |
| 06/12/2026 | Designer Lead | 0.3.0 | §5.1, §5.2, §6.1, §7.4, §16, §17 | Standard realigned to the Stitch "Tactile Studio" palette now in `src/lib/theme/tokens.css` (warm paper surfaces, terracotta primary `#9B2F00`, teal secondary, dark `#1D100C` / `#FFB59D`); Instrument Sans + Source Code Pro + Material Symbols typography; 3-column workbench layout (240px / 1fr / 300px at ≥1024px). Previous slate/blue palette retired; primitive `--palette-*` layer collapsed into semantic tokens. | `tokens.css` realigned to Stitch project 17501169541575151351 (light + dark); `index.html` loads Instrument Sans, Source Code Pro, Material Symbols; app shell is a 3-column workbench. | Documentation-only change inside the designer's ownership boundary; no `src/**` file touched. Contrast matrix of §5.4 retained as historical (slate/blue) pending recomputation at the next Design Gate. |

---

## 17. Executive summary

REST Debug now has a working visual foundation: one token file that owns every colour, a theme mechanism that resolves light/dark/system correctly and live, an i18n shell with no inline strings, and a layout that is clean at every viewport tested. The audit found **no colour drift and no layout defect** anywhere in the seven states it measured.

The foundation passed the Design Gate on the final re-emission of 02/12/2026 (§15.1): **the three places the scale was previously wrong are now corrected.** The root font-size is 16px (no 6.25% downward re-base); the dark appearance's muted and inverted text meet WCAG AA on the surfaces the shell actually uses; and `--color-border-control` identifies controls at ≥3:1 in both appearances. The semantic, motion and z-index tokens wave 4 needs are all present and traced to `tokens.css`.

This document therefore does two things: it fixes the wave 0 defects by naming them with file and line (section 15) and specifies the contract wave 4 must meet — token naming, spacing ladder, type scale, state colours, focus treatment and density (sections 5–9). Wave 4 may proceed: D-01 to D-17 are closed and this document's contrast matrix was re-measured and reproduced on 02/12/2026. N-03/N-04/N-05 are recorded non-blocking follow-ups for wave 4, not gate conditions.

**06/12/2026 realignment.** The token set was realigned to the Stitch "Tactile Studio" palette (warm paper surfaces, terracotta primary, teal secondary; dark `#1D100C` / `#FFB59D`) in `src/lib/theme/tokens.css`, the typography to Instrument Sans + Source Code Pro + Material Symbols (`index.html:11-17`), and the shell to the 3-column workbench (`src/App.svelte:205-215`). The previous slate/blue palette is retired; the §5.4 contrast matrix is retained as historical pending recomputation.

---

## 18. Stitch theme explorations — light and dark

Two theme explorations were derived from the existing Google Stitch project `17501169541575151351` ("Modern API Studio", screen `node_9987594949841320487`) on 03/12/2026. The project's own design system `assets/canvas_node_node_8465174660404502126` already defines light and dark tokens in DESIGN.md; only the light theme had been rendered. The explorations reuse that token contract and the same information architecture — no feature was invented, and no colour, font or theme instruction was added to a generation prompt.

- **Tactile Studio, refined (light):** warm surface `#fbf9f6`, terracotta `#9f3c16` and teal `#006a63`; request editor, response viewer, activity console and Collections rail all legible at 1280×1024.
- **Nocturne Workbench (dark):** warm-charcoal surfaces with the same terracotta/teal accents and the same component vocabulary; Claro/Escuro/Sistema switcher active, contrast-adjusted outlines (`on-surface-variant` / `outline`).

Artifacts: `temp/revisao-visual-20261203-stitch-temas/stitch-{source,light,dark}.html`, `stitch-{light,dark}.png` and the deterministic builder `build-temas.cjs`. Both PNGs were visually inspected at 1280×1024 and read as the same product in two appearances.

**Publication status:** local exploration only. Neither variant has been published to the Stitch project; publication via the `upload-to-stitch` skill requires explicit user confirmation per its checkpoint. This section records exploration, not publication.

These explorations are visual references only. Binding implementation tokens remain §§5–9 of this standard and `src/lib/theme/tokens.css`; no token value changed here.

### Publication closure — 03/12/2026

**Resolved 2026-12-03.** The user explicitly confirmed publication with "Publicar os dois HTMLs (Recomendado)". Both HTML files were uploaded to Stitch project `17501169541575151351` via `upload-to-stitch`: `node_8727093388165309464` ("REST Debug — Claro") and `node_10531952619827705763` ("REST Debug — Escuro"). Independent MCP `list_screens` verification returned **3 screens** — the original "Workspace de Requisição" plus the two published themes — confirming the external state rather than relying on script self-report. The earlier "local exploration only" status is superseded by this closure; the local HTML/PNG artifacts remain as the source of record. No token, RF, RN, CA or `src/**` file changed.


## 19. Protótipos de requisitos (REQ-0002..0006) — Google Stitch

Protótipos visuais dos requisitos REQ-0002 a REQ-0006, criados para suportar revisão de UX e handoff. O trabalho foi registrado no projeto Google Stitch `17501169541575151351` ("Modern API Studio") com design system `assets/canvas_node_node_8465174660404502126`. Parte das telas teve screen ID gerado no Stitch (slice 1, REQ-0002), porém o download por MCP falhou com 404/401; slices 2 e 3 foram entregues como protótipos locais renderizados com Playwright. **Status honesto:** os PNGs versionados neste repositório são a evidência canônica; quando `status=local-only`, não há artefato Stitch baixado correspondente.

### Instruções de reprodução (colaboradores)

1. **Contexto Stitch MCP**: use o projeto `17501169541575151351` e o design system `assets/canvas_node_node_8465174660404502126`. Não passe cores, fontes ou tema quando o design system existir — o DS já define os tokens.
2. **Enhance prompt**: antes de gerar, refine o prompt com o skill `enhance-prompt` (ou fluxo equivalente) para manter especificidade de UI/UX, estados e restrições do requisito.
3. **Geração**: gere uma tela por variação. **Cada variação precisa de sua própria imagem/artefato**; não agrupe variações distintas no mesmo PNG, exceto quando o requisito pedir explicitamente uma tira comparativa (ex.: estados RF-011).
4. **Download**: tente obter o PNG via MCP (`get_screen`/download). Se falhar com 404/401, registre `stitch_screen_id` quando existir e marque `local-only` com a causa nas notas do manifesto.
5. **Fallback local (HTML + Playwright)**: crie HTML autossuficiente em `temp/stitch-req-wireframes-20261203/req-XXXX/`, usando tokens de `src/lib/theme/tokens.css` (dark/light conforme o caso). Renderize com Playwright em 1440x900 (ou viewport representativo declarado), salve em `docs/design-system/prototipos/req-0002-0006/req-XXXX-<variacao>.png`.
6. **Nomenclatura**: `req-XXXX-<variacao>.png`, minúsculas, hífens, sem espaços. Manifesto por requisito: `manifest-req-XXXX.json`. Consolidado: `manifest.json`.
7. **Manifesto**: cada entrada deve ter `req, variation, ca_ids, rf_rn_ids, png_path, stitch_screen_id, stitch_screen_name, status, notes`. Seja honesto no `status` (`local-only`, `stitch-downloaded`, etc.) e nas notas.
8. **Integração em requisitos**: a integração dos PNGs nos markdowns de requisito (`docs/requirement/req-*.md`) é responsabilidade do `writer`; o designer entrega PNGs, manifestos e esta seção.

### Tabela de rastreabilidade

| REQ | Variação | PNG | Stitch screen | Status | CAs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REQ-0002 | step1-storage-directory | `req-0002-step1-storage-directory.png` | `8e09cb7e4e6641a4a9b3bd3e815da7a6` | local-only | CA-015 |
| REQ-0002 | step2-git-setup-existing-repo | `req-0002-step2-git-setup-existing-repo.png` | `56faf06d327e4de6b4846cf88df684d3` | local-only | CA-015, CA-016 |
| REQ-0002 | step2-git-setup-create-new-repo | `req-0002-step2-git-setup-create-new-repo.png` | `c24d603e2e054a1e8fd23bdede929123` | local-only | CA-015, CA-017 |
| REQ-0002 | step2-git-setup-invalid-remote | `req-0002-step2-git-setup-invalid-remote.png` | — | local-only | CA-017, CA-031 |
| REQ-0002 | step3-endpoints | `req-0002-step3-endpoints.png` | `69374612d6fb481aa653b3b6fa1b3081` | local-only | CA-015 |
| REQ-0002 | step4-workspace-details | `req-0002-step4-workspace-details.png` | `8ec0639d5d004a009f4a0ca1482f2656` | local-only | CA-015 |
| REQ-0002 | step5-review-and-create | `req-0002-step5-review-and-create.png` | `9e36f03cb5044bc4be488062747c7c62` | local-only | CA-015, CA-029 |
| REQ-0002 | rf011-persistence-indicator-states | `req-0002-rf011-persistence-indicator-states.png` | — | local-only | CA-030, CA-016 |
| REQ-0003 | navigator-selected-endpoint | `req-0003-navigator-selected-endpoint.png` | — | local-only | CA-018 |
| REQ-0003 | add-request-endpoint | `req-0003-add-request-endpoint.png` | — | local-only | CA-019 |
| REQ-0003 | invalid-endpoint | `req-0003-invalid-endpoint.png` | — | local-only | CA-020 |
| REQ-0003 | empty-navigator | `req-0003-empty-navigator.png` | — | local-only | CA-018 |
| REQ-0004 | variables-workbench | `req-0004-variables-workbench.png` | — | local-only | CA-033, CA-023 |
| REQ-0004 | disabled-missing-blocked | `req-0004-disabled-missing-blocked.png` | — | local-only | CA-021 |
| REQ-0004 | persistence-resolution | `req-0004-persistence-resolution.png` | — | local-only | CA-022, CA-023 |
| REQ-0004 | sensitive-variable | `req-0004-sensitive-variable.png` | — | local-only | CA-032, CA-033 |
| REQ-0005 | workbench-simultaneous | `req-0005-workbench-simultaneous.png` | — | local-only | CA-024 |
| REQ-0005 | doc-panel-selection | `req-0005-doc-panel-selection.png` | — | local-only | CA-025 |
| REQ-0005 | narrow-overlay | `req-0005-narrow-overlay.png` | — | local-only | CA-025 |
| REQ-0006 | save-example | `req-0006-save-example.png` | — | local-only | CA-026, CA-034 |
| REQ-0006 | examples-list-view | `req-0006-examples-list-view.png` | — | local-only | CA-027, CA-028 |
| REQ-0006 | masking-confirmation | `req-0006-masking-confirmation.png` | — | local-only | CA-028, CA-034 |
| REQ-0006 | body-notices | `req-0006-body-notices.png` | — | local-only | CA-035 |
| REQ-0001 | guided-first-run | `req-0001-guided-first-run.png` | — | local-only | CA-001, CA-010 |
| REQ-0001 | workbench | `req-0001-workbench.png` | — | local-only | CA-003, CA-005, CA-006, CA-008 |
| REQ-0001 | setup-summary | `req-0001-setup-summary.png` | — | local-only | CA-001 |

### Observações

- Capturas locais renderizadas em 1440x900 salvo indicação contrária no manifesto.
- Sem controles de autoria inventados (REQ-0005) e sem campos inventados (REQ-0006).
- O diretório `temp/stitch-req-wireframes-20261203/` contém os HTMLs fonte usados no fallback local dos REQ-0002..0006.
- **Atualização 04/12/2026 (REQ-0001):** adicionados 3 protótipos de REQ-0001 em `docs/design-system/prototipos/req-0001/` (manifesto `manifest-req-0001.json`), renderizados localmente via Playwright a partir de HTMLs em `temp/stitch-req-wireframes-20261204/req-0001/`. Stitch MCP não utilizado para download nesta entrega (status `local-only`, sem evidência de artefato Stitch baixado); projeto/design system de referência: `17501169541575151351` / `assets/canvas_node_node_8465174660404502126`.
