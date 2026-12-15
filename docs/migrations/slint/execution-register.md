# Slint contract reconciliation and execution register

**Document ID:** ONYX-MIG-SLINT-EXEC-01  
**Status:** Source reconciliation and recommended execution order; DRAFT, NOT FROZEN  
**Reviewed:** 2026-12-10  
**Source baseline:** [7b35c603f998](https://github.com/SMozaff/Onyx-Framework/commit/7b35c603f99890850600888bc4b4b65c2f28cc1d)

## Contents

- [1. Authority and scope](#1-authority-and-scope)
- [2. Contract register](#2-contract-register)
- [3. Confirmed defects and acceptance criteria](#3-confirmed-defects-and-acceptance-criteria)
- [4. Execution order](#4-execution-order)
- [5. Owner decisions required](#5-owner-decisions-required)
- [6. Verification and freeze gate](#6-verification-and-freeze-gate)

## 1. Authority and scope

Read [current status](current-status.md) for implementation progress and [decision log](decision-log.md) for approvals. Gate 0b is administratively closed with exceptions; Tauri removal separately authorized. No production deployment, D1 mutation, stable release or freeze is authorized. This register does not invent contracts or grant authority. The inspection is selective and source-level; no local builds or tests were run. Priority is a recommendation, not an owner ruling. P0 = blocks reliable core behavior or required CI; P1 = parity/acceptance; P2 = deferred or release-dependent.

## 2. Contract register

| ID | Source reconciliation | State / next evidence |
|---|---|---|
| C-01 | Worker dispatch blob `2199ca60b8129c05d552e8da8cde0bb6b7d2c0e2`; Admin staff create incompatibility below; org-admin GET requires organization_id and Slint supplies it | P0; route/DTO/auth/error/idempotency and tests per consumer; old API pin remains historical |
| C-02 | Desktop adapter executes commands/queries, subscribes by organization, exposes sync/files; Admin callbacks exist, but staff create defect and full view mapping remain | P0/P1; registry envelope and teardown tests, per-screen mapping |
| C-03 | Admin policy parses string and nested error code; four concurrency identifiers tested in source; generic UsersError collapses other failures; Worker also emits ROUTING/FEATURE_UNAVAILABLE; FA concurrency strings English | P0/P1; reconcile actual response variants, safe typed mapping and localized coverage |
| C-04 | Theme token specification exists; not accepted as complete contrast proof | P1; compare Admin/Desktop UI tokens and contrast |
| C-05 | Slint views exist; no per-OS accessibility/IME/component acceptance established | P1; keyboard, tables, text, focus, scaling and screen-reader matrix |
| C-06 / Q-14 | Admin EN/FA catalog and locale callback; Desktop missing equivalent localization; four inspected FA concurrency keys English | P1; approved preference schema, shared catalog, translation and RTL evidence |
| C-07 | Desktop shared authority rotates and restores; Admin no refresh or server logout; transient Desktop policy contradiction | P0; state-machine decision and lifecycle regression tests |
| C-08 | Desktop refresh-only OS keyring, stable namespace; Admin memory-only | P0/P1; real store/read/delete and unavailable-keyring notice, redaction and session isolation |
| C-09 | Historical SQL fixtures, diagnostic-event schema, translation schema exist; none established as approved endpoint fixture schema | P1; identify actual approved schema or approve a new dedicated API fixture envelope and validator; do not apply diagnostic schema to SQL/HTTP fixtures |
| C-10 | File coordinator, native dialogs, in-app notifications and local harness are approved; custom motion/native notifications/direct P2P deferred | P1; filesystem and platform tests, bounded download and cancellation review |
| C-11 | Unsigned Linux/Windows preview workflow; stable distribution prohibited pending signing and approval | P2 for stable promotion; P1 for preview evidence and packaging decisions |
| R-17 | Admin create checks status only; list parses separate row, GET includes required org ID; Worker create 201 lacks timestamps by design | P1; recommend preserve create and list as separate DTOs; owner approval and regression test |

Primary evidence: [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/deploy/cloudflare/edge-gateway/src/index.ts#L2230-L2307), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/desktop-slint/src/adapter.rs), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/policy.rs#L104-L145), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/shared/i18n/fa.json#L530-L533), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/i18n.rs), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/.github/workflows/slint-preview.yml). See [BOUND contract requirements](bound-execution-plan.md#31-contract-register) and [draft freeze](../../slint/CONTRACT_FREEZE_V1.md).

## 3. Confirmed defects and acceptance criteria

### 3.1 EX-01 — CI verifier path regression (P0)

[CI 48508741314](https://github.com/SMozaff/Onyx-Framework/actions/runs/48508741314) failed source-contracts and merge-gate. Job 149021234200 reports 11 R and 17 T8-D missing markers because verifier reads redirect docs/DECISIONS.md. All 28 markers are present in the canonical ledger. Update only the required path and read path in verifier; retain every assertion and report path. All listed security jobs, check, i18n and native-ui-evidence passed in that run. Acceptance: fresh CI source-contracts and merge-gate green, no rule weakened.

### 3.2 EX-02 — Staff creation contract (P0)

Admin `CreateUserBody` sends username/email/password/class to POST /api/admin/users and discards success body. Worker rejects username/password, requires staff sheet fields and returns XLSX containing one-time password. Evidence: [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/users.rs#L30-L117), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/deploy/cloudflare/edge-gateway/src/index.ts#L804-L840), [staff rules](../../product/staff-and-team-rules.md). Adapt existing Admin form to canonical fields and generated credentials; reuse approved secure report handling patterns from profiles import. Never log/report passwords outside the authorized creation workbook. Acceptance: valid request yields 201 XLSX with correct MIME and generated ID; invalid/unauthorized input rejected; explicit file save and failure/cancel path do not claim account creation failed after server success; no duplicated creation on retry; staff first-login password change tested. Confirm whether previously postponed single-create UX is now in scope before changes that exceed existing bounded implementation.

### 3.3 EX-03 — Admin session lifecycle (P0)

[source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/auth.rs) retains token pair but no refresh operation; [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/main.rs#L819-L899) logout clears only local slot. Implement expiry handling, serialized rotation, fail-closed refresh errors, server revocation, stale callback/request generation guard; never persist Admin tokens. Acceptance: expiry, concurrent refresh, rejection/network/server failure, explicit logout, server revocation, restart, non-admin denial and redaction covered. Do not copy Desktop keyring policy.

### 3.4 EX-04 — Desktop outage semantics (P0, decision first)

[source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/applications/desktop-session/src/session_authority.rs#L230-L370) clears live state and cancels connections after refresh failure, keeps keyring on unavailable and deletes on rejection. October draft says retain session/retry; November [storage policy](desktop-token-storage-policy.md) specifies failed startup restore returns login, not a complete already-active outage policy. Distinguish local identity/state from remote authority. No expired token may authorize a remote operation. Owner must decide local offline availability, retry and explicit reauthentication policy for an active session versus startup. Acceptance: transient outage, rejected/revoked credential, recovery, concurrent rotation, offline operation boundary and logout are distinct test cases. Do not silently relax fail-closed authority.

### 3.5 EX-05 — Contract formalization (P1)

R-17: [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/orgs.rs#L110-L145), [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/deploy/cloudflare/edge-gateway/src/index.ts#L617-L654) and [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/deploy/cloudflare/edge-gateway/src/index.ts#L2297-L2307) establish separate create/list shapes, no native timestamp mismatch. Recommend source-faithful Option A, with GET org scope, create 201 shape and role tests. C-03: [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/policy.rs#L104-L145) and [source](https://github.com/SMozaff/Onyx-Framework/blob/7b35c603f99890850600888bc4b4b65c2f28cc1d/crates/bins/admin-slint/src/policy.rs#L470-L501) cover code parsing but not all UI routes. C-09: BOUND §3.1 requires endpoint/error JSON and mock view models, not diagnostic-event schema. Preserve existing proposals; update exact pin and acceptance cases before freeze.

## 4. Execution order

| Stage | Priority | Scope / dependencies | Exit evidence |
|---|---|---|---|
| EX-01 | P0 | Fix canonical verifier path | CI source-contracts and merge-gate |
| EX-02 | P0 | Staff creation DTO/form/report; existing backend contract, scope check | Worker + Admin request/response/report tests |
| EX-03 | P0 | Admin session lifecycle; existing Q-01 | Auth/refresh/logout/generation tests |
| EX-04 | P0 | Desktop outage policy; owner decision first | State-machine and recovery evidence |
| EX-05 | P1 | C-01/C-02/C-03/R-17; parallel read-only mapping with EX-02/03 | Current-pin route/DTO/error/view map and tests |
| EX-06 | P1 | C-09 fixture provenance and schema; owner decision | Valid/invalid fixture validator and coverage |
| EX-07 | P1 | C-04/C-05/C-06/Q-14, EN/FA; owner schema and translation review | Preference tests, locale coverage, contrast/RTL |
| EX-08 | P1 | Mission/task/message collections; approve missing query contracts first | Registry/projection and UX tests |
| EX-09 | P1 | C-08/C-10 real keyring, bounded file downloads, local and remote two-client verification | Per-OS, non-production Worker convergence and isolation |
| EX-10 | P1/P2 | GUI/accessibility, preview/installers and C-11 stable distribution decisions | Platform matrix, artifact evidence, explicit release approval |

Do not treat estimates as evidence. Independent tasks may run in parallel only after their boundary contracts are established.

## 5. Owner decisions required

| Decision | Recommended direction (not approved here) |
|---|---|
| D-05 / Q-14 | Approve exact per-app non-secret preferences schema, defaults, OS location, corruption/version fallback, All-Father scope; existing proposal is starting point |
| C-09 | Confirm prior approved schema identity or approve dedicated API fixture schema; distinguish SQL, diagnostics and translation artifacts |
| C-07 Desktop | Resolve active transient outage behavior while refusing expired/revoked remote credentials |
| R-17 | Approve existing Worker create/list DTO distinction (Option A) |
| Staff creation | Confirm single-create UX/report scope in light of earlier postponement and current backend |
| C-06 / D-01/D-03 | Confirm FA translation review, RTL and locale policy |
| C-11 / D-08 | Installer, signing, channel and promotion authority; no stable release until separately approved |

No new owner approval is inferred from agreement to this reconciliation stage.

## 6. Verification and freeze gate

Run CI against exact candidate. Record source and test evidence by contract, platform and environment; preserve historic failures without calling them current. No production D1 or live deployment for tests without separate authorization. Contract owners reconcile every open boundary and obtain explicit owner approval for the exact version, source pin, evidence and deferrals. Until then Contract Freeze v1 stays draft. 

## Implementation candidate — EX-02 (2026-12-10)

Owner agreed to proceed with EX-02/EX-03. Native Admin single creation now sends the existing staff-sheet request (required first/last name and national ID, optional email/class), distinguishes 201 report delivery from an uncertain outcome, and keeps the workbook in memory for explicit save. The save path refuses overwrite; logout discards the pending workbook. No Worker contract or production data change. Automated tests are added but acceptance remains pending CI and GUI verification. EX-03 must guard callbacks and session ownership before this candidate is accepted.

## Implementation candidate — EX-03 (2026-12-10)

Admin now has a shared generation-scoped memory-only authority, expiry-aware serialized refresh, fail-closed invalidation on rotation failure or protected 401, and explicit best-effort Worker family revocation on sign-out/normal window exit. All protected calls pass through the authority; stale UI callbacks and post-dialog file operations are generation guarded. Logout clears tenant-specific models, drafts and pending single-create report. In-flight HTTP operations already transmitted cannot be undone by local logout; server revocation is attempted, and explicit logout reports an unconfirmed response. No Desktop offline policy, Worker behavior, production state or Q-01 storage policy was changed. Added unit tests for expiry parsing, role gate, serialized rotation, transient/rejected refresh failure, stale generation and changed identity. CI and live non-production/GUI acceptance are outstanding. Refresh is demand-driven before protected calls, not a periodic idle-session check. The first EX-02 merge's native formatting failure is addressed in this candidate; no verification claim is made until the new run completes.

### Candidate CI reconciliation

Main run 48512539448 (2eeda04affe6) passed all required jobs, confirming the prior decision-ledger path correction. After independent workflow consolidation, run 48516668943 failed source-contracts because Team 8 still required retired Debug.yml. This candidate repoints the inventory to slint-preview.yml and checks the consolidated debug jobs, locked builds, artifact names and lockfile validation. The native run 48516668975 reported Rust formatting differences; the candidate applies its exact diff. Fresh CI is still required.

## EX-04 owner approval and initial implementation candidate

All ten EX04-D01–D10 decisions approved; see [governance ledger](../../governance/increment-decisions.md). Candidate retains local identity on unavailable refresh, denies bearer tokens during backoff, caps exponential delay at 60 seconds, and retains rejection/logout behavior. Desktop adapter enforces mandatory password change. Initial UI status wiring and regression coverage added. Remaining work: validate active socket teardown, automatic retry scheduling and rejection UI cleanup, local domain authorization and exact CI evidence. Not accepted or frozen.

### EX-04 build recovery (2026-12-10)

Main 78eccaf89200 contains merged EX-03 and EX-04 candidates. Native run 48561232320 failed both platforms at Rust formatting; CI 48561232362 also failed Format while i18n and source-contracts passed. This correction applies the formatter's reported differences only, plus clarification of the bearer-provider documentation. It does not claim successful compilation, native acceptance, or completion of remaining EX-04 lifecycle boundaries.

### EX-04 clippy recovery (2026-12-10)

Run 48562782688 (`CI`) and run 48562782508 (native Slint preview) both failed clippy with a single `result_large_err` error: `admin-slint`'s `SessionAuthority::install` returns the rejected `AdminSession` in its `Err` variant so the caller can revoke it without cloning. `AdminSession` is intentionally not `Clone`, and `install` runs once per sign-in on an error path, so the function keeps its signature and documents a per-function `#[allow(clippy::result_large_err)]`, matching the crate-level allow already recorded for `api-server` in the audit register. The same run also hit a transient `apt-get` failure (empty package lists) in `native-ui-evidence`, unrelated to repository content; CI is re-run after this correction. Compilation success is not claimed until the new run reports it.

Behind that clippy failure, run 48578926570 reached the native tests and `three_field_login_uses_the_registry_and_the_issuing_server` failed because the EX-04 adapter now closes local commands and queries while `must_change_password` is set. That test logs in with a forced-change session but then dispatches queries, so it contradicted the approved gate. The mock login response now exposes `must_change_password` (default clear, forced in the new `required_password_change_closes_local_queries` test), and the query-dispatch test uses a session that is not forced to change its password, while the gate itself remains covered.

### EX-04 single-use refresh safety

Worker authRefresh consumes the token once before issuing its replacement. Automatic retries are now restricted to connection-establishment failures. Timeouts, non-401 unsuccessful HTTP responses and malformed successful responses are treated as uncertain consumption: clear the persisted token, retain permitted in-process local identity, and deny further remote token issuance until fresh sign-in. Startup restore fails closed on uncertain consumption. HTTP redirects disabled. Added HTTP classification and no-replay regression coverage. Periodic recovery, explicit reauthentication indication, runtime teardown and established relay cancellation remain outstanding. Candidate requires CI.

### EX-04 periodic recovery and relay I/O cancellation

Main 32021d981c89b merged PR 573. Native run 48771270343 failed formatting; its exact reported change is applied. CI 48771270237 additionally detected yanked owned_ttf_parser 0.25.1; dependency recovery remains separate and no audit bypass is introduced. Desktop sync monitor now requests expiry-aware credentials every five seconds, using existing serialized refresh/backoff/no-replay rules. Uncertain rotation has a separate reauthentication-required presentation. Established relay sockets carry the connection cancellation token into send/receive/close; cancelled I/O drops the socket. Idle sockets are not proactively closed until polled; runtime teardown, stale UI guards, established-socket regression coverage and CI remain required. No contract freeze or production changes.

### EX-04 invalidated-runtime cleanup candidate

Adds serialized composition login/logout/runtime retirement and shares explicit logout UI reset with detected invalidation. Clears the file asset and adapter response fields as well. Applies exact relay formatting diff from native run 48773489046. Remaining: generation-safe UI publication (including busy-state invalidation), file-dialog and adapter generation binding, immediate idle socket teardown and regression evidence. No acceptance or dependency-audit bypass.

### EX-04 session-generation and stale-operation boundary

The Desktop session authority now exposes an opaque generation captured from the live authenticated session and an authoritative validity check. Confirmed refresh rejection advances the generation and removes the live session; temporary refresh unavailability and uncertain rotation retain the approved local-session semantics. Desktop command, query, upload and download operations capture the generation before asynchronous work and revalidate it before authorization, filesystem finalization and result publication. Notification and synchronization monitors discard snapshots after a session transition. Regression tests cover confirmed rejection and same-user session replacement invalidating prior generations. Formatting is verified locally; full workspace and hosted CI evidence remain tied to the final pushed revision.


## EX-04 final corrective-pass evidence (PR #575)

- **Idle relay termination:** `TungsteniteRelaySocket` starts a cancellation watcher after the WebSocket handshake. `cancellation_tests::cancellation_closes_an_established_idle_relay_socket` observes server-side closure without polling the client socket API.
- **Invalidated-runtime retirement:** the synchronization monitor no longer gates retirement on `ui.get_busy()`. `SlintComposition` serializes runtime retirement, and the queued reset checks the unauthenticated publication witness inside the event-loop closure.
- **Publication boundary:** `SessionAuthority` mirrors publication generation and live state with acquire/release atomics. `invoke_session_publication` validates the captured witness inside the Slint event-loop closure. Notification and synchronization snapshots use this boundary. Desktop command/query/upload/download adapters retain asynchronous generation checks.
- **Native file dialogs:** upload and download capture the originating composition and generation before opening the native dialog. They revalidate before remote authorization and filesystem finalization, then use the same witness for result publication. They do not reacquire a same-user replacement after the dialog.
- **Session authority evidence:** the desktop-session suite passes 38 tests, including rejected-refresh invalidation, logout cancellation, concurrent reads, and same-user session replacement invalidation. The relay adapter suite passes 3 cancellation tests and 5 active contract tests; 2 deployed-Worker checks remain explicitly pending-manual.
- **Local verification:** `cargo fmt --all`, `cargo check -p desktop-slint`, `cargo test -p desktop-session -p relay-websocket-adapter`, and the relay contract tests pass locally after installing the CI-matched native dependencies. Full workspace CI and hosted native evidence remain required on the pushed revision.

The final acceptance gate remains the exact pushed revision with green hosted CI. Historical EX-04 entries above remain historical evidence and are not rewritten.

## EX-05 R-17 implementation candidate (2026-12-12)

Source baseline: [2c2f3248](https://github.com/SMozaff/Onyx-Framework/commit/2c2f32485042cb19f65874cebf0675ff60d3382d). Owner approved Option A. Worker `listOrganizationAdmins` returns tenant-filtered rows with numeric timestamps; `createUser` returns 201 with active/admin flags and ORGANIZATION_ADMIN role, without timestamps. Both require ALL_FATHER. Admin now decodes separate wire DTOs and rejects mismatched tenant or create-role responses. Tests cover list scope, create shape and role; Worker unchanged. Successful creation followed by invalid response is not proof of rollback; do not automatically replay. CI and end-to-end route tests pending. C-01/C-02/C-03 inventory and error/view mapping remain open. EX-04 active relay cancellation concern is tracked separately: watcher may wait behind a blocked I/O mutex. No freeze, deployment or release approval.

## EX-05 shared Admin error interpretation candidate (2026-12-12)

Source pin: [d79d5870](https://github.com/SMozaff/Onyx-Framework/commit/d79d587033cc1ad84c4ff1cb369cff5980129bf7). Policy, ordinary user and organization HTTP responses now share the existing stable-code interpretation; 401/403 take precedence, only client-error responses may identify concurrency conflicts, infrastructure/unknown errors remain generic. Staff creation keeps its distinct uncertain/report outcomes. No automatic replay. R-17 route table now records both DTOs and required tenant query. Tests added for conflicting authority status and infrastructure errors. Full C-01/C-02 inventory, remaining Admin consumers, localized error coverage and CI remain pending; no contract freeze.

## EX-05 corrective candidate — 2026-12-12

This evidence supersedes earlier candidate notes only for the items below. It does not declare EX-05 accepted or freeze a contract.

### Work completed

- Admin profile, import/export, and mobile-access consumers now use the shared Worker response classifier rather than status-only mappings. Known stable concurrency codes, `401`/`403`, malformed/unknown error bodies, and `501 ROUTE_NOT_MIGRATED` remain distinct without exposing raw bodies.
- Persian translations replace the English placeholders for all four concurrency errors. A localized feature-unavailable key was added. `node scripts/sync-i18n.mjs --check` passes with key parity and generated-catalog consistency.
- Worker-level R-17 tests execute login, tenant-filtered list, nullable email, timestamp fields, exact `201` creation shape, duplicate rejection, malformed body, inactive tenant, and role denial against real SQLite migrations.
- A blocked relay receive now selects against the session cancellation token while holding the socket guard. This lets cancellation terminate active receive/send I/O and release the stream; the existing idle socket cancellation remains covered.
- The Worker route contract, error mapping, and C-02 adapter contract received current EX-05 amendments. No Worker runtime behavior was changed.

### Requirement-to-evidence matrix

| Requirement | Contract / decision | Source baseline and paths | Consumer mapping | Regression evidence | Verification and status | Commit / CI | Limitations |
|---|---|---|---|---|---|---|---|
| C-01 Worker inventory | Worker routes remain distinct from Axum; source contract | Worker `d79d5870`; `docs/production/api-contract.md`; Worker `src/index.ts`; `test/route-completeness.test.ts` | Admin module routes checked against Worker dispatch; Desktop remote calls are auth, organization lookup, relay and outbox; local commands/queries are not HTTP endpoints | Route-completeness suite (45 cases in the focused run); R-17 behavior tests in `test/backend-accounts.test.ts` | `source-verified`, focused route tests passed | Pending final commit and hosted run evidence | Not every route's timeout/error/idempotency behavior has a dedicated behavioral test; deployment unverified |
| C-02 Desktop and Admin adapters | Preserve shared composition and generation-scoped session authority | `crates/bins/desktop-slint/src/{main,adapter,composition}.rs`; `client-composition`; `desktop-session`; Admin modules in `crates/bins/admin-slint/src/`; `C-02-DESKTOP-ADAPTER-CONTRACT.md` | Desktop callbacks route through `DesktopCommandQueryAdapter`; Admin module-to-route map is recorded in C-02 | Existing registry/adapter tests; relay cancellation tests cover idle and blocked receive | `source-verified` for the mapped source boundary; hosted Rust tests pending | Pending final commit and hosted run evidence | GUI runtime, cross-client convergence, and Desktop locale evidence not claimed |
| C-03 Admin error semantics | Four approved stable concurrency codes; no unsafe retry | `policy.rs`, `users.rs`, `orgs.rs`, `profiles.rs`, `settings.rs`, `legal_hold.rs`, `main.rs`; `docs/production/error-mapping.md` | All protected Admin modules use active Admin authority; staff/org-admin creation retains non-idempotent uncertainty semantics | `policy::classify_error` covers flat/nested bodies, HTTP precedence, infra, unavailable and malformed errors | Implemented in source; focused Rust tests not runnable locally because Cargo/Rust are absent | Pending final commit and hosted run evidence | Desktop local/transport errors remain a separate model by design |
| EN/FA error localization | C-03 localization scope | `shared/i18n/{en,fa}.json`; `scripts/sync-i18n.mjs`; generated Rust catalog | Admin maps stable identifiers to localized presentation keys | `i18n::tests::admin_error_messages_are_localized_in_persian`; catalog validation | `locally-tested`: i18n sync and `--check` pass | Pending final commit and hosted run evidence | Does not implement Desktop localization/RTL (EX-07 integration) |
| R-17 acceptance | Approved Option A: separate list and create DTOs | Worker `d79d5870`; `orgs.rs`; R-17 section in `docs/production/api-contract.md` | All-Father organization management page | Three Worker route tests against SQLite; Admin DTO/scope/role tests exist | Worker behavior `source-verified` and `locally-tested`; Admin Rust tests await CI | Pending final commit and hosted run evidence | Lost/malformed create response is not a rollback; no automatic replay |
| EX-04 relay cancellation | Existing EX-04 invariant; separate corrective commit | `crates/transports/relay-websocket-adapter/src/lib.rs` | Desktop session cancellation closes relay transport | Idle and blocked-receive cancellation tests | Implemented; local Rust execution blocked by missing Cargo; exact native CI required | Pending relay commit and hosted run evidence | Platform runtime behavior awaits CI/runtime evidence |

### Verification boundary

Worker package test suite: 17 files passed, 270 tests passed, 1 existing TODO. The R-17 suite passed 3/3; route-completeness passed 45/45. The first R-17 run exposed test-fixture assumptions (the migrations pre-seed All-Father; the org-admin denial fixture was in the listed tenant); the fixtures were corrected and the focused R-17 run then passed. `node scripts/sync-i18n.mjs --check` passes. `cargo` and `rustfmt` are absent here, so no local Rust formatting, compilation, Clippy, or Rust test result is claimed. Final acceptance requires the exact pushed commit's required GitHub checks; earlier runs do not establish it.

Contract Freeze v1 remains DRAFT / NOT FROZEN. No Worker deployment, production D1 mutation, PR merge, or release approval is part of this candidate.

## EX-06..EX-10 owner-approved implementation candidate (2026-12-15)

Owner approvals were recorded in [decision-log.md](decision-log.md#owner-decisions-for-remaining-execution-register-stages--2026-12-15). This section records source changes prepared on `feat/slint-ex06-ex10-completion`; it does not claim hosted CI success, GUI/platform acceptance, or Contract Freeze.

| Stage | Contract | Source change (candidate) | Verification boundary |
|---|---|---|---|
| EX-06 | C-09 | Added dedicated API fixture schema `shared/fixtures/api-fixture.schema.json` (`urn:onyx:api-fixture:1.0`, `schema_version` 1.0), dependency-free validator `scripts/verify/validate-api-fixtures.mjs`, valid/invalid JSON fixtures, and Worker test `deploy/cloudflare/edge-gateway/test/api-fixtures.test.ts`; CI workflow runs validator. SQL seeds and `shared/diagnostics/diagnostic-event.schema.json` remain separate. | Local static checks passed (`node --check`, validator, `sync-i18n --check`). Hosted Worker CI and review required. |
| EX-07 | C-06 / D-05 / Q-14 | Added shared non-secret preferences store `crates/applications/client-composition/src/preferences.rs` (`preferences.json`, schema v1, language en/fa default en, theme light/dark default light, safe fallback). Admin/Desktop load before first frame and persist through explicit controls; Admin preference path is `onyx-admin`; Desktop uses `onyx-slint` data dir. Shared i18n catalogs extended to Desktop (`scripts/sync-i18n.mjs`, generated `desktop-slint/src/i18n_catalog.rs`). Persian placeholders translated for 13 remaining non-intentional keys (6 intentional identical keys remain). | Source/static checks only. No local Cargo/tests. Slint RTL/window direction, IME, contrast, and Persian GUI review remain pending manual evidence. |
| EX-08 | C-02 / bounded UX gap | Added tenant-scoped read-only local list queries `ListMissions`/`ListTasks`/`ListConversations`/`ListMessages` in `client-composition` query registry/app state (existing aggregate fields only; `ORDER BY updated_at DESC, id ASC`). Desktop adapter validates active-session org/user target scope for list queries. Desktop Slint has local-replica list panels and conversation selection rendering messages. No new backend routes. | Static code review and added Rust tests (`app_state_wiring` tenant/order test, adapter scope test, desktop view projection tests). Hosted CI required. |
| EX-09 | C-08 / C-10 / D-09 support | Added isolated two-client composition test (`desktop-slint` composition tests) proving separate data dirs/SQLite replicas and keyring-store isolation with `keyring_core::mock::Store`. Existing harness tests remain source evidence only until CI runs. | Real OS keyring, live non-production Worker convergence, and physical-device/manual checks remain pending owner-provided environment/evidence. |
| EX-10 | C-11 | Added preview rollback/upgrade/uninstall/evidence scaffold: `docs/migrations/slint/ex10/preview-release-operations.md`. Existing unsigned-preview workflow labels retained. | No signing, notarization, installer/update-channel, stable release, or platform GUI acceptance evidence. |

**Remaining blockers after this candidate:** hosted required checks for the exact pushed revision; EX-04/EX-05 acceptance still not recorded as frozen; real OS keyring evidence; live non-production two-client convergence; Desktop/Admin GUI accessibility/Persian/RTL/manual platform evidence; owner decisions for signing/installer/channel/stable release; Contract Freeze v1 remains DRAFT / NOT FROZEN.
