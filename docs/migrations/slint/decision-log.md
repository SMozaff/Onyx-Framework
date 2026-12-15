# ONYX Slint Migration — BOUND Decision Log

**Document ID:** ONYX-MIG-SLINT-DECISIONS  
**Documentation reviewed:** 2026-12-10 (not a new technical acceptance review)

## Contents

- [Confirmed decisions](#confirmed-decisions)
  - [P-01 — Desktop hosting architecture](#p-01--desktop-hosting-architecture)
  - [Q-01 — Admin token persistence](#q-01--admin-token-persistence)
  - [Q-05 — Profile team-membership representation](#q-05--profile-team-membership-representation)
  - [Q-14 — Theme and language preferences](#q-14--theme-and-language-preferences)
  - [Q-16 / U-05 — ID digit display](#q-16--u-05--id-digit-display)
  - [U-04 — Policy lifecycle and transitions](#u-04--policy-lifecycle-and-transitions)
- [Gate 0b blockers — still open](#gate-0b-blockers--still-open)
- [Baseline and governance notes](#baseline-and-governance-notes)
- [Gate 0b formal sign-off record](#gate-0b-formal-sign-off-record)
- [Owner decisions recorded 2026-10-29](#owner-decisions-recorded-2026-10-29)
- [Gate 0b coordination and font (2026-10-29)](#gate-0b-coordination-and-font-2026-10-29)
- [U-04 error codes (2026-10-31)](#u-04-error-codes-2026-10-31)
- [C-09 fixture provenance (2026-10-31)](#c-09-fixture-provenance-2026-10-31)
- [C-01 API contract re-pin (2026-10-31)](#c-01-api-contract-re-pin-2026-10-31)
- [Q-05 team names and semicolons (2026-10-31)](#q-05-team-names-and-semicolons-2026-10-31)
- [Future priority: diagnostics collection (after migration, 2026-10-31)](#future-priority-diagnostics-collection-after-migration-2026-10-31)
- [U-10 motion preference fallback (2026-10-31)](#u-10-motion-preference-fallback-2026-10-31)
- [Staff accounts on import (owner decision, 2026-11-01)](#staff-accounts-on-import-owner-decision-2026-11-01)
- [Creation report with one-time passwords (owner decision, 2026-11-01)](#creation-report-with-one-time-passwords-owner-decision-2026-11-01)
- [Creation report format (owner decision, 2026-11-01)](#creation-report-format-owner-decision-2026-11-01)
- [Creation report columns (owner decision, 2026-11-01)](#creation-report-columns-owner-decision-2026-11-01)
- [Postponed: staff account import and creation report (owner decision, 2026-11-01)](#postponed-staff-account-import-and-creation-report-owner-decision-2026-11-01)
- [Backend accounts lane: status (2026-11-01)](#backend-accounts-lane-status-2026-11-01)
- [Backend accounts: decisions (owner approved "decide and document", 2026-11-01)](#backend-accounts-decisions-owner-approved-decide-and-document-2026-11-01)
- [Rust toolchain in local sandboxes (2026-11-01)](#rust-toolchain-in-local-sandboxes-2026-11-01)
- [C-01 API contract re-pin (2026-11-01)](#c-01-api-contract-re-pin-2026-11-01)
- [Q-05 implementation: team name validator (2026-11-01)](#q-05-implementation-team-name-validator-2026-11-01)
- [P-01 owner decision: B1 approved conditionally (2026-11-04)](#p-01-owner-decision-b1-approved-conditionally-2026-11-04)
- [RustSec advisories: root-cause fix (2026-11-06)](#rustsec-advisories-root-cause-fix-2026-11-06)
- [U-10 Windows reduce-motion reader implemented (2026-11-07)](#u-10-windows-reduce-motion-reader-implemented-2026-11-07)
  - [U-10 Windows follow-up (2026-11-07)](#u-10-windows-follow-up-2026-11-07)
  - [PR #409 merge order (2026-11-07)](#pr-409-merge-order-2026-11-07)
- [File-send route selection (owner decision, 2026-11-07)](#file-send-route-selection-owner-decision-2026-11-07)
- [Track A and Track B status (2026-11-07)](#track-a-and-track-b-status-2026-11-07)
- [Track B session owner: step 1 (2026-11-07)](#track-b-session-owner-step-1-2026-11-07)
- [Track B session owner: step 2, desktop-slint switched (2026-11-07)](#track-b-session-owner-step-2-desktop-slint-switched-2026-11-07)
- [Track B steps 3 and 5: lifecycle and coexistence (2026-11-07)](#track-b-steps-3-and-5-lifecycle-and-coexistence-2026-11-07)
- [Keyring adapter: hermetic tests (fix for the two failing keyring tests, 2026-11-07)](#keyring-adapter-hermetic-tests-fix-for-the-two-failing-keyring-tests-2026-11-07)
- [desktop-slint lifecycle tests (Track B step 4, 2026-11-08)](#desktop-slint-lifecycle-tests-track-b-step-4-2026-11-08)
- [desktop-slint lifecycle tests (Track B step 4, 2026-11-08)](#desktop-slint-lifecycle-tests-track-b-step-4-2026-11-08-1)
- [Ready-to-build items: status (2026-11-08)](#ready-to-build-items-status-2026-11-08)
- [CI: web-ui and mobile-pwa checks removed (2026-11-09)](#ci-web-ui-and-mobile-pwa-checks-removed-2026-11-09)
- [Open items reconciled against the log (2026-11-09)](#open-items-reconciled-against-the-log-2026-11-09)
- [Audit reconciliation addendum (2026-11-10)](#audit-reconciliation-addendum-2026-11-10)
  - [File route selection cadence — owner clarification](#file-route-selection-cadence--owner-clarification)
  - [Desktop/Admin session policy status](#desktopadmin-session-policy-status)
  - [Backend O-1–O-6 status](#backend-o-1o-6-status)
  - [Current status versus historical evidence](#current-status-versus-historical-evidence)
- [Desktop Slint TEST BUILD workflow (issue #445, 2026-11-11)](#desktop-slint-test-build-workflow-issue-445-2026-11-11)
- [Desktop Slint TEST BUILD: first passing run (issue #445, 2026-11-12)](#desktop-slint-test-build-first-passing-run-issue-445-2026-11-12)
- [All-Father username and email now come from secrets (2026-11-13)](#all-father-username-and-email-now-come-from-secrets-2026-11-13)
- [All-Father cross-organization scope (2026-11-14)](#all-father-cross-organization-scope-2026-11-14)
- [Audit scope for reads (2026-11-14)](#audit-scope-for-reads-2026-11-14)
- [Audit decisions, update (2026-11-14)](#audit-decisions-update-2026-11-14)
- [Audit deletion (2026-11-14)](#audit-deletion-2026-11-14)
- [Session record: 2026-11-14 (decisions and changes)](#session-record-2026-11-14-decisions-and-changes)
  - [Decisions (owner)](#decisions-owner)
  - [Changes (by branch)](#changes-by-branch)
  - [Verification](#verification)
  - [Open](#open)
- [Decisions recorded 2026-11-15](#decisions-recorded-2026-11-15)
- [Admin Slint parity matrix written (2026-11-23)](#admin-slint-parity-matrix-written-2026-11-23)
  - [Changes](#changes)
  - [Verification](#verification-1)
  - [Open](#open-1)
- [R-25 fixes and R-26 determination (2026-11-23)](#r-25-fixes-and-r-26-determination-2026-11-23)
  - [Changes](#changes-1)
  - [Verification](#verification-2)
- [R-28 — shared Latin-digit helper applied to Slint Admin (2026-11-23)](#r-28--shared-latin-digit-helper-applied-to-slint-admin-2026-11-23)
- [Admin Slint completion A implemented (2026-11-23)](#admin-slint-completion-a-implemented-2026-11-23)
  - [Changes](#changes-2)
  - [New catalog keys](#new-catalog-keys)
  - [Verification](#verification-3)
  - [Open](#open-2)
- [S9 — Gate 0b evidence package assembled (2026-11-23)](#s9--gate-0b-evidence-package-assembled-2026-11-23)
  - [Artifacts (all PROPOSED — no approval implied)](#artifacts-all-proposed--no-approval-implied)
  - [Master reconciliation](#master-reconciliation)
  - [Verification boundary](#verification-boundary)
- [S7 — Desktop Slint login/session parity (2026-11-25)](#s7--desktop-slint-loginsession-parity-2026-11-25)
  - [Changes (R-40 / R-41)](#changes-r-40--r-41)
  - [Tests added](#tests-added)
  - [Verification boundary](#verification-boundary-1)
- [2026-12-06 — current-main governance/source reconciliation (audit, not a new decision)](#2026-12-06--current-main-governancesource-reconciliation-audit-not-a-new-decision)
  - [Source pins and corrections](#source-pins-and-corrections)
  - [Decisions and approvals not changed](#decisions-and-approvals-not-changed)
  - [Current CI snapshot](#current-ci-snapshot)
- [Owner confirmation — Gate 0b decisions (2026-12-06)](#owner-confirmation--gate-0b-decisions-2026-12-06)
- [Owner-directed Gate 0b closure with open exceptions (2026-12-07)](#owner-directed-gate-0b-closure-with-open-exceptions-2026-12-07)
- [S10 — Desktop Slint shell foundation started (2026-12-07)](#s10--desktop-slint-shell-foundation-started-2026-12-07)
- [S11 — Desktop Dashboard and Settings implemented (2026-12-07)](#s11--desktop-dashboard-and-settings-implemented-2026-12-07)
  - [Dashboard parity implemented](#dashboard-parity-implemented)
  - [Settings parity implemented](#settings-parity-implemented)
  - [Boundaries](#boundaries)
- [S12 — Desktop Missions and Tasks implemented (2026-12-07)](#s12--desktop-missions-and-tasks-implemented-2026-12-07)
  - [Source parity scope](#source-parity-scope)
  - [Implemented](#implemented)
  - [ID and query contract reconciliation](#id-and-query-contract-reconciliation)
  - [Explicit boundaries](#explicit-boundaries)
- [Owner-approved Desktop cutover decisions — 2026-12-08](#owner-approved-desktop-cutover-decisions--2026-12-08)
- [Documentation path reconciliation — 2026-12-10](#documentation-path-reconciliation--2026-12-10)


**Status:** Historical decision ledger; Gate 0b CLOSED BY OWNER DIRECTION WITH OPEN EXCEPTIONS (2026-12-07); Tauri removal separately authorized 2026-12-08. Contract Freeze v1 remains draft. See [current status](current-status.md). Earlier dated statements are historical, not current instructions.  
**Repository baseline inspected:** `913a36a5606c0241a15104cebae2c915997ea02b` (main, 2026-10-27).  
**Decision update:** 2026-10-27.  
**Authority:** User-confirmed decisions in the ONYX project conversation.  
**Rule:** Preserve unresolved items as blockers; do not infer approval from recommendations or investigations.

## Confirmed decisions

### P-01 — Desktop hosting architecture

- **Decision state:** Investigation authorized; final architecture not yet approved.
- **User decision:** Option B — separate native Slint host.
- **Authorized investigation:** B1 — separate executable reusing approved Rust backend crates in-process.
- **Boundary:** This authorizes feasibility investigation only. It does not authorize replacing the Tauri default, deleting Tauri/React, freezing the architecture, or claiming Gate 0b passed.
- **Next evidence required:** dependency graph and feature/build validation; shared composition/session boundary; authority and token ownership; event/subscription lifecycle; startup/shutdown/restart/error behavior; data-directory and packaging behavior; cross-platform build and smoke-test evidence.
- **Current finding:** `client-composition` is a reusable workspace library and `AppState` exposes command/query/event registries, but `desktop-shell` currently owns Tauri-bound session orchestration, secure storage wiring, and the composition setup. A Slint host should not depend on the Tauri shell as its runtime. Extracting a shell-independent runtime/session boundary is likely required. See [P-01 B1 investigation](P-01-B1-investigation-2026-10-27.md).

### Q-01 — Admin token persistence

- **Decision state:** Approved.
- **Decision:** Keep tokens in memory only; do not persist them to disk or an OS keyring.
- **Contract obligations:** tokens must not be exposed to Slint properties/UI state, logs, diagnostics, crash reports, or disk; define expiry, refresh, logout, revocation, and process-restart reauthentication behavior; add tests for all of these.

### Q-05 — Profile team-membership representation

- **Decision state:** Approved.
- **Decision:** Preserve the existing list/API contract (`Vec<String>` in the Rust DTO) and the existing semicolon-delimited editor behavior.
- **Constraints:** Do not invent a team picker or team catalog without a verified catalog and authorization contract. Test whitespace, empty and duplicate entries, semicolon-containing values, serialization round trips, and server validation/authorization.

### Q-14 — Theme and language preferences

- **Decision state:** Approved.
- **Decision:** Persist theme and language preferences across launches.
- **Remaining contract work:** define storage location, schema/versioning, defaults, corruption fallback, and tests.

### Q-16 / U-05 — ID digit display

- **Decision state:** Approved.
- **Decision:** Display Latin digits for IDs. This is display-only; canonical values, serialization, identifiers, and API data remain unchanged.
- **Remaining contract work:** UI formatting tests, including mixed RTL/LTR contexts.

### U-04 — Policy lifecycle and transitions

- **Decision state:** Approved, subject to implementation evidence and Worker/Rust parity tests.
- **Accepted model:** Policy lifecycle `Active -> Retired`, with Retired terminal. Policy versions move `Draft -> Published` and published versions are immutable; at most one pending draft. Evaluation and violation registration require an Active policy with a published version. An unknown rule key returns an explicit missing/null result, not a silently coerced false value. Mutations must use expected version/epoch checks; on conflict, reread and require fresh user intent. Do not blindly replay state-changing operations. Retry an ambiguous create only with the same idempotency key and payload when the endpoint explicitly supports idempotency.
- **Current evidence:** Rust policy aggregate rejects `EvaluatePolicy` and `RegisterViolation` on Retired policies. Worker command semantics require Active for both; existing Worker tests assert rejection. The Worker test's comments describing a Rust mismatch are stale and should be corrected without changing the behavior.
- **Remaining work:** parity tests for lifecycle, published-version requirement, missing rule keys, draft uniqueness, optimistic concurrency, and error mapping. Review exact endpoint behavior before changing production semantics.

## Gate 0b blockers — still open

These items are not closed by the decisions above:

1. **P-01:** complete B1 architecture evidence and approve the final boundary, state/session authority, typed interfaces, event behavior, failure/restart semantics, packaging, and exact implementation scope.
2. **Q-01:** implement and test the in-memory token contract and lifecycle behaviors.
3. **Q-14:** freeze persisted preference schema, defaults, fallback, and tests.
4. **Q-05:** implement contract-level validation and round-trip tests; confirm actual server validation behavior.
5. **Q-16/U-05:** verify display-only Latin-digit formatting without changing canonical data.
6. **U-01:** reproducible Windows/Linux table sorting/paging, multiline editor, Persian IME composition, and mixed RTL/LTR cursor/selection evidence.
7. **U-02:** Windows UI Automation and Linux AT-SPI/screen-reader evidence.
8. **U-03:** bundled font source/licensing, Latin/Persian glyph coverage, shaping samples, and per-OS render evidence.
9. **U-04:** complete Worker/Rust parity tests and resolve version/epoch/error behavior against actual command handlers.
10. **U-10:** reduced-motion source/fallback and per-OS evidence.
11. **U-12:** complete dark-theme tokens, WCAG AA contrast pairs, and automated report.
12. **C-01:** re-pin API contracts to current Worker routes/handlers and review; existing embedded baseline is stale.
13. **C-03:** review/version typed error mapping.
14. **C-09:** approve fixture schema and provenance.
15. **Governance:** identify integration coordinator; record exact baseline, accepted evidence, frozen contract versions, approved fallbacks, approver/date, and scoped authorization in the formal Gate 0b sign-off.

## Baseline and governance notes

- Main baseline inspected: `913a36a5606c0241a15104cebae2c915997ea02b`.
- The plan-referenced canonical decision log did not exist on this baseline; this file establishes the proposed canonical record in the expected `docs/migrations/slint/` area.
- The plan path `common/ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md` returned 404 on the current main branch. The supplied planning artifact remains the governing source for this work, but its in-repository canonical location must be reconciled.
- Existing Slint feasibility CI is evidence for a spike only; it is not proof of full production UI, Persian IME, accessibility, font shaping, reduced motion, or theme-contrast readiness.
- Do not start B-01 production Worker-client implementation until Gate 0b's required evidence and formal approval are complete.

## Gate 0b formal sign-off record

**Status:** Owner approval recorded; Gate 0b NOT passed. Blockers 1–14 above remain open, and the required fields below are incomplete.

| Field | Value |
|---|---|
| Owner approval (verbatim) | "Approved for full migration" |
| Approver | Project owner (fanoos.media@gmail.com) |
| Approval date | 2026-10-29 |
| Scope | Full migration (Admin and Desktop, Slint), per the BOUND plan |
| Exact baseline | origin/main `9ac3964` (PR #342 and #343 merged) |
| Integration coordinator | **OWNER TO PROVIDE** |
| Accepted evidence (blockers 1–14) | **OWNER TO PROVIDE** — none accepted yet |
| Frozen contract versions | **OWNER TO PROVIDE** |
| Approved fallbacks | **OWNER TO PROVIDE** |

**Effect:** Tauri/React remains the production default. No production change, B-01 implementation, or Worker deploy follows from this record alone.

## Owner decisions recorded 2026-10-29

- **P-01 (desktop boundary):** Owner approved the boundary. Reference: [P-01 B1 investigation](P-01-B1-investigation-2026-10-27.md). The boundary text is not yet committed as its own file; it must be added before Gate 0b evidence review.
- **Q-14 (preference schema):** Owner approved the schema. The schema itself must be committed (fields, defaults, fallback) before it can be frozen.
- **C-09 (fixture schema):** Owner approved the fixture schema. Provenance must be committed alongside it.
- **C-03 (typed error mapping):** Owner approved the mapping. Reference the committed mapping file when it exists.

**Gate 0b status:** still OPEN. Approvals here do not close blockers 1–14 and do not pass the gate.

**Open:**

## Gate 0b coordination and font (2026-10-29)

- **Bundled font (U-03):** Vazirmatn, SIL Open Font License 1.1. Owner confirmed the font and its license.
- **Integration coordinator (blocker 15):** Claude (AI assistant), named by the owner. Coordinates evidence collection and keeps this record current. The owner remains the approver of record for Gate 0b sign-off.

## U-04 error codes (2026-10-31)

- **Decision:** Policy precondition failures use the specific codes `DRAFT_ALREADY_PENDING`, `NO_DRAFT_VERSION`, and `NO_PUBLISHED_VERSION` on the API. The Worker's generic `COMMAND_PRECONDITION_UNSUPPORTED` is not used for these cases.
- **Status:** Decided. Worker implementation pending.
- Source matrix: `docs/migrations/slint/u04-policy-parity.md`.
## C-09 fixture provenance (2026-10-31)

- **Recorded:** Inventory of fixtures with git provenance in `docs/production/fixture-provenance.md`.
- **OPEN:** The approved fixture schema is not identified in the repo. Owner to confirm which schema (candidate: `shared/diagnostics/diagnostic-event.schema.json`, version 1.0).
## C-01 API contract re-pin (2026-10-31)

- **Decision:** `docs/production/api-contract.md` re-pinned to main `98a2258`. Verified by the route-completeness test (42 passing).
- **Reason:** The contract's routes already matched the Worker. Only the baseline commit was stale.
- **Not changed:** Historical B-01 reports keep their original baseline. They record what was reviewed at that time, and rewriting them would misstate the history.

## Q-05 team names and semicolons (2026-10-31)

- **Decision:** Team names containing `;` are rejected at input. Team member lists keep the `;`-separated format.
- **Reason:** `;` is the separator in `team_ids` and the editor list. A name containing it would be split into two entries. Team IDs (`tm…`) never contain `;`, and no legitimate name needs it.
- **Decided by:** Coordinator, per the owner's standing instruction to decide minor matters and document them. Owner informed.

## Future priority: diagnostics collection (after migration, 2026-10-31)

- **Status:** Not started. Deliberately deferred until the Slint migration is complete.
- **Goal:** Store diagnostic events (`shared/diagnostics/diagnostic-event.schema.json`, v1.0) on Cloudflare so failures can be counted by `error_code` and component.
- **Current state:** Admin Shell login events go only to the browser console and a window event. Worker events are not collected.
- **Candidate approach (not decided):** Cloudflare-native logging. Volume is small and needs no computation. Options to evaluate: Workers Logs, Logpush, or a D1 table.
- **Owner:** To be assigned when the migration closes.

## U-10 motion preference fallback (2026-10-31)

- **Decision:** If the OS motion setting is unknown or unreadable, the app uses reduced motion.
- **Reason:** Reduced motion is the safer default for users who may need it. It is also the value `MotionPreference::resolve(None)` already returns in `crates/applications/client-composition/src/motion.rs`.
- **Decided by:** Coordinator, per the owner's standing instruction. Owner confirmed on 2026-10-31.
- **Still to do:** Per-OS readers and Slint wiring.

## Staff accounts on import (owner decision, 2026-11-01)

- Import creates an account for each staff row and assigns its staff ID. Single admin creation follows the same rule.
- Sign-in uses the Onyx ID. Each new account gets a system-generated one-time password, which must be changed at first login.
- This replaces the 2026-08-13 rule that import does not create accounts.
- **Open:** How the one-time password reaches the admin. Passwords must not be stored, logged, or shown in chat.

## Creation report with one-time passwords (owner decision, 2026-11-01)

- Each batch import and each single creation produces an export report for the admin.
- The report includes all staff fields and each new account's one-time password.
- The system stores only password hashes. Plain passwords are never stored or logged.
- **Open:** report format (CSV or Excel) and the report's exact column list.

## Creation report format (owner decision, 2026-11-01)

- The creation report is an Excel (.xlsx) file.
- **Open:** exact column list.

## Creation report columns (owner decision, 2026-11-01)

- Columns: the staff sheet fields, plus the assigned `onyx_id`, the one-time password, and the account status.
- Format: Excel (.xlsx).

## Postponed: staff account import and creation report (owner decision, 2026-11-01)

- **Decision:** Postponed until after the Slint migration. **Superseded (2026-11-01):** the owner later allowed this lane to run in parallel. See "Backend accounts: decisions".
- **Scope when resumed:** Batch import and single creation create accounts with Onyx ID sign-in, a one-time password, forced change at first login, and the Excel creation report. Rules are recorded in `docs/product/staff-and-team-rules.md`.
- **Reason:** The migration plan keeps the Worker and D1 as the identity authority and puts backend changes out of scope.
- **Open items to resolve when resumed:** Worker-side password hashing (PBKDF2 or a library for Argon2id) and the one-time password delivery in the report.

## Backend accounts lane: status (2026-11-01)

- **Status:** Current-state review, draft migration, draft report spec and pending tests are on branch `feat/backend-accounts`. No decision is recorded here.
- **Open for owner:** O-1 to O-6 in `docs/migrations/slint/backend-accounts-current-state.md`.
- **Conflict to confirm:** The entry "Postponed" above says the lane waits until after the migration. The handover says the owner allowed it to run in parallel on the same date.

## Backend accounts: decisions (owner approved "decide and document", 2026-11-01)

Decided by the coordinator under the owner's standing authority. Owner may override any item by a new entry.

- **O-1 Hashing:** Argon2id via the existing Worker library (`argon2-wasm-edge`). Reason: already in use, memory-hard, matches the Rust side.
- **O-2 Account store:** D1 is the account authority. Reason: the migration plan makes the Worker and D1 the identity authority. The Rust `UserStore` is not written.
- **O-3 Sign-in identifier:** The Onyx ID becomes the login identifier. The username and email stay accepted as aliases during transition. Reason: the owner requires sign-in with the Onyx ID.
- **O-4 Forced password change:** A `must_change_password` flag on the account. When set, `requireSession` allows only the password-change and logout routes; all others return `PASSWORD_CHANGE_REQUIRED` (409). The flag clears on a successful change. Reason: simplest enforcement that the Worker already applies centrally.
- **O-5 Blank `onyx_id` on import:** Every import row creates an account and gets a generated staff ID. A supplied `onyx_id` is ignored and reported in the row result. Reason: owner's instruction, 2026-11-01.
- **O-6 Existing import:** Extended. `POST /api/admin/profiles/import` accepts `.xlsx` as well as CSV and JSON, and creates accounts per row. Reason: one endpoint for the owner's import flow.
- **Email:** Account email is required. For a row without `contact_email`, the system uses a generated placeholder address in the form `<onyx_id>@accounts.invalid`, flagged in the report. Reason: account creation requires an email; placeholder keeps rows importable and is marked for follow-up.
- **Password minimums:** Unchanged (8 on create, 12 on reset). One-time passwords are generated to satisfy the 12-character minimum.
- **Postponed entry:** Superseded by the parallel-lane decision above.
- **Excel report:** Columns as in `backend-accounts-creation-report-spec.md`. Spreadsheet formula-injection protection applies to every text cell.

## Rust toolchain in local sandboxes (2026-11-01)

- **Repo pin:** `rust-toolchain.toml` pins 1.97.1. CI and release workflows use 1.97.1. Unchanged.
- **Sandbox limit:** the coordinator sandbox cannot download 1.97.1 (egress policy blocks static.rust-lang.org). Local runs use the installed stable toolchain via `RUSTUP_TOOLCHAIN=stable`.
- **Consequence:** results from local sandbox runs are labelled "stable 1.97.0". Re-run on CI or on a machine with 1.97.1 before relying on them.

## C-01 API contract re-pin (2026-11-01)

- **Decision:** `docs/production/api-contract.md` re-pinned to main `d330451`. Route-completeness test: 42 passing on that commit.
- **Reason:** The contract matches the current Worker source. Only the baseline commit was stale. This closes the C-01 part of Gate 0b blocker 12.

## Q-05 implementation: team name validator (2026-11-01)

- **Implemented:** `validate_team_name` in `crates/domains/profile-domain/src/value.rs`. Rejects `;` (`TEAM_NAME_CONTAINS_SEMICOLON`) and empty or whitespace-only names (`TEAM_NAME_EMPTY`). Trims surrounding whitespace.
- **Tests:** 3 unit tests; profile-domain suite 12 passing.
- **Not yet wired:** no route accepts team names as input today. The CSV/JSON/XLSX import splits `team_ids` on `;`, so it cannot produce a `;` inside a name. Wire the validator when a team write path exists.

## P-01 owner decision: B1 approved conditionally (2026-11-04)

- **Decision:** Owner approved B1 (separate native Slint desktop host sharing Rust crates in-process), conditionally.
- **Condition:** Track A first. Replace the test-only `StaticAuthorityProvider` in the production relay path, with fail-closed logged-out behaviour, refresh/expiry/revocation handling, and tests. Track B (shell-independent runtime boundary and Tauri-free dependency proof) starts only after Track A passes.
- **Not decided by this entry:** token-storage policy for desktop vs Admin, and relay-only fallback when LAN discovery fails. These remain open owner decisions (see `P-01-evidence-summary-2026-11-01.md`, section 5).
- **Gate 0b:** blocker 1 is partly closed by this approval. Gate 0b itself is still not passed.

## RustSec advisories: root-cause fix (2026-11-06)

- **Correction:** The earlier plan to upgrade Slint was wrong. Slint 1.18.1 is the latest published version. The failing advisories were not caused by Slint.
- **RUSTSEC-2026-0436 (high, 7.5):** `calamine` 0.37.0 panics or allocates without bound on malformed CFB/OLE2 input. ONYX parses staff spreadsheets uploaded by admins, so this is a real input path. **Fix:** upgrade `calamine` to 0.38.0 (workspace dependency). Parser tests pass unchanged; a regression test for malformed OLE2 input was added.
- **RUSTSEC-2026-0433 (high, 7.5):** `pulldown-cmark` 0.13.5 (pulled in by Slint's markdown path) has quadratic parsing of nested wikilinks. **Fix:** lock bump to 0.13.6, which is the patched version the advisory names. No code change.
- **bincode 2.0.1:** an "unmaintained" warning only, not a failure. Tracked for later; not changed here.

## U-10 Windows reduce-motion reader implemented (2026-11-07)

- **Implemented:** `read_windows_animations` in `spikes/slint/src/logic.rs` calls `SystemParametersInfoW` with `SPI_GETCLIENTAREAANIMATION` (the "Show animations in Windows" setting). Returns `None` on call failure, so the reduced-motion fallback applies (U-10 decision).
- **Compile and test evidence:** Linux tests pass (8 unit tests). The Win32 path is compiled and built only on the `windows-latest` runner in `slint-spike-artifacts.yml`. The Windows result is the evidence for this row; it is not manual proof.
- **Still manual:** the setting must be toggled on a real Windows machine to confirm the live value changes (spike-results Windows row).
- **CI fix:** `slint-spike-artifacts.yml` pointed at `spike/slint-feasibility`, which no longer exists, and called a `packaging/build-deb.sh` script that does not exist. It now targets `spikes/slint`, uses the real binary name, and runs on changes under `spikes/slint/`.

### U-10 Windows follow-up (2026-11-07)

- First Windows CI run failed (E0432): `windows-sys` 0.48 needs the `Win32_Foundation` feature for `SystemParametersInfoW`. Root cause: the feature was missing in `spikes/slint/Cargo.toml`. Fixed in b6a06e4. Linux does not compile the `cfg(windows)` block, so only Windows CI could catch it.
- Windows CI green on b6a06e4 (`Build and test (windows-latest)`).
- Still manual: confirm the Windows setting toggles the live value on a real machine.

### PR #409 merge order (2026-11-07)

- PR #409 was merged at 2026-11-06T22:31:50Z on head 3083e78, while its first commit (85adc7b) had a failing Windows job. I did not trigger this merge. The fix (b6a06e4) and docs commit (3083e78) were already on the branch, so `main` (8a44ab9) contains the fix.
- Verified on `main`: `Build and test (windows-latest)` and `Build and test (ubuntu-latest)` both completed successfully on 8a44ab9.
- Process note: merge only after every required check on the head commit is green.

## File-send route selection (owner decision, 2026-11-07)

- **Decision:** Before a file is sent, the app asks the user to choose the route:
  1. **Local:** BLE and LAN.
  2. **Internet:** cloud and internet.
- **If Internet is chosen:** send directly over the internet.
- **If Local is chosen:** go through the relay path, with P2P connections as described by the owner.
- **Effect on open items:** this makes the "relay-only fallback when LAN discovery fails" question moot for file sends. The fallback is no longer automatic; the user chooses the route.
- **Open detail (not decided):** what "P2P connections, etc." covers in the Local route, and whether the choice applies to every file send or only the first.

## Track A and Track B status (2026-11-07)

- **Track A (production relay auth):** implemented and merged (PR #407). `desktop-shell` uses `SessionBearerProvider` on both the logged-in and logged-out paths. Logged-out returns `NoCredentials` (fail closed). Unit tests in `session_authority.rs` (16) and `session.rs` (17) cover fail-closed, logout, and restore-rejected paths. Still pending: the two live relay ticket checks (need deployed Worker and granted account). The P-01 evidence summary dated 2026-11-01 is stale on this point.
- **Track B step 4, dependency proof (partial):** `cargo tree -p desktop-slint --locked -e normal` contains 0 Tauri-family crates (`tauri`, `wry`, `tao`, `webkit2gtk`) out of 1901 crates. This is evidence for the dependency proof only; it does not cover startup, shutdown, or data-directory coexistence.
- **Track B open work:** `desktop-slint` still has its own `session_service.rs` and `authority.rs`, duplicating `desktop-shell`'s `session_authority`. Consolidating to one session owner (step 3) is the next chunk. The subscription and sync-task lifecycle on login, logout, and restart (step 3) is not defined yet.

## Track B session owner: step 1 (2026-11-07)

- **Decision:** the session authority (login, refresh rotation, logout, bearer provider, storage record) moves out of `desktop-shell` into a new shell-independent crate, `crates/applications/desktop-session`. Owner decision given to proceed. The crate names no Tauri, UI, or keyring type.
- **Moved, unchanged logic:** `session.rs`, `session_authority.rs`, and the `SecureStorage` port (`secure_storage.rs`). The keyring adapter stays in `desktop-shell` (platform code).
- **Evidence:** `desktop-session` tests: 34 passing. `cargo clippy -D warnings` clean for both crates. `desktop-shell` compiles.
- **Known environment failure, not caused by this change:** two `keyring_adapter` tests fail in this sandbox ("No default store has been set"). They fail the same way on `main`.
- **Not done yet (next step):** `desktop-slint` still runs its own in-memory `session_service.rs` and `authority.rs`. Switching it to `desktop-session` is step 2 and is a behaviour change (it would adopt the keyring-backed desktop token policy). It needs its own decision entry.

## Track B session owner: step 2, desktop-slint switched (2026-11-07)

- **Decision (minor, documented):** `desktop-slint` uses the shared `desktop-session` crate and removes its own `session_service.rs` and `authority.rs`. This is the one session owner the B1 condition requires.
- **Behaviour change:** the refresh token is now stored in the OS keyring (desktop token policy, `desktop-token-storage-policy.md`), where `desktop-slint` previously kept it in memory only. The app also restores a stored session at startup and starts the outbox for that organization. The access token stays in memory.
- **Keyring adapter:** moved into `desktop-session` behind a `keyring` feature. `desktop-shell` and `desktop-slint` both enable it. `desktop-shell` behaviour is unchanged.
- **Tests:** the four `authority.rs` tests and the `session_service.rs` tests are removed with their code. The same fail-closed, redaction, and logout behaviour is covered by `desktop-session` tests (34 total).
- **Evidence:** `cargo check` passes for `desktop-slint` and `desktop-shell`. `clippy -D warnings` is clean for `desktop-session` (with keyring), `desktop-slint`, and `desktop-shell`. The two keyring-adapter tests fail in this sandbox (no default credential store), as on `main`.
- **Not verified:** a real keyring round trip on Windows, macOS, or Linux desktop. Needs a device test.
- **Stacked:** this branch is based on PR #413. Merge #413 first.

## Track B steps 3 and 5: lifecycle and coexistence (2026-11-07)

- **Step 3, lifecycle (decided, minor):** `desktop-slint` has no event subscriptions. Its only lifecycle is the sync task (outbox):
  - Sign-in builds one `AppState` and starts the sync agent. `start_outbox` stops any previous task first.
  - Sign-out stops the sync task, then cancels in-flight relay connections via the shared cancellation token.
  - Startup restores a stored session and starts the same sync task.
  - Event subscriptions exist only in `desktop-shell` (Tauri `subscribe_events`). That path is out of Slint scope, and its existing gap stays recorded for the cutover gate.
- **Step 5, coexistence (defect found and fixed):** both hosts stored secrets under keyring service `com.onyx.platform` with the same keys. Installing both would make one overwrite the other's session. `desktop-slint` now uses service `com.onyx.platform.slint`. `desktop-shell` keeps `com.onyx.platform`. Data folders already differ (`onyx-slint` vs `com.onyx.platform`).
- **Still not done:** a device test that installs both hosts and confirms separate sessions. Startup and shutdown tests for `desktop-slint` need a runnable keyring and database, which this sandbox does not have.
- **Evidence:** `clippy -D warnings` is clean for `desktop-session` (keyring feature), `desktop-slint`, and `desktop-shell`. `desktop-session` tests: 34 pass. The two keyring-adapter tests still fail here (no default store).

## Keyring adapter: hermetic tests (fix for the two failing keyring tests, 2026-11-07)

- **Root cause:** the keyring tests depended on the machine's OS credential store. This sandbox and CI have none unlocked, so two tests failed with "No default store". The `keyring` crate's own store initialisation cannot be replaced by a test store, so the tests could not be fixed by changing only the test.
- **Fix:** the adapter takes an injected `CredentialStore` (`keyring-core`). `for_service` / `new` use the platform default (returning `Result`). `with_store` takes any store.
- **Tests:** round-trip, unknown-key, not-found, and service-isolation tests run against the in-memory mock store, one store per test. 38 pass. The real OS-store round trip is an ignored device test (`cargo test -p desktop-session --features keyring -- --ignored`).
- **Caller change:** `KeyringSecureStorage::new()` and `for_service()` now return `Result`. Callers in `desktop-shell` and `desktop-slint` map the error.
- **Dependency:** `keyring-core` is an optional dependency behind the `keyring` feature.
- **Not verified:** the device test on Windows, macOS, and Linux desktops (needs a real unlocked store).

## desktop-slint lifecycle tests (Track B step 4, 2026-11-08)

- **Change:** `SlintComposition::open` now delegates to `open_with(OpenOptions { data_dir, storage, api_origin })`. Production behaviour is unchanged: the same data folder, the `com.onyx.platform.slint` keyring service, and the production origin. Tests inject a temporary folder, an in-memory store, and an unreachable origin (`http://127.0.0.1:9`).
- **Tests (3, passing):**
  - Fresh start is signed out. Restart over the same folder keeps the replica identity and migrations are idempotent.
  - An offline restart does not sign the user in, and keeps the stored session record for the next launch (a network failure is not a verdict; matches `RefreshError::Unavailable` handling).
  - Logout with no session is idempotent.
- **Evidence:** `cargo test -p desktop-slint` passes. `clippy -D warnings` and `fmt --check` are clean.
- **Not covered:** a real successful login and refresh (needs a deployed Worker and a test account), and the two-host coexistence on a device.

## desktop-slint lifecycle tests (Track B step 4, 2026-11-08)

- **Change:** `SlintComposition::open` now delegates to `open_with(OpenOptions { data_dir, storage, api_origin })`. Production behaviour is unchanged: the same data folder, the `com.onyx.platform.slint` keyring service, and the production origin. Tests inject a temporary folder, an in-memory store, and an unreachable origin (`http://127.0.0.1:9`).
- **Tests (3, passing):**
  - Fresh start is signed out. Restart over the same folder keeps the replica identity, and migrations are idempotent.
  - An offline restart does not sign the user in, and keeps the stored session record for the next launch. A network failure is not a verdict (matches `RefreshError::Unavailable`).
  - Logout with no session is idempotent.
- **Evidence:** `cargo test -p desktop-slint` passes. `clippy -D warnings` and `fmt --check` are clean.
- **Not covered:** a real successful login and refresh (needs a deployed Worker and a test account), and two-host coexistence on a device.

## Ready-to-build items: status (2026-11-08)

- **Q-16 / U-05 (ID digit display): done.** `crates/bins/admin-shell/ui/src/utils/displayDigits.ts` converts Persian and Arabic-Indic digits to Latin for display only. `IdText` wraps the result in an LTR isolate for mixed RTL/LTR text. The stored value is never changed. 8 tests pass (`tests/displayDigits.test.ts`). The helper is not yet used by any screen, and it is not shared with the desktop UI.
- **File-transfer route placeholders: done (desktop).** `TransferRoutes` on the Files page shows Internet as enabled with the 100 MB limit, and LAN and the emergency BLE/Wi-Fi Direct module as disabled.
- **Settings notification placeholders: done (desktop).** Email and SMS are disabled options under "Notification channels", marked as future modules. Push is not part of this placeholder.
- **i18n:** new keys added in `shared/i18n/en.json` and `fa.json` (flat keys, to pass the schema). Dictionaries regenerated. The Persian strings need review by a Persian speaker.
- **Not done, needs owner input:**
  - **Q-14 (theme and language preferences):** the owner approved the schema, but it is not in the repo. Fields, defaults, and fallback must be provided before they can be implemented.
  - **C-09 (fixture schema):** the candidate is `shared/diagnostics/diagnostic-event.schema.json` (v1.0). The owner has not confirmed it, so no provenance commit was made.
  - **Web UI file route:** web-ui has no Files page. Adding one (Internet-only, LAN disabled) is new screen scope and needs a decision.

## CI: web-ui and mobile-pwa checks removed (2026-11-09)

- **Decision (owner):** remove the `web` and `mobile-pwa` jobs from every CI check. Web UI is postponed (`docs/product/web-ui-postponed.md`), and these jobs cost significant CI time.
- **Changes:**
  - `ci.yml`: deleted the `web` and `mobile-pwa` jobs, and their entries in `merge-gate` (`needs`, env, and result checks).
  - `security.yml`: removed `web-ui` and `mobile-pwa` from the frontend-audit matrix and from the lockfile presence checks.
- **Kept on purpose:** the `i18n` job still runs `sync-i18n.mjs --audit-scope=web-ui/src/pages/Dashboard`. It checks shared catalogues, not the web app, and it is cheap. The owner can remove it too if wanted.
- **Not changed:** the code and `dependabot.yml` entries for web-ui and mobile-pwa. Dependabot PRs for those folders will open but will not run these checks.
- **Branch protection:** the `main` branch has no protection rules, so no required checks had to be removed.
- **To restore:** re-add the jobs from git history (commit that removes them) when web UI resumes.

## Open items reconciled against the log (2026-11-09)

Recorded from the log entries above. Each item is marked by what the log actually shows. Anything marked "not recorded" needs the owner to confirm.

| Item | Status in the log | What is missing |
|---|---|---|
| P-01 desktop boundary | Approved conditionally (2026-10-29, 2026-11-04) | Boundary text not committed as its own file |
| Q-14 preference schema | Approved (2026-10-29) | Schema content (fields, defaults, fallback) not committed |
| C-09 fixture schema | Approved (2026-10-29). The 2026-10-31 provenance section still says "OPEN" | Which schema file is approved (candidate `shared/diagnostics/diagnostic-event.schema.json` v1.0) and its provenance commit |
| C-03 typed error mapping | Approved (2026-10-29) | Committed mapping file |
| U-03 font | Vazirmatn (OFL 1.1) confirmed (2026-10-29) | Per-OS render evidence |
| U-10 reduce-motion fallback | Confirmed (2026-10-31) | Windows toggle check on a device |
| File-send route | Decided (2026-11-07): Local or Internet, chosen by the user before each send | Whether the choice applies to every send or only the first; what "P2P" covers in Local |
| Token storage policy (desktop vs Admin) | Open in P-01 evidence summary (section 5) | Owner decision; the Track A relay work does not record one |
| Relay-only fallback when LAN discovery fails | Moot for file sends (see route decision) | Whether it still applies to other flows |
| Backend accounts O-1 to O-6 | O-1 to O-6 decided by the coordinator (2026-11-01); owner may override | Owner override or confirmation; the "Postponed" entry conflicts with the parallel-lane decision and should be confirmed |
| Persian review | Not recorded | Persian-speaker review of new `fa.json` strings |
| Device and live checks | Not recorded as done | Keyring on Windows/macOS/Linux, two-app separation, U-01, U-02, U-03, live relay checks |
| Gate 0b | Not passed. Blockers 1 to 14 open | Evidence per blocker and formal sign-off |

**Correction:** the 2026-11-08 "ready-to-build" note said C-09 was not confirmed. That was wrong. The owner approved it on 2026-10-29. What is still missing is the committed provenance.


## Audit reconciliation addendum (2026-11-10)

This addendum corrects current-status interpretation without rewriting the dated history above.

### File route selection cadence — owner clarification

The 2026-11-07 owner decision requires the user to choose **Local or Internet before each file is sent**. The owner explicitly confirmed this per-file scope in the 2026-11-10 documentation-audit instruction. The earlier open question asking whether the choice applies to every file or only the first is therefore **resolved**. Do not ask the owner to decide this again.

The separate question of what the Local route actually transports remains unresolved. The decision-log wording describes Local as BLE + LAN using relay/P2P; `docs/product/file-transfer.md` describes routine LAN as direct transfer and BLE/Wi-Fi Direct as a deferred emergency module. Preserve this conflict until the owner/technical authority supplies a reconciled Local transport contract. The per-file selection decision does not settle that transport question.

### Desktop/Admin session policy status

The owner-approved high-level distinction is already recorded in Contract Freeze v1 (2026-10-28): Desktop session persists across restarts; Admin is memory-only (Q-01). The detailed Desktop refresh-token-only keyring rules were recorded separately by the coordinator under the owner's standing authority in `desktop-token-storage-policy.md` (2026-11-04). The 2026-11-01 P-01 evidence summary's request to confirm the distinction is stale. The delegated attribution for the detailed rules remains unchanged.

### Backend O-1–O-6 status

O-1 through O-6 were decided by the coordinator under the owner's standing “decide and document” instruction on 2026-11-01. They are recorded delegated decisions, not six unanswered owner questions and not direct verbatim owner approvals. The older “not decided” labels in `backend-accounts-current-state.md` and `backend-accounts-handover.md` are historical snapshots and must not be used as current decision status. The owner retains the ability to override an item with a new decision entry.

### Current status versus historical evidence

- Track A is recorded as implemented and merged in PR #407; live relay-ticket checks remain outstanding.
- Track B has progressed through shared `desktop-session`, Tauri-free normal dependency proof and Slint lifecycle tests. Real OS keyring device tests and two-host coexistence remain unverified.
- The P-01 evidence summary dated 2026-11-01 is a historical snapshot. Its “Track A not started” and token-policy questions are superseded by later entries; retain its original findings as historical evidence.
- Gate 0b remains OPEN/BLOCKED. None of these corrections passes the gate or authorizes B-01 production implementation.
## Desktop Slint TEST BUILD workflow (issue #445, 2026-11-11)

- **Owner decision:** the test build targets the production Worker origin (`https://onyx-framework.soheil-mozaffari.workers.dev`), the same origin the current desktop-shell uses.
- **Consequence recorded for the owner:** once signed in, the test build can sync and read production data through the same endpoints as the Tauri app. Production writes still require explicit owner approval per the governance rules.
- **Changes:**
  - `crates/bins/desktop-slint/src/composition.rs`: `ONYX_API_ORIGIN` can be set at build time. Unset builds keep the production default.
  - `crates/bins/desktop-slint/ui/*.slint` and `main.rs`: the window title gets a `build-label` suffix from `ONYX_TEST_BUILD_LABEL`, so test builds show "TEST BUILD / NOT FOR PRODUCTION".
  - `scripts/build-desktop-slint-test-package.sh`: builds `onyx-desktop-slint-test` .deb with runtime dependencies from `dpkg-shlibdeps` plus the libraries winit, Slint and the GL stack load at runtime (`dlopen`), which `dpkg-shlibdeps` cannot detect.
  - `.github/workflows/desktop-slint-test-build.yml`: manual only, separate from CI and release. Builds in `debian:trixie`, uploads an Actions artifact with `SHA256SUMS`, `BUILD-INFO.txt` and `INSTALL.md`. A second job installs the package in a clean Debian 13 container, launches it under Xvfb, stops it with SIGTERM, and uninstalls it.
- **Not included:** Windows and macOS packages, production release, and any change to the Tauri default.
- **Evidence status:** the release build and package build succeed locally on Ubuntu 24.04 (not Debian 13). The Debian 13 install, launch, exit and uninstall checks run only in the workflow's `verify` job and are not yet recorded.

## Desktop Slint TEST BUILD: first passing run (issue #445, 2026-11-12)

- **Run:** `desktop-slint-test-build.yml`, run 43194818545, on `main`. Build and clean Debian 13 verify both passed.
- **Verified in CI (Debian 13 x86_64 container):** SHA-256 check, `apt install`, launch under Xvfb for 15 s, SIGTERM exit, `apt remove`, and confirmation that the package and binary are gone.
- **Artifact:** `onyx-desktop-slint-TEST-BUILD-debian13-amd64-<sha>` in that run. Contains the `.deb`, `SHA256SUMS`, `BUILD-INFO.txt` (commit, API origin, toolchain) and `INSTALL.md`.
- **API origin compiled in:** production Worker, as the owner chose. Signed-in use can read and sync production data.
- **Findings from the failing runs, fixed:**
  1. The Debian container's default shell is `dash`. Steps now run with bash.
  2. The container rejected the workspace's git ownership. The build now reads `GITHUB_SHA`.
  3. The app exits at startup without a Secret Service (D-Bus keyring). The app behavior is unchanged. The verify job now provides a D-Bus session and unlocked keyring, as CI does for tests. **Open question for the owner:** whether a machine without a keyring should refuse to start, as now, or run with a warning. This is a product decision. Current behavior is kept.
- **Not covered by this evidence:** interactive sign-in, OS-keyring save and restore on a real desktop, Persian IME, screen readers, Windows and macOS (not in scope for this milestone).
- **PRs:** #446 (workflow and code), #448, #449, #450 (CI fixes), all merged.

## All-Father username and email now come from secrets (2026-11-13)

- **Approved by owner:** Phase 1 (PR #452, merged) and Phase 2 (Worker deploy, plus the provisioning run that renames the account).
- **Worker deploy:** the push-triggered deploy of `7536855` succeeded at 12:27 UTC, and a manual dispatch succeeded at 12:40 UTC.
- **Provisioning:** run 43429364503 (production) succeeded. It set the username, email and password on the canonical row and verified the stored hash. The username is in the workflow's secret and is not recorded here.
- **Earlier failed run:** run 43428241158 stopped before any write. The requested username or email already belonged to another account. Clearing `ONYX_ALLFATHER_EMAIL` and re-running fixed it.
- **Reserved identity:** the Worker checks the account ID and ALL_FATHER role, not a username. An ordinary account that once used the old name gets no All-Father authority.
- **Still to confirm by the owner:** sign-in with the new username works, and the old name is refused.

## All-Father cross-organization scope (2026-11-14)

- **Decision (owner):** All-Father has cross-organization access. Below the organization-admin level, All-Father is read-only.
- **Scope of write authority, unchanged:** organization create, rename, activate and deactivate, and org-Admin create and reactivate, through the existing `/api/allfather/*` routes.
- **Not yet decided:** audit-trail requirements (reads logging, retention, storing old and new values), and the approval step before any Worker deploy.
- **Status:** Worker read routes for cross-organization views are not built. No Worker change is deployed.

## Audit scope for reads (2026-11-14)

- **Decision (owner):** log exports and sensitive reads for now. Logging can be widened or narrowed later.
- **Still open:** retention period, whether changes store old and new values or only field names, and approval of the Worker change before deploy.

## Audit decisions, update (2026-11-14)

- **Reads and views:** not logged.
- **Searches:** logged, all of them.
- **Retention:** kept forever. Only All-Father can remove audit records.
- **Changes:** recorded with before and after values.
- **Still open:** whether deleting an audit record is itself recorded, and approval of the Worker change before deploy.

## Audit deletion (2026-11-14)

- **Decision (owner):** deleting an audit record is itself recorded, with full details.
- **Still open:** approval of the Worker change before deploy.

## Session record: 2026-11-14 (decisions and changes)

### Decisions (owner)
- **All-Father scope:** cross-organization access. Below the organization-admin level, the view is read-only. Write rights stay with the existing organization and org-Admin routes.
- **Audit trail:** logins, logouts, failed logins for known accounts, searches, exports and imports are recorded. Reads and views are not recorded. Records are kept forever. Only All-Father can read or delete them. A deletion is itself recorded, with a snapshot of the deleted row. Changes are recorded with before and after values.
- **Staff login:** three fields: organization (ID or name), staff identifier (ID, username or email), password. The organization determines the server. The mapping lives in the Worker (`organizations.server_url`, NULL = this server) and is maintained by All-Father.
- **Worker development:** approved. **Deploy:** not approved.
- **Admin Slint:** feasibility build, not production. Phase 1 sign-in keeps tokens in memory only (Q-01). Test-build packaging for Admin was dropped at owner request.

### Changes (by branch)
- `feat/admin-slint-phase1`: Admin Slint sign-in, memory-only tokens, signed-in view, sign-out, navigation shell (Users, Settings, Profiles, Organizations for All-Father), Users list wired to `GET /api/admin/users`. Generated Slint catalog from `shared/i18n` via `scripts/sync-i18n.mjs`.
- `feat/allfather-audit-worker`: audit writes for login, logout, failed login, search, profile export and import. All-Father routes: `GET /api/allfather/audit`, `DELETE /api/allfather/audit/:id`, `GET /api/allfather/users` (read-only, cross-organization).
- `feat/staff-org-login`: migration `0011_organization_server_url.sql`. Login accepts an optional `organization`. `GET /api/organizations/lookup` (public). `PUT /api/allfather/organizations/:id/server` (All-Father, audited with before and after).

### Verification
- Worker: 260 tests pass, 1 todo. Admin Slint: 9 unit tests pass, clippy clean, app starts under a virtual display.

### Open
- Worker deploy approval.
- Staff desktop app: third login field and per-server session (not started).
- Before and after values for all other change routes (only the server-URL route has them).
- Failed logins for unknown accounts are not recorded (no organization to attribute).
- Route-level tests for the new audit and All-Father endpoints.
- Admin Slint: page-by-page data wiring beyond Users; Gate 0b still blocks production modules.

## Decisions recorded 2026-11-15

Owner-approved wording:

- Policy evaluation labels: Evaluation result / نمایش نتیجه ارزیابی; Policy version / نسخه سیاست; Rule not found / قانون یافت نشد; No value defined / مقداری تعریف نشده است. The result is shown as the Worker returns it, with the evaluated policy version beside it. A missing rule or null value is never shown as false.
- Concurrency error codes (stable identifiers, not translated): LIFECYCLE_EPOCH_REQUIRED (missing lifecycle epoch), AUTHORITY_EPOCH_REQUIRED (missing authority epoch), EPOCH_MISMATCH (record changed; refresh before continuing), VERSION_CONFLICT (object version conflict). The UI maps these codes to text; it does not infer causes from error text. The Worker must return these codes; that change is not yet implemented.

Owner-approved 2026-11-15:

- Farsi: "Staff ID, username or email" = شناسه کارمند، نام کاربری یا ایمیل (applied to fa.json on this branch). "Apply legal hold" = اعمال دستور منع تغییر (to be applied on the legal-holds branch, where that key exists).
- All-Father policy scope: All-Father can perform explicitly authorized global administration, and manage organizations and organization administrators through dedicated privileged endpoints. Ordinary staff and organization-admin operations stay under their normal authorization rules. All-Father must not bypass tenant isolation on generic queries or commands. Unknown and unauthorized actions stay denied. All privileged actions are auditable.

Implementation requirement (already decided earlier): ONYX ID is the primary login identifier; username and email remain aliases; the Worker login must accept all three and enforce a password change when must_change_password is set.

## Admin Slint parity matrix written (2026-11-23)

Stage S6 work item R-24 delivered the control-by-control parity matrix:
`docs/migrations/slint/admin-parity-matrix.md`, covering AD-01…AD-07 against the Tauri admin
baseline and the Slint admin host, with per-control status `present` / `fixed` / `omitted` /
`blocked`.

### Changes
- New deliverable: `docs/migrations/slint/admin-parity-matrix.md` (source-to-source audit of the
  forensic interactive-element register AD-I-001 … AD-I-061 mapped onto the Slint host).
- Fixes landed with the S5 completion branch that the audit confirmed and that close parity gaps:
  Slint page navigation now calls `select-page` for Settings/Profiles/Organizations, structured
  evaluation display, legal-hold list/retry/release reason, policy-create retry key retention.

### Verification
- Source-to-source only. No runtime parity claim is made without a deployed Worker and a GUI run
  (R-30 / R-10), per the acceptance rules of the stage.

### Open
- R-25 follow-up fixes (client-side disable / busy bindings) and R-28 (Latin-digit helper sharing)
  remain open; R-26 enhancements stay owner-approvable. Gate 0b evidence package (R-60) still pending.

## R-25 fixes and R-26 determination (2026-11-23)

### Changes
- R-25: implemented all feasible client-side validation / busy bindings in `admin-slint`:
  create-user gating, policy create/publish/retire/create-version/evaluate gating,
  legal-hold apply/release gating, organization create/rename/toggle/admin gating.
- R-26: recorded a source-level determination in `docs/migrations/slint/admin-parity-matrix.md`.
  Neither the Tauri nor the Slint Users screen has search/sort/paging; brief B-07 makes these
  owner-approvable enhancements, not parity requirements, and spike U-01 lacks Windows/IME/bidi
  evidence. Status `blocked (reason)`; no code added.

### Verification
- GitHub Actions is the verification path for the R-25 code change (per owner instruction); no
  local build/test run is claimed for this commit. The R-26 determination is source evidence only.

## R-28 — shared Latin-digit helper applied to Slint Admin (2026-11-23)

- `admin-slint` now depends on `client-composition` and delegates through
  `crates/bins/admin-slint/src/id_display.rs::display_id` to the shared
  `client_composition::id_display::latin_digits` helper (four new unit tests).
- The helper is applied to the read-only legal-hold ID display (`HoldItem.display-id`); the
  canonical `HoldItem.id` remains separate for callbacks, preserving the display-only rule.
- Editable ID inputs are deliberately left canonical because their values can be sent to the
  Worker. `desktop-slint` already depends on `client-composition`, so both Slint hosts share the
  implementation; no Desktop UI change was required (it renders no identifiers).
- The TypeScript helper (8 tests) used by the Tauri admin UI is unchanged.
- Verification: GitHub Actions (admin-slint workflow), per owner instruction.


## Admin Slint completion A implemented (2026-11-23)

Work items R-20 to R-23 from `ONYX_Remaining_Work_Technical_Source.md` were implemented on the Admin Slint host (`crates/bins/admin-slint`).

### Changes
- `UsersError::Conflict(ConcurrencyCode)`: the Worker's error body is now inspected and mapped by its stable code. `error.code` is used for the command envelope; the plain `error` string is accepted for the other shapes. New `ConcurrencyCode` variants follow the owner decisions of 2026-11-15 (D-03). Policy and legal-hold failures now show the text of the mapped code (new `settings.concurrency*` keys); generic calls keep the existing `status.failed`.
- Policy detail: a missing row and a row without concurrency values are now distinct (`PolicyDetail::{Found, NotFound, MissingConcurrency}`). A projection without epochs no longer reads as "not found", and a stale selection is dropped instead of receiving commands.
- Evaluation: `policy::evaluation_view` builds a one-line summary (value plus evaluated version) and, for object/array results, a pretty-printed detail. Missing rule / no value are never shown as false. The Settings page gained a show/hide detail toggle.
- Pending rules: drafts are cleared when the selected policy changes, render in a pending list with a per-rule remove callback, and `parse_rule_value` / `rule_value_text` are unit tested.
- Legal holds: added the `legal_hold.list` query view, legal-hold apply now keeps its Idempotency-Key across retries of one action until success (changed inputs are a new action), and the release-reason input gates the release.

### New catalog keys
- `settings.concurrencyLifecycleEpochRequired`, `settings.concurrencyAuthorityEpochRequired`, `settings.concurrencyEpochMismatch`, `settings.concurrencyVersionConflict` (English proposals from D-03; owner wording pending approval).
- `settings.removeRule`, `common.showDetails`, `common.hideDetails`.

### Verification
- `cargo +1.97.1 fmt -p admin-slint -- --check`: clean.
- `cargo +1.97.1 clippy -p admin-slint --all-targets -- -D warnings`: clean.
- `cargo +1.97.1 test -p admin-slint`: 23 tests pass (was 9). New tests cover rule values, error-code parsing, concurrency mapping, evaluation view, hold parsing and apply retry keys.

### Open
- Persian review (D-01) for the new / English-placeholder labels; owner wording for the four concurrency messages (D-03); release-reason semantics (D-16); live click-through of every Admin Slint screen against a deployed Worker (R-30, blocked by R-10).

## S9 — Gate 0b evidence package assembled (2026-11-23)

### Artifacts (all PROPOSED — no approval implied)

`docs/migrations/slint/gate-0b/` now holds: C-01 route-by-route reconciliation (pin `d330451`,
Worker handler lines and five freeze gaps); C-03 typed error map (including the four stable
concurrency codes and their Slint text keys); C-09 fixture provenance (candidate schema, validator
gap); Q-14 preference schema (fields/defaults/fallback, BLOCKED by D-05); R-17 canonical org-admin
DTO options; the R-29 list of **23** FA keys whose values equal EN; and the R-62 BOUND-plan path
proposal.

### Master reconciliation

A dated amendment was appended to `MASTER-MIGRATION-RECORD.md` covering work since 2026-11-10
(branch merges, Worker login/registry/audit/concurrency work, S5/S6/S9). The audit date and all
blocker statuses in §5 are untouched. **No blocker was closed**: G0B-07 remains IN PROGRESS
(shared helper now used, but mixed RTL/LTR and Windows evidence missing); G0B-03/G0B-10/G0B-11/
G0B-12 remain open/pending because the drafts are not frozen or approved; G0B-01/06/09/13/14,
DEP-01 and all other entries are unchanged.

### Verification boundary

This stage is documentation plus the earlier S5/S6 code work. Verification of code is via GitHub
Actions (admin-slint workflow) per the owner's instruction; no local build/test result is claimed
here. No deploy, D1 migration, production data access or credential use occurred.

## S7 — Desktop Slint login/session parity (2026-11-25)

### Changes (R-40 / R-41)
- `crates/bins/desktop-slint/ui/main.slint`: three login fields in the Tauri order
  (Organization, Staff identifier, Password), a forced password-change pane, and busy/validation
  gating. `login-requested` now carries the organization; `change-password-requested` was added.
- `crates/bins/desktop-slint/src/composition.rs`: `SessionAuthority::with_api_factory` +
  `sign_in_at` with the server from `GET /api/organizations/lookup?identifier=`; null/empty
  `server_url` → cloud base, only `http(s)` accepted. Startup restore and outbox/relay endpoints
  now use the server recorded in the session instead of the build-time origin.
  `change_password` posts to `{session server}/api/auth/password` with the bearer token, maps the
  Worker codes (`CURRENT_PASSWORD_INCORRECT`, `WEAK_PASSWORD`/`INVALID_PASSWORD_CHANGE`,
  `PASSWORD_UNCHANGED`) to stable failures and signs out after success.
- `crates/bins/desktop-slint/src/main.rs`: styles restored sessions (including
  `must_change_password`) before showing the window, maps login/password failures to status text,
  and returns to the login pane after a successful change.

### Tests added
Pure tests for relay endpoint mapping, password-code mapping and registry response parsing, plus
axum mock-server tests for three-field login (organization sent, issuing server recorded),
unknown-organization rejection before login, and password change signing the session out.

### Verification boundary
GitHub Actions only (owner instruction); no local build/test was run. `StoredSession.must_change_password`
keeps `#[serde(default)]` so older keyring records still load. Secrets remain in Rust/keyring only —
no token or password is a Slint property. No deploy or live Worker run occurred.


## 2026-12-06 — current-main governance/source reconciliation (audit, not a new decision)

**Baseline:** `main` `562021f4d31e57bec8b6989234dcfb6865785da0`. This entry records repository evidence only. It creates no owner decision, does not elevate a proposal to APPROVED, and does not constitute Gate 0b sign-off.

### Source pins and corrections

- Worker source: `deploy/cloudflare/edge-gateway/src/index.ts`, blob `2199ca60b8129c05d552e8da8cde0bb6b7d2c0e2`.
- API contract: `docs/production/api-contract.md`, blob `b90566b5909373a7bbc9a7a9332f3a98a4bbd675`; its header still pins `d330451`. C-01 must be re-reviewed against the current Worker source before freezing.
- Error mapping: `docs/production/error-mapping.md`, blob `8e3464e165dcc27888ab6ad4d7e24a502ac3aabb`; its header cites source baseline `98a2258`. C-03 remains a proposal and needs current-source and localization review.
- Admin Slint auth: `crates/bins/admin-slint/src/auth.rs`, blob `f86285bd7da14eff9da7d6f92edbb6de561606dc`; memory-only tokens are consistent with Q-01. The inspected module implements sign-in but does not define the refresh lifecycle required for a complete C-07 contract.
- Desktop Slint composition: `crates/bins/desktop-slint/src/composition.rs`, blob `2022bf608459c596cb1c50ca2dad50adbda4c93f`; uses `KeyringSecureStorage` and shared `SessionAuthority`.
- Shared Desktop session: `crates/applications/desktop-session/src/session_authority.rs` blob `e38cbb0206ba5aec3dc96804296a7bb5ae8232ae`, and `session.rs` blob `e2027a552278276a486f8e2e5d96279ceab93fc9`; source documents refresh-token-only keyring persistence, access-token memory storage, restore/refresh and logout behavior. This is source evidence, not physical-device verification.
- The old path `crates/bins/desktop-slint/src/session_service.rs` referenced by Contract Freeze v1 is absent on this baseline. The old claims that Slint Desktop has no keyring persistence/restore are stale; see the dated amendment in Contract Freeze v1.

### Decisions and approvals not changed

- The 2026-10-29 “Approved for full migration” remains approval of migration direction, not Gate 0b.
- P-01 remains conditionally approved (Track A first; Track B after its conditions). Current source integration does not waive remaining live/device/coexistence evidence.
- Q-14 persistence direction is approved; D-05's exact schema/storage/default/fallback details remain unresolved.
- C-03 mapping direction and C-09 schema direction were approved, but their concrete, versioned artifacts and required evidence are not frozen/accepted.
- Q-05 and U-04 decisions remain recorded; their route-level and parity acceptance evidence remains outstanding.
- The project owner remains the Gate 0b approver of record. The formal sign-off's accepted-evidence list, frozen versions, approved fallbacks and scoped authorization are still incomplete.
- D-11/security disposition and D-14 actual Gate 0b sign-off timing/evidence are not established by this audit.

### Current CI snapshot

The latest checked main run [#2538](https://github.com/SMozaff/Onyx-Framework/actions/runs/47487845157) failed the RustSec advisory job and merge gate. Findings recorded were `calamine 0.38.0` / RUSTSEC-2026-0628 and `curve25519-dalek 4.1.3` / RUSTSEC-2026-0620. The historical G0B-13 license-policy failure is a separate item; no disposition is inferred.

**Status:** Gate 0b OPEN/BLOCKED. C-01/C-03/C-09/Q-14/R-17 remain PROPOSED or incomplete as their artifact headers state. No new decision or approval is recorded in this entry.


## Owner confirmation — Gate 0b decisions (2026-12-06)

**Authority:** Project owner, ONYX project conversation, 2026-12-06.

**Exact confirmation:** “All are approved by owner in Gate0b.”

**Recorded interpretation:** The owner confirms approval of the Gate 0b decisions. Do not ask the owner to repeat those approvals. This confirmation does not convert an unimplemented item into an implemented one, a source inspection into a runtime test, a proposal into a verified contract artifact, or a passing component workflow into a full migration acceptance. Preserve each technical evidence and implementation status separately.

**Repository baseline:** `3e0591498034f4ae83348924a3ffc4c9e4934bc9` (main, PR #532 merge).

**Current CI:** [run #47622889976](https://github.com/SMozaff/Onyx-Framework/actions/runs/47622889976) passed the workspace check/build/test, format, Clippy, i18n, native UI evidence, source-contract and other security subjobs; RustSec failed for `calamine 0.38.0` (RUSTSEC-2026-0628) and `curve25519-dalek 4.1.3` (RUSTSEC-2026-0620). The merge gate failed as a consequence. Do not suppress these findings to obtain a green result.

**Gate status:** owner decisions approved; technical Gate 0b closure and Contract Freeze v1 acceptance remain pending evidence reconciliation and explicit formal recording. No production cutover or Tauri removal is authorized by this entry.
**Recorded interpretation:** The owner confirms approval of all Gate 0b owner decisions. Do not ask the owner to repeat those approvals. This confirmation is an approval record only; it does not convert an unimplemented item into an implemented one, a source inspection into a runtime test, a proposal into a verified contract artifact, or a passing component workflow into full migration acceptance. Preserve each technical evidence and implementation status separately.

**Repository baseline:** `d4c2710eb4fbfc8344c525b69ec1c2a54f0705c9` (main, latest owner push on 2026-12-06).

**Gate status:** Owner decisions approved; technical Gate 0b closure and Contract Freeze v1 acceptance remain pending evidence reconciliation and explicit formal recording. No production cutover or Tauri removal is authorized by this entry.


## Owner-directed Gate 0b closure with open exceptions (2026-12-07)

- **Authority:** Project owner instruction in the ONYX project conversation.
- **Exact instruction:** “Close Gate0b as it is.”
- **Decision:** Close Gate 0b in its present state by owner direction, recording all unmet technical/evidence criteria as open exceptions rather than representing them as complete.
- **Implementation scope:** Bounded Slint migration implementation may proceed, including Desktop S10–S16, subject to the constraints in `GATE-0B-CLOSURE-2026-12-07.md`. Unresolved semantics must not be guessed.
- **Not approved by this decision:** technical pass, Contract Freeze v1, production deployment, D1 mutation, production cutover, Tauri removal or release.
- **Blocker handling:** No individual blocker is closed by this decision. Existing statuses and required closure evidence remain in force.
- **Baseline:** `a2fd0137c8744bfacf929f9ae7d48d8a5d79533a`.
- **Controlling record:** [Gate 0b owner-directed disposition](GATE-0B-CLOSURE-2026-12-07.md).


## S10 — Desktop Slint shell foundation started (2026-12-07)

**Source baseline:** `main` at `ceea9a27657d2fc00edc930200360fddffa6ced7` (includes merged PR #546 LAN discovery).

- Added `docs/migrations/slint/C-02-DESKTOP-ADAPTER-CONTRACT.md`, derived from the current Tauri `MainLayout`, Slint adapter, `AppState` command/query registries, event bus and sync-agent status type.
- Replaced the login-only Slint window with the S10 application shell structure: eight Tauri-source-confirmed destinations (Overview, Missions, Tasks, Approvals, Messaging, Files, Notifications, Settings), a responsive navigation drawer below 960 px, organization/user context and sync-status presentation.
- Startup now has an in-window initialization error and retry path. Session restoration still uses the shared `SessionAuthority`; no tokens are exposed to Slint.
- Added a five-second sync-status poll. Successful snapshots update online/pending/conflict presentation; transient adapter errors retain the last successful snapshot.
- Operational page implementations remain assigned to S11–S16. This shell does not claim those pages are complete. No new query types, command payloads, event schema, D-06/D-07/D-09 semantics or file-transfer Local routing were invented.
- LAN peer discovery is already integrated into the Desktop Slint composition by merged PR #546; this S10 shell change builds on that current-main state.
- **Verification:** not run in this work session, per the owner's instruction to build unfinished implementation before tests. Compile/runtime behavior and platform-specific responsive behavior remain unverified.
- **Authority boundary:** no deployment, D1 mutation, production cutover, Tauri removal or release is included.


## S11 — Desktop Dashboard and Settings implemented (2026-12-07)

**Source baseline:** current Tauri Desktop UI on main at the S11 implementation start.

- Dashboard source: crates/bins/desktop-shell/ui/src/pages/Dashboard.tsx.
- Settings source: crates/bins/desktop-shell/ui/src/pages/Settings.tsx.
- Shared shell sync source: crates/bins/desktop-shell/ui/src/components/Layout/MainLayout.tsx.
- Slint target: crates/bins/desktop-slint/ui/main.slint.

### Dashboard parity implemented

- Displays the three source-backed Dashboard values: pending outbox count, open conflict count, and sync connectivity.
- Values come from the S10 five-second get_sync_status adapter poll; no independent metric or invented query was added.
- Conflict count is visually emphasized when nonzero.
- Adds the three source-backed quick links: Missions, Tasks and Approvals. In the native shell these change the active destination.
- No mission/task/approval counts, recent activity, or other projections are fabricated; the current Desktop registry does not expose the required generic list projections in this slice.

### Settings parity implemented

- Account panel displays the current signed-in username and organization context.
- Displays the existing managed-cloud-service note.
- Log out invokes the existing host logout callback.
- Email and SMS remain explicitly unavailable future modules, matching the Tauri source's disabled controls.
- No theme/language preference controls are added: Q-14 persistence direction is approved, but D-05's exact schema, storage, defaults and corruption fallback remain unresolved.
- No mutable settings are exposed. Q-07 / D-06 (whether changing settings requires re-authentication) therefore remains unresolved and is not silently decided by this screen. The logout action is session termination, not a settings mutation.

### Boundaries

- No new command/query/event contract or backend endpoint was introduced.
- Other operational destinations remain placeholders for their assigned S12–S16 stages.
- This is source-level implementation only. Build, tests, runtime, accessibility and platform checks were not run, per the owner's standing instruction to build unfinished implementation before verification.
- No deployment, D1 mutation, production cutover, Tauri removal or release is included.



## S12 — Desktop Missions and Tasks implemented (2026-12-07)

**Source baseline:** Tauri Desktop Missions/Tasks pages and the shared Rust command/query registries on current main at the S12 implementation start.

### Source parity scope

- Missions source: crates/bins/desktop-shell/ui/src/pages/Missions.tsx.
- Tasks source: crates/bins/desktop-shell/ui/src/pages/Tasks.tsx.
- Interactive-element inventory: DS-I-010 through DS-I-023 in docs/audits/desktop-ui-ux-forensic-inventory/interactive-elements.csv.
- Screen structure: DS-05 and DS-06 in docs/audits/desktop-ui-ux-forensic-inventory/screen-structure.md.

### Implemented

- Mission create (name and optional multiline description), ID lookup, aggregate detail, status, description, version/lifecycle/authority epochs and refresh.
- Task create (title, optional multiline description and optional mission ID), ID lookup, aggregate detail, status, description, version/lifecycle/authority epochs and refresh.
- Mark Ready is available only when the loaded task status is Draft. The command carries the loaded expected version and the session-derived actor/device/organization context. The screen refreshes the task after a successful command.
- Newly created mission/task IDs are returned in the existing canonical 16-byte ObjectId JSON-array wire form and are loaded into their detail view.
- Rust owns typed query response decoding, ObjectId validation, command envelope construction and presentation mapping. Slint receives typed fields/callback values; it does not parse adapter JSON or construct command-envelope JSON.
- The existing DesktopCommandQueryAdapter remains the dispatch and tenant-isolation boundary. No domain handler is called directly from the UI.

### ID and query contract reconciliation

- The Tauri frontend's Id16 definition is number[] and documents Serde's ObjectId wire shape as a bare JSON array of 16 bytes, not a UUID string. S12 uses that canonical wire representation for editable lookup/parent IDs.
- Corrected the generic Slint query callback to parse that canonical JSON-array form into ObjectId in Rust. Corrected C-02 §3 accordingly; the prior UUID-string wording did not match the Tauri Id16/Serde contract.
- Q-16's display-only Latin-digit decision is not used to rewrite IDs. No hex/UUID display format or byte-order conversion is introduced. The separate 16-byte-ID open item remains an exception; this stage preserves the existing source wire contract.
- The current QueryRegistry supports GetMission/GetTask aggregate-by-ID only. It has no mission/task list, search, filter or paging projection. The Slint screens therefore implement lookup/detail and do not invent a collection query or fake list.

### Explicit boundaries

- Mission/task command payloads and actions mirror the current Tauri pages: CreateMission, CreateTask and MarkReady. No additional lifecycle actions were invented.
- Optional Task mission ID behavior matches the Tauri page: an omitted value uses a new random ObjectId; a supplied value must parse as the canonical 16-byte JSON array.
- No new query type, backend route, database schema, event schema or persistence behavior was added.
- Build, tests, runtime, accessibility and platform checks were not run, per the owner's standing instruction to complete implementation before verification.
- No deployment, D1 mutation, production cutover, Tauri removal or release is included.



## Owner-approved Desktop cutover decisions — 2026-12-08

The owner approved all five recommended defaults in `CUTOVER-DECISION-PROPOSALS-2026-12-08.md`:

- **D-07:** in-app notifications backed by `ListNotifications`, explicit refresh and `Acknowledge`; defer OS-native notifications.
- **FILE-LOCAL-01:** coordinator-managed transfers, native file dialogs, 100 MiB upload cap, explicit path selection and no direct peer-to-peer route.
- **D-09:** isolated client compositions/device IDs/SQLite stores; use local deterministic tests until a dedicated non-production Worker test environment exists. Production D1 is excluded.
- **D-08:** unsigned preview artifacts only; no stable Windows distribution until signing is available. Installer technology and channel naming remain unresolved.
- **S17:** no custom animation until an approved visual specification; unknown reduced-motion preference means reduced motion.

The owner also authorized removing the Tauri Admin and Desktop applications. PR #557 implements the Slint-only workspace transition and removes the legacy shell trees on its branch. This does not authorize production deployment, D1 mutation, DNS changes, user-data migration or a stable signed release.


## Documentation path reconciliation — 2026-12-10

The historical missing `common/` plan reference is now addressed by the checked-in [BOUND execution plan](bound-execution-plan.md). The plan is preserved and indexed; relocation does not freeze contracts or certify acceptance. See [current status](current-status.md).


## Owner decisions for remaining execution-register stages — 2026-12-15

**Authority:** Project owner, ONYX project conversation, 2026-12-15.

- **EX-06 / C-09:** Approved a dedicated API fixture schema at `shared/fixtures/api-fixture.schema.json`, version `urn:onyx:api-fixture:1.0` (`schema_version` `"1.0"`), for endpoint/error JSON fixtures. Historical SQL seeds and `shared/diagnostics/diagnostic-event.schema.json` remain separate; original fixture provenance anchor remains `c97501d`.
- **EX-07 / D-05 / Q-14:** Approved the proposed preference schema: per-app non-secret `preferences.json` in the app data directory outside auth/keyring, `schema_version: 1`, `language` `"en" | "fa"` default `"en"`, `theme` `"light" | "dark"` default `"light"`, loaded before first frame; missing/corrupt/unreadable/unknown values fall back to defaults without logout; applies to All-Father as well.
- **EX-07 / C-06:** Approved preparing remaining Persian catalog changes for owner review; owner is the named Persian reviewer and approval evidence is the recorded catalog diff and owner confirmation.
- **EX-08:** Approved minimal tenant-scoped read-only local collection queries `ListMissions`, `ListTasks`, `ListConversations`, and `ListMessages` over the existing local SQLite replica using existing aggregate fields and deterministic ordering, with list/select UX in Desktop Slint and no new backend route.
- **EX-09:** Approved implementing and verifying the isolated local two-client harness now; live dedicated non-production Worker and per-OS physical keyring checks remain pending owner-provided environment/manual evidence.
- **EX-10 / C-11:** Approved preview hardening only: keep clearly labelled unsigned preview artifacts, add rollback/upgrade/uninstall evidence scaffolding and docs, and leave installer/signing/stable channel/final release decisions explicitly pending owner-provided signing certificate and release approval.

These decisions authorize bounded implementation and documentation. They do not authorize production deployment, D1 mutation, DNS changes, user-data migration, a stable release, or Contract Freeze v1 acceptance. Formal acceptance still requires current hosted CI evidence and applicable manual/platform evidence.

## EX-04 final corrective-pass record — 2026-12-12

PR #575's corrective pass adds proactive idle relay cancellation, removes the synchronization monitor's busy-state dependency, and binds runtime retirement to authoritative session invalidation. A reusable event-loop publication boundary checks the originating generation inside the queued closure. Upload and download dialogs retain their originating composition and generation through authorization and filesystem finalization. Local evidence is recorded in the execution register: desktop-session 38 tests, relay cancellation 3 tests, relay contract 5 active tests, `cargo check -p desktop-slint`, and formatting all pass. Two deployed-Worker relay checks remain pending-manual, and hosted CI is the final merge gate.
