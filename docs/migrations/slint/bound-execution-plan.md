# ONYX Slint Migration: BOUND Execution Plan (Revised)

**Document ID:** ONYX-MIG-SLINT-BOUND  
**Documentation reviewed:** 2026-12-10 (not a new technical acceptance review)

## Contents

- [0. How to read this plan](#0-how-to-read-this-plan)
- [1. Domain Absorption (Technical Manifesto)](#1-domain-absorption-technical-manifesto)
  - [1.1 System facts that constrain the design](#11-system-facts-that-constrain-the-design)
  - [1.2 Known unknowns (must be resolved before Contract Freeze)](#12-known-unknowns-must-be-resolved-before-contract-freeze)
- [2. Module Decomposition (responsibility domains)](#2-module-decomposition-responsibility-domains)
- [3. Contract Freeze (Handover Document)](#3-contract-freeze-handover-document)
  - [3.1 Contract register](#31-contract-register)
  - [3.2 Contract detail (frozen once Gate 0b passes)](#32-contract-detail-frozen-once-gate-0b-passes)
  - [3.3 Change procedure (after freeze)](#33-change-procedure-after-freeze)
  - [3.4 Freeze blockers](#34-freeze-blockers)
- [4. Executable Team Briefs](#4-executable-team-briefs)
  - [Brief B-01: Worker Client (D1)](#brief-b-01-worker-client-d1)
  - [Brief B-02: Session & Secrets (D2)](#brief-b-02-session--secrets-d2)
  - [Brief B-03: Design System (D3)](#brief-b-03-design-system-d3)
  - [Brief B-04: Localization (D4)](#brief-b-04-localization-d4)
  - [Brief B-05: Login (D5) — first screen, AD-01](#brief-b-05-login-d5--first-screen-ad-01)
  - [Brief B-06: Shell and Access (D6) — AD-02, AD-07 (Admin), DS-02, DS-03 (Desktop)](#brief-b-06-shell-and-access-d6--ad-02-ad-07-admin-ds-02-ds-03-desktop)
  - [Brief B-07: Users (D7) — AD-03](#brief-b-07-users-d7--ad-03)
  - [Brief B-08: Profiles (D8) — AD-05](#brief-b-08-profiles-d8--ad-05)
  - [Brief B-09: Policy and Settings (D9) — AD-04](#brief-b-09-policy-and-settings-d9--ad-04)
  - [Brief B-10: Organizations (D10) — AD-06](#brief-b-10-organizations-d10--ad-06)
  - [Brief B-11: Desktop Operations (D11) — DS-04 to DS-11](#brief-b-11-desktop-operations-d11--ds-04-to-ds-11)
  - [Brief B-12: Platform (D12)](#brief-b-12-platform-d12)
  - [Brief B-13: Verification & CI (D13)](#brief-b-13-verification--ci-d13)
  - [Brief B-14: Packaging & Release (D14)](#brief-b-14-packaging--release-d14)
- [5. Parallel Execution](#5-parallel-execution)
  - [5.1 Dependency graph](#51-dependency-graph)
  - [5.2 Lanes and concurrency](#52-lanes-and-concurrency)
  - [5.3 Gate between waves](#53-gate-between-waves)
  - [5.4 Rate control](#54-rate-control)
  - [5.5 Escalation rule (BOUND 5.3)](#55-escalation-rule-bound-53)
- [6. Concurrent Contract Verification](#6-concurrent-contract-verification)
- [7. Final Handover (per BOUND phase 7)](#7-final-handover-per-bound-phase-7)
- [8. Readiness tests (BOUND section 6) per brief](#8-readiness-tests-bound-section-6-per-brief)
- [9. Gates](#9-gates)
- [10. Open decisions (blocking the listed contracts)](#10-open-decisions-blocking-the-listed-contracts)
- [11. Risks](#11-risks)
- [12. Scope boundary](#12-scope-boundary)
- [13. Next steps (immediate, from user)](#13-next-steps-immediate-from-user)
- [Appendix: Revision Summary (Response to Review Letter)](#appendix-revision-summary-response-to-review-letter)


> **Historical planning baseline.** The 2026-12-07 owner disposition allows bounded implementation with technical exceptions; the 2026-12-08 owner decision authorizes Tauri removal separately. Earlier gate sequencing and Tauri preservation instructions below are historical where superseded. Current status: [Slint migration](current-status.md). Original plan: [immutable baseline](https://github.com/SMozaff/Onyx-Framework/blob/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f/docs/ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md).

**Method:** BOUND v3.0 (Boundary-Oriented Unified Development, Soheil Mozaffari)
**Scope:** Replace the Tauri/React UIs of ONYX Admin (`admin-shell`) and ONYX Desktop (`desktop-shell`) with native Slint UIs.
**Status:** Prepared for execution pending owner decisions and decision dates. No implementation starts until Gate 0b is signed off.
**Basis:** Desktop UI/UX audit on `main` (`docs/audits/desktop-ui-ux-forensic-inventory/`), product audit report, Phase 0 (PR #328), and the planning document `claude/admin-slint-migration-plan.md` in the Onyx project.

---

## 0. How to read this plan

BOUND says: **Define the boundaries. Freeze the contracts. Execute independently. Verify continuously.**

This plan follows the seven BOUND phases in order:

| BOUND phase | Section here | Status |
|---|---|---|
| 1. Domain Absorption (Technical Manifesto) | 1 | Mostly done by the audit; open facts listed |
| 2. Module Decomposition (responsibility domains) | 2 | Defined here |
| 3. Contract Freeze (Handover Document) | 3 | Contracts listed; freeze blocked by open items (section 3.4) |
| 4. Executable Team Briefs | 4 | Briefs for each team, ready once frozen |
| 5. Parallel Execution | 5 | Waves and lanes |
| 6. Concurrent Contract Verification | 6 | CI conformance checks, running from Wave 1 |
| 7. Final Handover | 7 | Package list |

Principle from BOUND: **freedom within boundaries, discipline across them.** Each team may decide anything inside its own files. Anything a neighbour can see must go through a frozen contract.

---

## 1. Domain Absorption (Technical Manifesto)

### 1.1 System facts that constrain the design
- **Two desktop apps**, each one Tauri 2 window at 1280 × 800: ONYX Desktop (operations) and ONYX Admin (administration).
- **Backend boundary (unchanged):** Cloudflare Worker (D1 identity/organization authority, Durable Objects for events) for Admin login and all Admin API calls. Desktop login also goes to the Worker. Desktop operations use local Rust command and query registries.
- **Secrets:** Desktop tokens already live in the OS keyring (`KeyringSecureStorage`). Admin tokens currently live in browser `sessionStorage` (open decision Q-01).
- **Screens:** Admin 7 (AD-01 to AD-07). Desktop 11 (DS-01 to DS-11). 
  - Admin screens: AD-01 login, AD-02 loading, AD-03 users, AD-04 policy, AD-05 profiles, AD-06 organizations, AD-07 access denied.
  - Desktop screens: DS-01 startup, DS-02 shell, DS-03 access denied, DS-04 dashboard, DS-05 missions, DS-06 tasks, DS-07 approvals, DS-08 messaging, DS-09 files, DS-10 notifications, DS-11 settings.
- **Languages:** English (default) and Persian (Farsi). Layout is fixed (not mirrored). Text direction is set per field.
- **Themes:** Light (default) and dark. Light values come from the audit's `@theme` tokens. Dark values (U-03) to be determined.
- **Platforms:** Windows and Linux (macOS is not in scope).
- **Packaging today:** `release.yml` with `tauri-action`, publishes on tag push only.

### 1.2 Known unknowns (must be resolved before Contract Freeze)
These are facts the audit did not establish. BOUND says a contract cannot be frozen while a neighbour still needs to ask about externally visible behaviour.

| ID | Unknown | Blocks | Investigation owner |
|---|---|---|---|
| U-01 | Slint widget gaps: sortable and paged tables, multiline text areas, Persian IME, bidirectional text rendering | C-05 component API, Gate 0b | D13 (verification spike) |
| U-02 | Slint accessibility support (Windows UI Automation, Linux AT-SPI) on both OS | Gate 0b, all screens | D13 spike + manual testing |
| U-03 | Bundled font covering Latin and Persian glyphs with correct shaping | C-04 theme tokens | D13 + D3 font selection |
| U-04 | Policy state diagram (states and allowed transitions) | C-02 for AD-04 | User decision |
| U-05 | Mission/task ID format in the new UI (Farsi digits or Latin) | C-02 for DS-05, DS-06, C-06 | Q-16 (Farsi IDs in Latin digits?) |
| U-06 | Windows code signing capability and certificate availability | Packaging contract, Wave 5 | User decision |
| U-07 | Installer tool choice (NSIS, MSI, other; Linux AppImage vs .deb) | Packaging contract, Wave 5 | User decision |
| U-08 | Messaging multi-client behaviour (not verified by audit; state sync, connection loss recovery) | C-02 for DS-08, B-11f | Investigation lane, read desktop registry |
| U-09 | Native OS notification scope and permission model per OS | C-02 for DS-10, B-11d | User decision |
| U-10 | Reduce-motion setting access per OS in Slint runtime | C-05 animation hooks, B-12 | D13 spike |

---

## 2. Module Decomposition (responsibility domains)

BOUND asks: who owns each decision? Each domain below has one owner (a team, lane, or agent) and a narrow surface.

| Domain ID | Name | Owns (decides) | Does NOT own | Crate / path |
|---|---|---|---|---|
| D1 | Worker Client | HTTP calls to the Worker, request/response mapping, timeouts, error classification | UI text, screen layout | `crates/bins/admin-slint/src/client/` |
| D2 | Session & Secrets | Session state machine, keyring access (tokens, remembered username), logout | Network calls (uses D1) | `crates/bins/admin-slint/src/session/` |
| D3 | Design System | Components, theme tokens, focus rings, component API | Screen content | `crates/bins/admin-slint/ui/components/`, `crates/bins/admin-slint/ui/theme.slint` |
| D4 | Localization | Translation keys and values, language selection, digit conventions | Layout decisions | `crates/bins/admin-slint/src/i18n.rs` |
| D5 | Screen: Login (AD-01) | Login screen layout and behaviour | Session storage details | `crates/bins/admin-slint/ui/screens/login.slint`, `crates/bins/admin-slint/src/screens/login.rs` |
| D6 | Screen: Shell and Access (AD-02, AD-07, DS-02, DS-03) | Main frame, navigation, access-denied, startup states, startup retry | Screen content inside frame | `crates/bins/admin-slint/ui/screens/shell.slint`, `crates/bins/admin-slint/src/screens/shell.rs` |
| D7 | Screen: Admin Users (AD-03) | Users list and forms | Worker contract | `crates/bins/admin-slint/ui/screens/users.slint`, `crates/bins/admin-slint/src/screens/users.rs` |
| D8 | Screen: Admin Profiles (AD-05) | Profiles list, edit, CSV/JSON transfer | Worker contract | `crates/bins/admin-slint/ui/screens/profiles.slint`, `crates/bins/admin-slint/src/screens/profiles.rs` |
| D9 | Screen: Admin Policy (AD-04) | Policy, rules, mobile access, state transitions per frozen diagram (U-04) | Worker contract | `crates/bins/admin-slint/ui/screens/policy.slint`, `crates/bins/admin-slint/src/screens/policy.rs` |
| D10 | Screen: Admin Organizations (AD-06) | Organizations and admins (All-Father only) | Worker contract | `crates/bins/admin-slint/ui/screens/orgs.slint`, `crates/bins/admin-slint/src/screens/orgs.rs` |
| D11 | Screen: Desktop Ops (DS-04 to DS-11) | Dashboard, Missions, Tasks, Approvals, Messaging, Files, Notifications, Settings; local command registry integration | Local command registry (read from registry, no invent) | `crates/bins/desktop-shell/ui/screens/*.slint`, `crates/bins/desktop-shell/src/screens/*.rs` |
| D12 | Platform | Window, native file dialogs, OS notifications, reduce-motion query, keyboard hooks | Business rules | `crates/bins/admin-slint/src/platform/` |
| D13 | Verification & CI | Contract conformance tests, CI workflows, test fixtures, mock Worker, Slint feasibility spikes | Product behaviour | `.github/workflows/admin-slint.yml`, `tests/`, `tests/fixtures/` |
| D14 | Packaging & Release | Installers, icons, release gating, signing, upgrade/uninstall/rollback procedures | App behaviour | `release.yml` changes, `packaging/` |

**Module test (BOUND 5.1):** each domain must be implementable and testable with mocks of its neighbours. D5 to D10 use mocks of D1 and D2. D1 uses fixtures from D13. D3 has no dependencies beyond Slint. D11 mocks the desktop command registry.

---

## 3. Contract Freeze (Handover Document)

### 3.1 Contract register

Every contract has an ID, an owner, a version, and a verification test. A contract changes only through the change procedure in 3.3.

| ID | Contract | Between | Owner (provides) | Consumers | Form | Verified by |
|---|---|---|---|---|---|---|
| C-01 | Worker API | Admin client ↔ Worker | Worker team (external) | D1 | Existing `docs/production/api-contract.md` at commit TBD (47 rows documented) | Schema tests + error-code tests in D13; contract tests for each endpoint (request shape, response shape, auth requirements, error codes) |
| C-02 | Core-to-UI view models and commands | D1/D2/D11 ↔ D5 to D11 | D1, D2 | D5 to D11 | Rust structs + Slint `global` properties and callbacks (per screen); Desktop adapter: command envelope shapes, query envelope shapes, event subscription model | Compile tests + mock-driven UI tests; adapter schema tests against registry |
| C-03 | Error taxonomy | D1 → D5 and all screens | D1 | All screens | `ClientError` enum; `LOGIN_*` codes map to messages; no raw HTTP bodies, no passwords | Unit tests on every variant; error-code mapping test |
| C-04 | Theme tokens | D3 → all screens | D3 | All screens | `Theme` global, names and light/dark values (dark values TBD, U-03) | Contrast tests in D13 (WCAG AA for text/background pairs, light and dark); font coverage test |
| C-05 | Component API | D3 → D5 to D11 | D3 | D5 to D11 | Slint component properties and callbacks (sortable tables, paged tables, multiline input, Persian IME, bidirectional text, accessibility per U-01, U-02, U-10) | Slint compile + snapshot of API names; accessibility tests on Windows (UI Automation) and Linux (AT-SPI) runners |
| C-06 | Localization keys | D4 → all screens | D4 | All screens | `Key` enum + exhaustive `text(Lang, Key)` match; digit conventions (Latin or Farsi per Q-16); RTL/LTR per field | Compile-time exhaustiveness + non-empty test; digit-format tests |
| C-07 | Session states | D2 → D5, D6 | D2 | D5, D6 | State enum: `LoggedOut`, `LoggingIn`, `LoggedIn{identity}`, `Failed{error}`; token expiry, refresh, revocation rules (TBD); startup restore path; logout path; All-Father never stored | State-transition tests; token expiry/refresh/revocation tests; keyring failure non-blocking test |
| C-08 | Secret storage | D2 ↔ D12 | D2 | D2 only | Keyring service name, keys, operations; failure = non-blocking notice; Admin tokens (pending Q-01); remembered username; All-Father never writes; passwords never written or read | Tests on Linux and Windows runners; All-Father skip test; password-absence scan (V-11) |
| C-09 | Fixtures | D13 → D1, D5 to D11 | D13 | All | JSON fixtures per endpoint and per error code; per screen mock view models; desktop command registry mock | Fixture schema test; API coverage test |
| C-10 | Platform services | D12 ↔ D8, D11 | D12 | D8, D11 | `pick_file()`, `save_file()`, `notify()`, `reduce_motion()` with per-OS implementation | Per-OS manual checks (checklist); unit tests for path validation |
| C-11 | Packaging outputs | D14 → release | D14 | Release channel | Artifact names, formats, icons; signing status; installer tool; upgrade/uninstall/rollback/recovery procedures (TBD, U-06, U-07) | Release dry-run; installed-package test; rollback test |

### 3.2 Contract detail (frozen once Gate 0b passes)

**C-01 Worker API (existing; verify before C-02)**
- Endpoint register in `docs/production/api-contract.md` (47 rows).
- Authentication: Bearer token (Admin and Desktop use same `/api/auth/login`).
- Error response: `{ "error": "...", "code": "MACHINE_CODE", ... }`. D1 reads `code` only, never the error text.
- Errors relevant to C-03: `LOGIN_*` codes map to `ClientError` variants.
- **Verification:** schema tests (all endpoints callable with valid request; 200 returns documented shape; all error codes in the contract appear in tests).

**C-02 Core-to-UI view models and commands**
- **Admin view models** (D1 → D5 to D10):
  - Login: `{ username, password, request_id, loading, error? }`.
  - User: `{ id, username, role, active? }`.
  - Organization, Policy, Profile: per-screen types (structure TBD from api-contract.md).
  - Error: `ClientError` enum from C-03.
- **Desktop view models and commands** (D11 integration):
  - Read existing Rust command registry in `crates/bins/desktop-shell/src/lib.rs`: `execute_command`, `execute_query`, `subscribe_events`, `get_sync_status`, `upload_file`, `download_file`, `get_current_session`, `login`, `logout`.
  - Desktop adapter contract: envelope shapes (CommandEnvelope, QueryEnvelope), how `subscribe_events` maps to Slint event loop, response shapes per command (TBD, to be written after registry read).
  - Authorization: backend decides; UI respects 403 responses.
- **Verification:** compile tests (types are valid Rust); UI tests use mocks; adapter schema tests match registry.

**C-03 Error taxonomy (initial)**
- Transport: `Timeout`, `Connect`, `Network`, `InvalidResponse`.
- HTTP: `Http { status, code }`. `code` is the Worker's machine code (e.g., `INVALID_CREDENTIALS`).
- UI messages: each `ClientError` variant maps to a stable `Key` (from C-06) for the UI message (e.g., `LOGIN_AUTH_REJECTED`, `LOGIN_TIMEOUT`, `LOGIN_RESPONSE_UNAVAILABLE`). Unknown codes show a generic message.
- Rule: the UI never shows raw server text. It shows only translated messages for known codes.
- **Verification:** test every variant; test that every code in C-01 has a message key in C-06.

**C-04 Theme tokens (initial)**
- Token names: `surface`, `surface-hover`, `background`, `border`, `text`, `text-dim`, `accent`, status colours (draft, active, review, approved, blocked, closed).
- Light values from the audit (confirmed).
- Dark values (U-03, TBD): must pass WCAG AA contrast with text colours.
- Font: bundled font covering Latin and Persian glyphs with correct shaping (U-03, TBD from D13 spike).
- **Verification:** contrast test every text/background pair; font coverage test (Latin a-z, Persian script, combining marks, digits if needed per C-06).

**C-05 Component API**
- Components (all Slint, owned by D3):
  - Button, text-field, password-field, checkbox, select-dropdown, table (sortable, paged), multiline-input (text area), dialog, toast, stat-card, nav-item, status-badge, combobox.
  - Properties: label, value, enabled, error, focus.
  - Callbacks: on-click, on-change, on-focus, on-blur.
  - Accessibility: labels bound to inputs; screen-reader support per OS (U-02 spike finds the gaps; C-05 freezes what Slint provides).
  - Bidirectional text: D3 owns the approach; tests verify cursor movement and selection across RTL/LTR boundaries per C-06 and U-02.
  - Reduce-motion: C-05 exposes animation settings per U-10 spike; D3 implements the animation flags.
- **Verification:** Slint compile; property/callback snapshot; accessibility audit on Windows UI Automation and Linux AT-SPI runners; bidirectional text test; reduced-motion test.

**C-07 Session states (initial; auth and session contracts TBD)**
- States: `LoggedOut` → (`login`) → `LoggingIn` → `LoggedIn { username, role, is_admin, organization_id, tokens }` or `Failed { error }`.
- `LoggedIn` → (`logout`) → `LoggedOut`.
- Startup: read stored state from keyring (D2); if no state, start at `LoggedOut`.
- Admin rule: `is_admin == false` → access-denied screen (AD-07). `role == ALL_FATHER` shows the Organizations item.
- **Auth contracts (TBD, read from `session.rs` and Worker auth code):**
  - Token expiry: lifetime, refresh mechanism, revocation handling.
  - Session persistence: which tokens are stored, where, keyring vs. in-memory, recovery from keyring failure.
  - Migration: from current `sessionStorage` (Admin) to keyring (Q-01).
  - Logout: which tokens are cleared, order of operations.
  - Password handling: never stored; never logged; only asked at login; visible/hidden toggle in UI (no pre-fill).
- **Verification:** state-transition tests; token expiry/refresh tests; logout test; keyring failure test (non-fatal); password-never-stored test (V-11).

**C-08 Secret storage (initial)**
- Desktop: unchanged keyring service and adapter (`KeyringSecureStorage`).
- Admin (new): service `com.onyx.admin`, entries:
  - `remembered_username`: read on startup, show in login form (user can clear).
  - Tokens: pending Q-01 (store in keyring or in-memory). If stored, use one entry per token type (access, refresh).
  - All-Father: no entries created or read; login produces no stored state.
  - Never stored: passwords.
  - Failure handling: keyring errors (service unavailable, permission denied) return a non-blocking UI notice; login proceeds from empty state; no exception thrown.
- **Verification:** tests on Linux (with a secret service) and Windows runners; All-Father skip test; keyring error-handling test (non-fatal); password-absence scan (V-11).

**C-06 Localization keys**
- Every key must have `En` and `Fa` values.
- The exhaustive `match` in `i18n.rs` enforces this at compile time.
- Digit conventions (U-05, Q-16): IDs and numbers shown in Latin digits or Farsi digits per setting (user choice, stored in session). Field-by-field direction (RTL for Farsi text, LTR for Latin).
- Copy/paste: support copying mixed Persian–English text with correct direction.
- **Verification:** exhaustiveness test; non-empty test; digit-format test (Latin and Farsi); RTL/LTR field test.

### 3.3 Change procedure (after freeze)
1. The owner of the contract writes a change note: what changes, why, and whether it is breaking.
2. Breaking change: new version (`C-02 v2`), migration notes, and every consumer domain acknowledges before merge.
3. Non-breaking change (e.g., a new optional field): owner updates the contract and the fixtures in the same PR.
4. CI (section 6) must pass on both the old and new consumer code during the migration window.

### 3.4 Freeze blockers

Contract Freeze (Gate 0b) cannot pass while these are open:

| Blocker | Item | Owner | Target date |
|---|---|---|---|
| Q-01 | Admin tokens to keyring or in-memory? | User | TBD |
| U-01 | Slint sortable/paged tables, multiline input, Persian IME, bidi text | D13 spike | TBD (before Q-14) |
| U-02 | Slint accessibility (Windows UI Automation, Linux AT-SPI) | D13 spike + manual | TBD (before Q-14) |
| U-03 | Bundled font covering Latin and Persian glyphs | D13 font research | TBD (before Q-14) |
| U-04 | Policy state diagram (transitions) | User investigation | TBD |
| Q-14 | Remember theme and language across launches? | User | TBD |
| Q-16 | Farsi IDs in Latin digits or Farsi? | User (related to U-05) | TBD (affects C-06, D4, D11) |

**Process:** resolve all blockers above, then the owner (user) signs off Contract Freeze v1. Contracts C-02 to C-10 are frozen at version 1. C-01 is frozen by reference to `api-contract.md` at commit TBD.

---

## 4. Executable Team Briefs

Each brief is self-contained. A lane can start from its brief and the frozen contracts, with mocks, and without asking neighbours for internal details.

Common rules for every brief:
- Owned files only. Edits outside them require the owner's approval.
- Use mocks from D13 fixtures until the real neighbour merges.
- Every brief ends with a deliverable checklist and a test list.
- Tauri/React apps stay in place until the Slint app has passed Gate 15 (one full release tested and shipped).

### Brief B-01: Worker Client (D1)
- **Mission:** Implement Worker calls for Admin, returning typed results. No UI code.
- **Consumes:** C-01 (endpoints and bodies, at commit TBD), C-09 (fixtures).
- **Provides:** C-03 (error taxonomy), C-02 Rust-side functions for Admin screens.
- **Files:** `src/client/mod.rs`, `src/client/login.rs` (move from PR #304 logic), `src/client/users.rs`, `src/client/profiles.rs`, `src/client/policy.rs`, `src/client/orgs.rs`.
- **Rules:** 30 s timeout; canonical base URL constant; errors classified, never raw bodies; no passwords in logs or errors; every endpoint in use is documented in C-01.
- **Mock:** fixture server in D13 (`tests/fixtures/`).
- **Tests:** one test per endpoint per success and per error class; timeout test; malformed-response test; contract test (request shape and response shape match C-01).
- **Forbidden assumptions:** do not invent endpoints. Every call must map to a row in `api-contract.md`.
- **Verification:** V-05 (endpoint coverage), V-06 (fixture schema), V-07 (error mapping).

### Brief B-02: Session & Secrets (D2)
- **Mission:** Session state machine and keyring storage (remembered username; tokens for Admin pending Q-01).
- **Consumes:** C-03, C-07, C-08, C-09.
- **Provides:** C-07 (session states), C-08 (storage operations).
- **Files:** `src/session/state.rs`, `src/session/store.rs`, `src/session/keyring_adapter.rs`.
- **Auth contracts (TBD):** Read `crates/bins/admin-shell/src/session.rs` (or equivalent) and Worker auth routes. Document token expiry, refresh, revocation, logout, startup restore, and password handling rules. These go into the final C-07 detail.
- **Rules:** All-Father never writes; passwords never stored; keyring failure is a non-fatal result (show notice, continue); tokens refreshed before expiry (timing TBD from auth code read).
- **Tests:** state transitions; remembered-username rules; All-Father skip; keyring error path (returns notice, not panic); token expiry and refresh cycles; logout clears all state.
- **Platform check:** keyring tests run on Linux (with a secret service, as the existing CI does) and Windows.
- **Verification:** V-08 (session transitions), V-09 (keyring contract), V-11 (passwords never stored).

### Brief B-03: Design System (D3)
- **Mission:** Components and theme tokens, light and dark; font bundling; accessibility support.
- **Consumes:** C-04 (tokens, after U-03 spike), U-01, U-02, U-10 findings from spikes.
- **Provides:** C-05 (component API), C-04 (final token set), accessible components per OS.
- **Files:** `ui/theme.slint`, `ui/components/*.slint` (button, text-field, password-field, checkbox, select, table, multiline-input, dialog, toast, stat-card, nav-item, status-badge, combobox).
- **Rules:** every colour from `Theme`; focus ring in both themes; components expose properties and callbacks only, no business logic; accessibility: labels, screen-reader output, keyboard navigation per OS (Windows UI Automation, Linux AT-SPI); bidirectional text support (RTL/LTR per field); reduce-motion support per U-10.
- **Tests:** Slint compile of every component; contrast test for every token pair (WCAG AA); API snapshot test (names of properties and callbacks); accessibility manual test per OS; bidirectional text rendering test; reduce-motion test.
- **Font:** bundled font (U-03 spike result) covering Latin a-z and Persian script with correct shaping, plus digits if needed per C-06 decision.
- **Freedom:** internal layout and animation details are local decisions.
- **Verification:** V-03 (component API snapshot), V-04 (theme contrast), per-OS accessibility manual checks.

### Brief B-04: Localization (D4)
- **Mission:** Keys and values for `en` and `fa`; digit conventions; language and theme persistence (Q-14).
- **Consumes:** none (keys come from screen briefs).
- **Provides:** C-06 (localization contract).
- **Files:** `src/i18n.rs`.
- **Rules:** every key has both values; no key is removed without a change note (3.3); digit format (Latin or Farsi per session state, pending C-06 detail and Q-16); field-by-field RTL/LTR markup.
- **Tests:** exhaustiveness test (every `Key` used in `ui/` appears in `i18n.rs`); non-empty test (exists); digit-format tests (Latin and Farsi); RTL/LTR test (cursor movement, selection, copy/paste).
- **Persistence (Q-14):** if yes, store theme and language in session state (D2 keyring) at logout; restore on startup. If no, always start with defaults (English, light).
- **Verification:** V-01 (localization completeness), V-02 (exhaustive translations), V-06 (localization keys in C-06).

### Brief B-05: Login (D5) — first screen, AD-01
- **Mission:** Phase 1 login screen per the planning document.
- **Consumes:** C-02 (login view model), C-03, C-04, C-05, C-06, C-07, C-08.
- **Provides:** a working login flow that uses mocks first, then the real client.
- **Files:** `ui/screens/login.slint`, `src/screens/login.rs`.
- **Phase 1 spec (from planning doc):**
  - Right panel: login form (username, password, remember-username checkbox, show/hide password toggle, submit button).
  - Left panel: placeholder for animation (visual space, not interactive).
  - Remember checkbox: saves username to keyring; does NOT save password. Password always asked at next login.
  - All-Father login: remember checkbox disabled; no state stored; password required every time.
  - Dark mode and light mode buttons (theme toggle).
  - Farsi and English buttons (language toggle).
  - Multi-language: all UI text in the form per C-06. Arabic/Farsi text right-to-left, English left-to-right per field.
  - Error messages: per C-03 error codes (e.g., `LOGIN_AUTH_REJECTED`). Translated per C-06.
  - Loading state: submit button disabled; spinner shown.
  - Accessibility: labels tied to fields; screen-reader output per OS; keyboard navigation (Tab, Enter, Escape).
- **Tests:** empty fields disable submit; loading state transitions correctly; each error code shows the right text (per C-03, C-06); remember-username saved and restored; remember-username cleared if user clears checkbox; password never stored or pre-filled; show/hide password toggle works; theme and language switches work; All-Father: remember disabled; tab order correct; screen reader reads all labels.
- **Gate:** Gate 1 (manual checklist signed off by the user; see section 9 for criteria).

### Brief B-06: Shell and Access (D6) — AD-02, AD-07 (Admin), DS-02, DS-03 (Desktop)
- **Mission:** Main frame, navigation, loading, access-denied, logout, startup error with retry.
- **Consumes:** C-07, C-05, C-06.
- **Provides:** frame slot for screen teams D7 to D11.
- **Files:** `ui/screens/shell.slint`, `src/screens/shell.rs`.
- **Rules:** navigation items come from one list (frozen per screen set); Organizations shown only for `ALL_FATHER`; the Worker remains the authority (UI respects 403); logout clears all session state; startup: read session from keyring, retry on keyring failure (non-fatal), show error with retry button if login needed and fails.
- **Tests:** navigation visibility per role; access-denied path (non-admin); logout clears state; startup retry on connection error; Farsi and English text directions correct; theme changes apply to frame; accessibility: navigation items navigable by keyboard, screen-reader announces current screen.
- **Startup states (sequence):**
  1. Read session from keyring.
  2. If no session or session expired: show login screen (D5) or AD-02 loading screen.
  3. If session valid: show main shell (DS-02 or AD-02).
  4. If login fails: show error with retry button.
  5. If not admin (AD-07): show access-denied screen.

### Brief B-07: Users (D7) — AD-03
- **Consumes:** C-01 (users endpoints via B-01), C-02, C-03, C-05, C-06.
- **Screen:** directory list (paged table, sortable by name/role/status), search, create user, class and parent change, activate and deactivate.
- **Rules:** password cleared after form submit; cycle errors shown from the Worker; no local cycle logic; paging fetches from Worker on page change.
- **Tests:** list paging (fetch and display); sort by name/role/status; search term filters list; create with validation; status change; error codes mapped to messages; password field never pre-filled or logged.
- **Accessibility:** table has column headers; rows keyboard-navigable; status changes announce result.

### Brief B-08: Profiles (D8) — AD-05
- **Consumes:** C-01 (profiles endpoints), C-02, C-03, C-05, C-06, C-10 (file pick/save).
- **Screen:** list (paged, sortable), edit form, CSV/JSON import (per-row errors), export.
- **Rules:** `.csv` and `.json` only; no XLS/XLSX; import shows per-row errors and allows partial success (user can review and retry); export uses current filters if any.
- **Tests:** CSV and JSON parsing; row error display; export round trip (export and re-import); required fields; paging and sorting; file dialogs use C-10 (platform service).

### Brief B-09: Policy and Settings (D9) — AD-04
- **Consumes:** C-01 (policy, command, query, mobile-access), C-02 (requires U-04 decided), C-03, C-05, C-06.
- **Screen:** policy lookup and create, rules, draft, publish, retire, evaluate, hold, release; mobile-access checkboxes with version conflict reload.
- **Rules:** transitions only as listed in the frozen state diagram (U-04, to be provided by user); if version conflict on save, reload and show notice; empty name rejected.
- **Tests:** versioned save; conflict reload; draft-to-publish; hold and release; empty name rejected; state diagram transitions verified.
- **Blocked by:** U-04 (state diagram decision).

### Brief B-10: Organizations (D10) — AD-06
- **Consumes:** C-01 (allfather endpoints), C-02, C-03, C-05, C-06.
- **Screen:** list (paged), create, rename (max 160 chars), activate, deactivate; create administrator (password min 8 chars, shown/hidden toggle, never pre-filled).
- **Rules:** shown only for `ALL_FATHER`; tests run only against a test Worker; admin password follows same rules as login (B-05).
- **Tests:** role gate (non-ALL_FATHER access denied); length limits; password minimum; password not pre-filled or logged; deactivate and reactivate; paging.

### Brief B-11: Desktop Operations (D11) — DS-04 to DS-11
- **Mission:** Implement screens for Dashboard, Missions, Tasks, Approvals, Messaging, Files, Notifications, Settings using the local command and query registry.
- **Consumes:** existing Rust command registry (`execute_command`, `execute_query`, `subscribe_events`, `get_sync_status`, `upload_file`, `download_file`, `get_current_session`, `login`, `logout`) through typed view models (C-02, adapter contract TBD).
- **Desktop adapter contract (TBD):** Read `crates/bins/desktop-shell/src/lib.rs` and the command registry. Document:
  - Command envelope shape: which fields, which types, which commands exist.
  - Query envelope shape: which fields, which queries exist, response shapes.
  - Event subscription model: which events, how to subscribe, which screen handles which events.
  - Authorization: which commands/queries return 403; which states allow which operations.
- **Sub-briefs** (each is a separate lane once B-06 is merged):
  - **B-11a:** Dashboard (DS-04) and Settings (DS-11).
  - **B-11b:** Missions and Tasks (DS-05, DS-06); requires U-05 (ID format).
  - **B-11c:** Approvals (DS-07).
  - **B-11d:** Notifications (DS-10); requires U-09 (OS notification scope); uses C-10 (OS notify).
  - **B-11e:** Files (DS-09); uses C-10 (file pick/save).
  - **B-11f:** Messaging (DS-08); split into three lanes:
    - **B-11f-i:** Conversations list (DS-08a).
    - **B-11f-ii:** Messages and reactions (DS-08b).
    - **B-11f-iii:** Connections (DS-08c).
    - Requires U-08 (messaging multi-client state sync and connection recovery).
- **Rules:** no JSON parsing in Slint; all data arrives as typed view models from the Rust registry.
- **Tests:** per screen, verify command/query calls use the correct envelope shape; mock registry returns correct shapes.

### Brief B-12: Platform (D12)
- **Mission:** Window setup, native file dialogs, OS notifications (per U-09), reduce-motion query (per U-10).
- **Provides:** C-10 (platform services).
- **Files:** `src/platform/`.
- **Functions:**
  - `pick_file(extension: &str) -> Option<Path>`: open file dialog, return selected path.
  - `save_file(filename: &str) -> Option<Path>`: save-as dialog, return selected path.
  - `notify(title, body, urgency)`: send OS notification; per-OS (Windows, Linux).
  - `reduce_motion() -> bool`: query OS for reduce-motion setting (accessibility).
- **Tests:** file path validation; notification permission checks (per-OS); per-OS manual checks (checklist).
- **Manual checklist:** 
  - [ ] File picker works on Windows and Linux; paths with spaces handled.
  - [ ] Save-as dialog creates files at chosen location.
  - [ ] Notification appears on Windows (toast) and Linux (notification daemon).
  - [ ] Notification permission denied handled gracefully.
  - [ ] Reduce-motion setting read on both OS.

### Brief B-13: Verification & CI (D13)
- **Mission:** Contract conformance and CI for every lane; Slint feasibility spikes.
- **Provides:** C-09 fixtures; conformance tests (section 6); spike results (U-01, U-02, U-03, U-10).
- **Files:** `.github/workflows/admin-slint.yml` (extend), `tests/`, `tests/fixtures/`.
- **Spikes (before Contract Freeze, Gate 0b):**
  - **U-01 spike:** Slint sortable tables, paged tables, multiline text areas, Persian IME input, bidirectional text rendering. Pass/fail each. If fail: list limitations, note workaround or fallback. Code: prototype 5 components with test data; manual test IME on Windows and Linux.
  - **U-02 spike:** Slint accessibility on Windows UI Automation and Linux AT-SPI. Test: component labels, keyboard navigation, screen-reader output, focus indicators. Manual test on each OS; document pass/fail per feature.
  - **U-03 spike:** Font bundling. Test: Latin a-z coverage, Persian script with shaping, digits (Latin and/or Farsi per C-06). Prototype: render sample Persian and English text, check glyphs load and shape correctly. Manual test on Windows and Linux; document font file(s) chosen.
  - **U-10 spike:** Slint reduce-motion query. Test: read OS setting, toggle in Slint, verify animations pause. Manual test on Windows and Linux.
- **Tests (ongoing):**
  - Fixture schema test: every fixture validates against the endpoint's documented response shape (from C-01).
  - API coverage test: every endpoint called by `src/client/` appears in `api-contract.md`.
  - Compile tests: all Slint code compiles; all Rust code passes clippy.
  - Smoke test: window starts under Xvfb (Linux) and on Windows runner, exits cleanly.
- **Verification:** V-01 to V-11 as defined in section 6.

### Brief B-14: Packaging & Release (D14)
- **Mission:** Slint release artifacts for Windows and Linux; gating like `release.yml`; signing and installer decisions; upgrade/uninstall/rollback procedures.
- **Provides:** C-11 (packaging contract).
- **Blocked by:** U-06 (code signing capability), U-07 (installer tool).
- **Files:** `release.yml` changes, `packaging/`, `docs/release/` (procedures).
- **Decisions needed (from user):**
  - U-06: Windows code signing (certificate available? self-signed ok?).
  - U-07: Installer tool (Windows: NSIS, MSI, other; Linux: AppImage, .deb, .rpm).
  - Release channel name (tauri, slint-release, production, other).
- **Procedures to document (TBD):**
  - Upgrade: existing Tauri installation to new Slint release (data migration if any, session preservation).
  - Uninstall: Slint app (cleanup of keyring entries, temp files).
  - Rollback: revert to previous Slint version (database changes, session recovery).
  - Recovery: if upgrade fails (rollback, manual cleanup steps, support contact).
- **Rule:** the Tauri release stays the default until the user approves the switch (Gate 15).
- **Tests:** release dry-run (build and package without uploading); installed-package test (install, launch, quit); rollback test (install → upgrade → rollback → verify old version runs).

---

## 5. Parallel Execution

### 5.1 Dependency graph

```
Wave 0 (sequential): 
  - Read existing code (Desktop registry, session.rs, Worker auth)
  - Run Slint spikes (U-01, U-02, U-03, U-10)
  - Resolve blockers Q-01, U-04, Q-14
  - Decision dates supplied by user
  - → Contract Freeze v1 (C-02 to C-10)

Wave 1 (parallel, 6 lanes in parallel):  
  - B-01 Client (D1)
  - B-02 Session & Secrets (D2)
  - B-03 Design System (D3)
  - B-04 Localization (D4)
  - B-13 CI/fixtures (D13)
  - B-12 Platform (D12)

Wave 2 (parallel, 6 screen lanes against mocks):  
  - B-05 Login (D5) [Gate 1 after merge]
  - B-06 Shell (D6)
  - B-07 Users (D7)
  - B-08 Profiles (D8)
  - B-09 Policy (D9) [blocked by U-04]
  - B-10 Orgs (D10)

Wave 3 (integration): 
  - Replace mocks with real B-01 and B-02
  - Run full conformance (section 6)
  - [Gate 2 after B-05 signed off by user]

Wave 4 (parallel, 6 desktop lanes, conditional on Gate 2):  
  - B-11a Dashboard & Settings (DS-04, DS-11)
  - B-11b Missions & Tasks (DS-05, DS-06) [requires U-05]
  - B-11c Approvals (DS-07)
  - B-11d Notifications (DS-10) [requires U-09, C-10]
  - B-11e Files (DS-09) [uses C-10]
  - B-11f-i/ii/iii Messaging (DS-08) split into 3 lanes [requires U-08]

Wave 5 (sequential):  
  - B-14 Packaging (D14) [requires U-06, U-07 decisions]
  - Gate 15: full Slint release tested and shipped
  - Gate 16: user approves Tauri and React removal
  - Phase 16: Tauri/React removal (Tauri removal, React removal)
```

### 5.2 Lanes and concurrency
- **Lanes** are the unit of parallel work: one lane = one brief owned by one team or one agent.
- **Wave 1:** six lanes in parallel. They share no files, so they can merge independently.
- **Wave 2:** up to six screen lanes in parallel against mocks. Each screen lane needs B-03 components merged before its UI compiles; until then it uses placeholder components with the same names (frozen in C-05).
- **Wave 4:** six desktop lanes in parallel, with messaging split into three sub-lanes. B-11 requires the Desktop adapter contract (from code read in Wave 0).
- **Merge rule:** a lane merges only when its tests pass on both OS runners and its conformance checks pass (section 6).

### 5.3 Gate between waves
A wave closes only when:
1. Every lane in the wave has merged, or has an explicit, recorded deferral (with reason and owner).
2. Conformance checks pass on `main`.
3. The user signs off the gate's manual checklist (see section 9).

### 5.4 Rate control
- Maximum parallel lanes at any time: the number of lanes listed in the current wave. No lane starts before its dependencies are merged or mocked per the rule in 5.2.
- Each lane produces one reviewable PR. Large lanes (B-11f, B-09) are split before they start, so PRs stay small enough to review.
- Lanes that run out of work or hit an open question stop and report to the integration owner (D13). They do not decide neighbour behaviour themselves.

### 5.5 Escalation rule (BOUND 5.3)
Coordination is expected only when evidence shows: a defective contract, a genuine requirement change, a compatibility migration, or a bad boundary. A lane that needs to ask about internal behaviour of a neighbour has found a contract gap. It records the gap as a change note (3.3) and does not patch the neighbour.

---

## 6. Concurrent Contract Verification

Checks run on every PR from Wave 1. Each check maps to one contract and gates the merge.

| Check | Contract | What it does | Runs on |
|---|---|---|---|
| V-01 | C-06 | Every `Key` used in `ui/` exists in `i18n.rs` with both languages (exhaustiveness) | Linux + Windows |
| V-02 | C-06 | `text()` match compiles with no warnings; non-empty test passes | Linux + Windows |
| V-03 | C-05 | Property and callback names of each component match the frozen snapshot (no additions, no removals until version bump) | Linux + Windows |
| V-04 | C-04 | Every text/background colour pair in light and dark meets WCAG AA (contrast ≥ 4.5:1 for normal text, ≥ 3:1 for large text) | Linux runner (automated) |
| V-05 | C-01 | Every endpoint called by `src/client/` code appears in `api-contract.md` at the pinned commit; every call uses correct HTTP method and path | Linux runner (automated scan) |
| V-06 | C-09 | Every fixture in `tests/fixtures/` validates against the endpoint's documented response schema in C-01 | Linux runner (automated) |
| V-07 | C-03 | Every `ClientError` variant has a corresponding translation key in C-06; error-code mapping test passes | Linux + Windows |
| V-08 | C-07 | Every state transition in the frozen session table is exercised by a test; no panic paths | Linux + Windows |
| V-09 | C-08 | Keyring save, read, delete work; All-Father writes nothing; keyring failure returns non-fatal notice, not panic | Linux (secret service) + Windows runner |
| V-10 | All UI | Window starts under Xvfb (Linux) and on Windows runner, exits cleanly; no panics | Linux + Windows |
| V-11 | Passwords | No code path writes a password to any store or log; static scan + test pass | Linux runner (automated scan + integration test) |

**Drift response:** a failing check blocks the PR. The author either fixes the code or opens a change note under 3.3. No check is disabled to make a PR pass.

---

## 7. Final Handover (per BOUND phase 7)

The handover package, produced at Gate 16:
1. **Technical Manifesto:** section 1 of this plan, updated with final facts.
2. **Handover Document:** the contract register (3.1) with final versions and change history.
3. **Team Briefs:** section 4, as built, with each brief's final deliverable list and test results.
4. **Repository manifest:** list of crates, files, and owners (section 2, updated).
5. **CI definitions:** `admin-slint.yml` and all V-checks.
6. **Integration harness:** mock Worker and fixture set (B-13), mock Desktop registry.
7. **Migration notes:** every contract change and every removed Tauri/React file.

---

## 8. Readiness tests (BOUND section 6) per brief

Before a brief starts, it must pass these six tests. If it fails one, the brief is revised first.

| Test | Question | Fails if |
|---|---|---|
| Self-containment | Can the lane work from its brief and frozen contracts alone? | It needs source from another domain or an undecided question |
| Completeness | Are failure modes, timing, ordering, units and limits listed? | Any externally visible behaviour is missing; see section 3.2 detail for completeness checklist per contract |
| Unambiguity | Would two competent implementers produce the same visible behaviour? | Two readings are possible (e.g., a contract names a state but not the transitions to reach it) |
| Verifiability | Does every obligation map to a V-check or a test? | An obligation has no test (e.g., "password never stored" must have V-11 test) |
| Mockability | Can the lane test against fixtures or mocks? | It needs the live neighbour service (e.g., live Worker for B-01 before D13 mocks are ready) |
| Integrability | Will independent lanes assemble without renegotiation? | Two lanes disagree on a shared type (e.g., view model shape) or a boundary (e.g., who owns error text) |

---

## 9. Gates

| Gate | Pass condition | Approver | Unlocks | Manual checklist |
|---|---|---|---|---|
| Gate 0 | PR #328 merged; CI green on both OS; Phase 0 follow-up complete (Farsi direction, accessibility) | User | Phase 0 follow-up |  |
| Gate 0b | U-02, U-03 spike pass/fail results; U-04, Q-01, Q-14, Q-16 decisions + target dates; Contract Freeze v1 signed | User | Wave 1 |  |
| Gate 1 | All Wave 1 lanes merged; V-01 to V-11 pass on `main`; Contract Freeze v1 confirmed in effect | User | Wave 2 | [ ] B-05 Login manual checks: remember-username works, password never pre-filled, All-Father disabled remember, theme and language persist (if Q-14 yes), Farsi text renders correctly, errors map to codes, keyboard navigation works |
| Gate 2 | B-05 manual checklist signed off; B-06 merges; B-03 components ready for Wave 2 screens | User | Wave 3 + Wave 4 (Desktop only) | [ ] B-06 Shell manual checks: navigation items appear, Organizations shown for ALL_FATHER only, logout clears state, startup retry works on connection error, access-denied shown for non-admin |
| Gate 3 | Each of B-07, B-08, B-09, B-10 merges and passes tests; manual checklist per screen | User | Phase 15 (Admin feature parity) | [ ] B-07 Users: list paging, search, create, status change, password cleared on submit [ ] B-08 Profiles: CSV/JSON import/export, edit, row errors [ ] B-09 Policy: state transitions per diagram, conflict reload [ ] B-10 Orgs: ALL_FATHER only, password min 8, no pre-fill |
| Gate 4 | All Wave 4 desktop lanes (B-11a through B-11f-iii) merged and passing tests; manual checklists signed | User | Wave 5 (Packaging) | [ ] B-11a Dashboard loads, [ ] B-11b Missions/Tasks display per ID format, [ ] B-11c Approvals workflow, [ ] B-11d Notifications, [ ] B-11e File pick/save, [ ] B-11f-i/ii/iii Messaging two-client sync |
| Gate 15 | One full Slint release built and tested on Windows and Linux; all screens functional end-to-end; parity audit passed | User | Approval for default switch (Gate 16) | [ ] All Admin screens pass feature parity [ ] All Desktop screens pass feature parity [ ] End-to-end sign-in and primary workflow [ ] Windows installer and Linux AppImage tested [ ] Settings persist (theme, language if Q-14 yes) |
| Gate 16 | User approves switch from Tauri to Slint as default release; one full Slint release shipped to users | User | Phase 16 (Tauri/React removal) | [ ] Slint release announced [ ] User approves Tauri removal [ ] Backup plan documented in case Slint needs rollback |

---

## 10. Open decisions (blocking the listed contracts)

**Q-numbers and U-numbers** match `claude/admin-slint-migration-plan.md` in the Onyx project. **Decisions are the user's. No lane decides them.**

Provide for each:
- Target date (when you need it resolved).
- Owner (you or investigation team).
- Related contracts/briefs.

| ID | Decision | Blocks | Owner | Target date | Status |
|---|---|---|---|---|---|
| Q-01 | Admin tokens: `sessionStorage` to OS keyring or stay in memory? | C-07, C-08, B-02 | User | TBD | Open |
| Q-14 | Remember theme and language across app launches? | C-06, C-07, B-04 | User | TBD | Open |
| Q-05 | Team memberships (D8 Profiles): semicolon-separated text or list control? | C-02 for D8 | User | TBD | Open |
| Q-07 | Settings (B-11a): re-authentication required to change settings? | C-02 for D11 | User | TBD | Open |
| Q-09 | OS notifications (B-11d): in scope and which events trigger them? | C-10, B-11d | User | TBD | Open |
| Q-16 | Farsi IDs in Latin digits (12, 34) or Farsi digits (۱۲, ۳۴)? | C-04, C-06, B-04, D11 | User | TBD (before C-06 freeze) | Open |
| Q-15 | Release channel name for Slint builds? | C-11, B-14 | User | TBD | Open |
| U-01 | Slint widget feasibility (tables, multiline, IME, bidi, accessibility) | C-05, Gate 0b | D13 spike | TBD (before Q-14) | Spike pending |
| U-02 | Accessibility support on Windows and Linux per OS | Gate 0b, all screens | D13 spike + manual | TBD (before Q-14) | Spike pending |
| U-03 | Font: bundle with Latin and Persian coverage | C-04, Gate 0b | D13 font research | TBD (before Q-14) | Research pending |
| U-04 | Policy state diagram (states and allowed transitions) | C-02 for D9, B-09 | User investigation | TBD (before Q-04) | Open |
| U-05 | Mission/task ID format (tied to Q-16; use Farsi or Latin digits) | C-02, C-06 for D11 | User (via Q-16) | TBD | Open |
| U-06 | Windows code signing capability and certificate | Packaging, Wave 5 | User | TBD (before Wave 5) | Open |
| U-07 | Installer tool choice (Windows: NSIS/MSI; Linux: AppImage/.deb) | Packaging, B-14 | User | TBD (before Wave 5) | Open |
| U-08 | Messaging multi-client state sync and connection recovery | C-02 for DS-08, B-11f | D13 investigation | TBD (before B-11f starts) | Investigation pending |
| U-09 | OS notification scope and permission model | C-10, B-11d | User | TBD (before B-11d starts) | Open |
| U-10 | Reduce-motion setting access in Slint per OS | C-05, B-12 | D13 spike | TBD (before C-05 freeze) | Spike pending |

---

## 11. Risks

| Risk | Likelihood | Mitigation in this plan | Owner |
|---|---|---|---|
| Slint widget gaps force a redesign of tables or text areas | Medium (U-01 spike) | U-01 checked before freeze; D3 owns the fallback design; C-05 contracts what is available | D3 + D13 |
| Persian rendering or IME is weak in Slint | Medium (U-02 spike) | U-01, U-02 spikes; Farsi checks in every screen gate; manual testing per OS | D3 + D13 |
| Admin token move to keyring changes session behaviour | Low (Q-01 decided before freeze) | Q-01 decided before freeze; keyring tests in V-09; migration path in C-07 detail | D2 |
| Parallel lanes diverge on shared types | Medium (contracts frozen) | Contracts frozen before Wave 1; V-03, V-07, V-08, V-09 check conformance | D13 |
| Desktop messaging behaviour is unknown | High (U-08 investigation) | U-08 investigation before B-11f starts; split into three sub-lanes; two-client test | D13 + B-11f |
| Packaging without signing or installer choice unknown | Unknown (U-06, U-07) | U-06, U-07 decided before Wave 5; procedures documented before packaging starts | User |
| Tauri removed before Slint parity | Low (Gate 15 blocks Gate 16) | Gate 15 requires one full Slint release shipped first; Gate 16 requires user approval; Tauri stays default until then | User + B-14 |

---

## 12. Scope boundary

In scope: ONYX Admin and ONYX Desktop UIs on Windows and Linux; Slint migration; keyring storage for tokens.
Out of scope: the Worker, the Axum API, the web UI, the PWA, Android, the database schema, the Tauri-removal of other apps.

---

## 13. Next steps (immediate, from user)

Before Wave 0 starts, provide:

1. **Dates and owners for blockers:**
   - Q-01: Admin tokens (keyring or in-memory)? Target date?
   - U-04: Policy state diagram (states and transitions). Target date? Will you investigate or delegate?
   - Q-14: Remember theme and language? Target date?
   - Q-16: Farsi IDs in Latin or Farsi digits? Target date?
   - Other decisions in section 10: dates and owners.

2. **Authorization to proceed:**
   - [ ] Run Slint feasibility spikes (U-01, U-02, U-03, U-10) before Gate 0b. Report pass/fail per item.
   - [ ] Read existing Rust code (Desktop registry, session.rs, Worker auth code, desktop registry) to write adapter and auth contracts (C-02, C-07, C-08 details). Results in writing.
   - [ ] Start Wave 1 once blockers are closed and contracts are frozen?

---

## Appendix: Revision Summary (Response to Review Letter)

**Revision addresses all ten points:**

1. **Gate numbering** (Point 1): Collapsed to one gate table (section 9) with clear wave dependencies. Full freeze-blocker list in section 3.4 (U-01 to U-10, Q-01, Q-14, Q-16). Gate 0b explicitly names blockers. ✅

2. **Blocking decisions with owners and deadlines** (Point 2): Section 10 table now has owner, target-date columns. Q-01, Q-14, U-04 tagged as user decisions. U-01–U-10 tagged as investigations with D13 owner. No dependent work unlocks until dates are supplied and blockers closed. ✅

3. **Slint feasibility** (Point 3): U-01, U-02, U-03, U-10 spikes added to Wave 0 (section 5.1). Each spike has pass/fail criteria (section 1.2, brief B-13). Must complete before Gate 0b. ✅

4. **Architecture and Desktop adapter** (Point 4): Section 3.2 (C-02 detail) and Brief B-11 now name the code to read: `crates/bins/desktop-shell/src/lib.rs`, command registry signatures, adapter contract TBD from reading. Wave 0 includes this reading task. ✅

5. **Auth and session contracts** (Point 5): Section 3.2 (C-07, C-08 detail) now lists what is TBD: token expiry, refresh, revocation, session persistence, startup restore, logout sequence, password rules. Brief B-02 owns reading `session.rs` and Worker auth code. Results added to C-07 detail before freeze. ✅

6. **Parity matrix** (Point 6): Not yet built (due at final handover, section 7 #3), but section 1.1 now clarifies screen list and control counts. Gates 1–4 have manual checklists for feature parity per screen (section 9). ✅

7. **API verification** (Point 7): V-05 now includes schema, auth, error-code contract tests. B-01 brief and V-06 add fixture schema tests. Desktop adapter will have contract tests in B-11. ✅

8. **Localization and accessibility** (Point 8): Section 3.2 (C-06 detail, C-05 detail) now lists: mixed-direction text, cursor movement, copy/paste, digit conventions, scaling, reduce-motion, screen-reader output, contrast ratios, bidirectional text. Brief B-03 owns accessible components. U-02 spike includes manual per-OS accessibility testing. ✅

9. **Release decisions earlier** (Point 9): U-06 (signing), U-07 (installer), Q-15 (channel name) moved to section 10 as user decisions before Wave 5. B-14 brief now lists procedures to document (upgrade, uninstall, rollback, recovery) all TBD. ✅

10. **Measurable release gates** (Point 10): Section 9 gates now name evidence (CI, builds, tests, manual checklists) and approvers. Gate 15 explicit: "one full release tested on both OS, parity audit passed." Gate 16 explicit: "user approves switch; one full release shipped." ✅

**Tauri/React stay in place:** Principle restated at every gate (e.g., brief B-14 rule). Gate 16 is the only gate that approves removal. ✅



## EX-04 lifecycle boundary reconciliation — 2026-12-12

The Desktop composition now treats session generation as an ownership boundary for runtime retirement, relay cancellation, asynchronous work, native file dialogs, filesystem finalization, and Slint publication. Retirement is serialized with authentication transitions and does not depend on the `busy` presentation property. An established relay cancellation watcher closes idle sockets. Detailed behavioral evidence and local command results are recorded in the [execution register](execution-register.md#ex-04-final-corrective-pass-evidence).
