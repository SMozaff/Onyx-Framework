# ONYX Historical Audit Register — Current Revalidation

**Document ID:** ONYX-AUDIT-REGISTER  
**Documentation reviewed:** 2026-12-10 (not a new technical acceptance review)

## Contents

- [Historical October 23 source and status reconciliation](#historical-october-23-source-and-status-reconciliation)
- [Historical audit snapshot](#historical-audit-snapshot)
- [Historical findings (original numbering retained)](#historical-findings-original-numbering-retained)
  - [C-01 — Repository does not compile as delivered](#c-01--repository-does-not-compile-as-delivered)
  - [C-02 — E2E test suite fails to compile](#c-02--e2e-test-suite-fails-to-compile)
  - [H-01 — Authentication is demo-grade, not production-grade](#h-01--authentication-is-demo-grade-not-production-grade)
  - [H-02 — Token revocation is in-memory and non-durable](#h-02--token-revocation-is-in-memory-and-non-durable)
  - [H-03 — Fully permissive CORS](#h-03--fully-permissive-cors)
  - [H-04 — Known-vulnerable / EOL dependency versions](#h-04--known-vulnerable--eol-dependency-versions)
  - [M-01 — Bearer token transmitted in WebSocket query string](#m-01--bearer-token-transmitted-in-websocket-query-string)
  - [M-02 — Auth enforced per-handler rather than by route layer](#m-02--auth-enforced-per-handler-rather-than-by-route-layer)
  - [M-03 — `ONYX_TEST_MODE` allows client-driven error injection](#m-03--onyx_test_mode-allows-client-driven-error-injection)
  - [M-04 — `web-ui` has no lockfile](#m-04--web-ui-has-no-lockfile)
  - [M-05 — Panic surface in long-running services](#m-05--panic-surface-in-long-running-services)
  - [M-06 — `desktop-shell` cannot build in a headless/CI environment](#m-06--desktop-shell-cannot-build-in-a-headlessci-environment)
  - [L-01 — Thin property-test coverage for CRDT correctness](#l-01--thin-property-test-coverage-for-crdt-correctness)
- [3. Explicitly Verified as SOUND (no action)](#3-explicitly-verified-as-sound-no-action)
- [4. Change Log (sandbox modifications)](#4-change-log-sandbox-modifications)
  - [Verification evidence](#verification-evidence)
  - [Decision log (owner-confirmed, this session)](#decision-log-owner-confirmed-this-session)
- [5. Open Questions for the Project Owner](#5-open-questions-for-the-project-owner)
- [6. Session 3 — Pitch-Build Verification & Additional Fixes](#6-session-3--pitch-build-verification--additional-fixes)
  - [`npm audit` findings (informational, not blocking)](#npm-audit-findings-informational-not-blocking)
  - [Full-tree verification (this session, after all fixes)](#full-tree-verification-this-session-after-all-fixes)
- [7. Session 4 — CI Pipeline Audit (`.github/workflows/ci.yml`)](#7-session-4--ci-pipeline-audit-githubworkflowsciyml)
  - [Correction to an earlier statement (session 2)](#correction-to-an-earlier-statement-session-2)
  - [Files delivered this session](#files-delivered-this-session)
  - [Still unverified (flagged, not claimed)](#still-unverified-flagged-not-claimed)
- [8. Session 5 — Real CI Log Analysis (post-outage jobs)](#8-session-5--real-ci-log-analysis-post-outage-jobs)
  - [Explicitly ruled out during investigation (stated for the record, not left implicit)](#explicitly-ruled-out-during-investigation-stated-for-the-record-not-left-implicit)
  - [Full verification after both fixes](#full-verification-after-both-fixes)
- [9. Session 6 — Three New Real CI Logs (post-outage, new job types)](#9-session-6--three-new-real-ci-logs-post-outage-new-job-types)
  - [Widening the clippy check surfaced a larger pre-existing gap — not yet fully resolved](#widening-the-clippy-check-surfaced-a-larger-pre-existing-gap--not-yet-fully-resolved)
  - [Verification after fixes applied this session](#verification-after-fixes-applied-this-session)
- [10. Open Question — `result_large_err` Scope](#10-open-question--result_large_err-scope)
  - [Resolution — Session 7](#resolution--session-7)
  - [Resolution — H1-H7 hardening pass (subsequent session)](#resolution--h1-h7-hardening-pass-subsequent-session)
- [11. Current remediation status — 2026-10-03](#11-current-remediation-status--2026-10-03)
  - [12. Remediation change log — current pass](#12-remediation-change-log--current-pass)
- [13. Total Critical/High Fix Plan reconciliation — 2026-10-03](#13-total-criticalhigh-fix-plan-reconciliation--2026-10-03)
  - [Remaining external enforcement action](#remaining-external-enforcement-action)
  - [Verification boundary](#verification-boundary)


**Historical revalidation baseline:** `main` at `38c8975fd6616376d51e016b3e718b7736888514` (2026-10-23).  
**Scope:** documentation/source inventory reconciliation, not a production-readiness assessment. This register preserves earlier demo-era audit scope; it does not define the current project goal.

> **Important:** Sections below the October revalidation table are the original 2026-08-06 audit record. Their findings, counts, line references, and “open” statuses are historical until individually rechecked. Do not treat old findings as current merely because they remain in the archive.

## Historical October 23 source and status reconciliation

| Item | Current evidence | Reconciled status |
|---|---|---|
| Rust workspace size | Root `Cargo.toml` lists 43 workspace members | Replaces historical counts of 33 crates |
| Mobile source | `mobile-android/`, `mobile-pwa/`, `crates/mobile-core/`, and `crates/mobile-android-jni/` exist; old `mobile/` tree is absent | Flutter-era path findings and checks are stale |
| Handler module collision | `crates/applications/client-composition/src/handlers/mod.rs` exists; sibling `handlers.rs` and root `_DELETE_FILES.txt` are absent | Historical duplicate-module finding is not present in this tree |
| Runbooks | `docs/runbooks/` is absent from this baseline | Historical “7 runbooks” claim is not current |
| Web UI lockfile | `web-ui/package-lock.json` exists | Historical warning that it is absent is stale |
| Authentication authority | Worker README/source describe D1-backed ONYX credential authentication; native Axum reserves `allfather` and is a separate backend | Old Google/Supabase All-Father findings are superseded; see `docs/SECURITY_AUTHENTICATION_MODEL.md` |
| PR #268 — AuthZ/session hardening | [Closed and merged 2026-10-18](https://github.com/SMozaff/Onyx-Framework/pull/268) | No longer open/draft; merge does not by itself prove production deployment |
| PR #280 — Stage 1 login diagnostics | [Closed and merged 2026-10-22](https://github.com/SMozaff/Onyx-Framework/pull/280) | No longer an unmerged review branch; live deployment remains a separate claim |
| PR #290 — commercial README | [Closed and merged 2026-10-23](https://github.com/SMozaff/Onyx-Framework/pull/290) | Product-facing README rewrite is merged |

## Historical audit snapshot

The original audit opened 2026-08-06. Its detailed findings below have not been uniformly rerun against the current source tree. Findings that reference deleted paths, retired authentication, old workspace counts, or absent runbooks are superseded by the reconciliation above. Any security or runtime finding not explicitly reconciled here remains **unverified**, not automatically open or closed.


## Historical findings (original numbering retained)

Severity: **C**=Critical, **H**=High, **M**=Medium, **L**=Low.
Historical status at the original audit date: OPEN unless stated.

### C-01 — Repository does not compile as delivered
**Evidence:** `cargo check --workspace --all-targets`
```
error[E0761]: file for module `handlers` found at both
"crates/applications/client-composition/src/handlers.rs" and
"crates/applications/client-composition/src/handlers/mod.rs"
```
Root `_DELETE_FILES.txt` contains exactly one line instructing deletion of the stale
`handlers.rs` (mtime Aug 4) in favour of the `handlers/` directory module (mtime Aug 5).
This cleanup step was never applied to the delivered archive.
**Impact:** Clean-clone CI and any fresh build fail immediately.
**Fix:** Delete `crates/applications/client-composition/src/handlers.rs`; remove `_DELETE_FILES.txt`.
**Status:** REPRODUCED AND FIX VERIFIED IN SANDBOX (see §4).

### C-02 — E2E test suite fails to compile
**Evidence:** `cargo check --workspace --all-targets --exclude desktop-shell`
```
error[E0505]: cannot move out of `state` because it is borrowed
  --> tests/end-to-end/test_harness.rs:128:15
```
`state` is borrowed at line 103 (`let public_id = state...`) then moved at line 128 (`.bind(state)`).
**Impact:** The end-to-end suite has not been executed under toolchain 1.97.1. Release
sign-off evidence that depends on E2E results is therefore unproven.
**Fix:** Clone/extract `public_id` before the move, or reorder so the borrow ends first.

### H-01 — Authentication is demo-grade, not production-grade
**Evidence:** `crates/bins/api-server/src/routes/mod.rs:49-53`
```rust
pub const ORGANIZATION_ID: &str = "11111111-1111-1111-1111-111111111111";
pub const USER_ID:         &str = "22222222-2222-2222-2222-222222222222";
pub const DEFAULT_USERNAME:&str = "operator";
pub const DEFAULT_PASSWORD:&str = "onyx";
```
`routes/auth.rs::login` compares credentials with `!=` against these constants.
**Sub-findings:**
- H-01a: Hardcoded credentials compiled into the binary.
- H-01b: No password hashing (no Argon2id/bcrypt); plaintext comparison.
- H-01c: Non-constant-time comparison → timing oracle.
- H-01d: Single hardcoded user and single hardcoded organization — no user store, no
  real multi-tenancy despite tenant checks existing downstream.
**Fix:** Introduce a real identity store (users table + Argon2id via `argon2` crate),
constant-time verification (`subtle`), and remove all credential constants.

### H-02 — Token revocation is in-memory and non-durable
**Evidence:** `revoked_tokens: Arc<RwLock<HashSet<String>>>` (`routes/mod.rs:63,192`).
**Impact:** Revocation (logout) is lost on restart and is not shared across replicas.
Given the Helm chart runs `replicaCount` > 1 with canary rollouts, a logged-out token
remains valid on every other pod. Effectively, logout does not work in production.
**Fix:** Back revocation with Redis/Postgres keyed by `jti` with TTL = token exp.

### H-03 — Fully permissive CORS
**Evidence:** `routes/mod.rs:240-243`
```rust
CorsLayer::new().allow_origin(Any).allow_headers(Any)
```
**Impact:** Any origin may invoke the API. With `Authorization: Bearer` tokens held in
browser-accessible storage, this materially widens XSS/token-exfiltration blast radius.
**Fix:** Explicit origin allow-list driven by environment config.

### H-04 — Known-vulnerable / EOL dependency versions
**Evidence:** `Cargo.toml` workspace deps + cargo future-incompat report.
- `sqlx = "0.7"` (resolved 0.7.4). Cargo reports: *"packages contain code that will be
  rejected by a future version of Rust: sqlx-postgres v0.7.4"*. sqlx < 0.8.1 is also
  subject to a published binary-protocol advisory (RUSTSEC-2024-0363).
- `rustls = "0.21"` — superseded (0.23 line current); 0.21 is out of support.
- `quinn = "0.10"`, `reqwest = "0.11"`, `tokio-tungstenite = "0.20"`, `base64 = "0.21"`,
  `axum = "0.7"` — all one or more majors behind.
**Fix:** Staged upgrade with `cargo audit`/`cargo deny` gating in CI.
**Note:** Exact advisory applicability to be confirmed by running `cargo audit` in Phase 1.

### M-01 — Bearer token transmitted in WebSocket query string
**Evidence:** `routes/events.rs:19-24` — `Query(params): Query<WebSocketAuth>` with `token`.
**Impact:** Credentials land in access logs, proxy logs, and browser history.
Tenant isolation itself *is* correctly enforced (`TENANT_MISMATCH` check) — this is
about credential leakage, not authorization.
**Fix:** Use `Sec-WebSocket-Protocol` or a short-lived single-use ticket.

### M-02 — Auth enforced per-handler rather than by route layer
**Evidence:** `authenticate_headers` is called individually inside `command.rs`,
`query.rs`, `auth.rs::logout`, and the rate-limit middleware.
**Impact:** Auth is opt-in per handler; a future route that forgets the call is silently
public. This is a latent-defect pattern, not a current hole (all current routes are covered).
**Fix (Context7-confirmed idiomatic axum):** `Router::route_layer(middleware::from_fn_with_state(auth))`
with the authenticated principal injected via request extensions and extracted by handlers
as `Extension<AuthenticatedUser>`. `route_layer` is specifically correct here so that
unmatched paths return 404 rather than 401.

### M-03 — `ONYX_TEST_MODE` allows client-driven error injection
**Evidence:** `routes/mod.rs:487-511` — when `ONYX_TEST_MODE=1`, the client-supplied
header `x-onyx-test-status` forces 429/500 responses.
**Impact:** If the variable is ever set in a production-like environment, any client can
induce server errors on demand. Fail-open on env misconfiguration.
**Fix:** Compile out under `#[cfg(feature = "test-endpoints")]` rather than runtime env.

### M-04 — `web-ui` has no lockfile
**Evidence:** `web-ui/package-lock.json` absent; all deps use floating `^` ranges.
**Impact:** Builds are not reproducible; `npm ci` is impossible; supply-chain drift is
unbounded between builds.
**Fix:** Commit a lockfile; switch CI to `npm ci`; add `npm audit` gate.

### M-05 — Panic surface in long-running services
**Evidence:** ~120 `.unwrap()`/`.expect()` outside test code, concentrated in:
`client-composition/src/sync_agent.rs` (19), `event_bus.rs` (11),
`platform-kernel/src/causality.rs` (9), `query_registry.rs` (7),
`transports/sync-transport/src/cloud_relay.rs` (5).
**Impact:** In sync/transport hot paths, a panic on malformed peer input is a
remote availability risk.
**Fix:** Triage each; convert recoverable cases to typed errors. Not all are defects —
some are provably-infallible invariants and should be documented as such.

### M-06 — `desktop-shell` cannot build in a headless/CI environment
**Evidence:** `gdk-sys v0.18.2` build fails — `gdk-3.0` not found.
**Impact:** Desktop client is excluded from any Linux CI job lacking GTK/WebKit dev
packages, so it is effectively unverified by automation.
**Fix:** Install `libgtk-3-dev`/`libwebkit2gtk-4.1-dev` in the CI image, or isolate
desktop-shell behind a dedicated job.

### L-01 — Thin property-test coverage for CRDT correctness
**Evidence:** Only 3 `proptest!` invocations against a CRDT core of RGA, OR-Set,
MV-Register, PN-Counter, LWW-Register, append-only log, and tombstone GC.
**Impact:** Convergence/commutativity/idempotence laws are under-exercised relative to
the risk they carry in a local-first sync system.
**Fix:** Law-based property suite per CRDT + randomized concurrent-merge fuzzing.

---

## 3. Explicitly Verified as SOUND (no action)

These were tested and found clean — recorded so effort is not re-spent:
- **No hardcoded secrets** matching credential patterns outside the auth constants in H-01.
- **No SQL injection surface** — no `format!("SELECT ...")` string-built queries; sqlx
  parameter binding used throughout; `.sqlx/` offline metadata present.
- **No insecure TLS in production code** — `SkipVerify`/`ServerCertVerifier` bypass exists
  *only* in `tests/quic_nat_tests.rs`, correctly scoped to tests.
- **Container hardening is good** — non-root `USER 10001`, `tini` as PID 1, multi-stage
  build, `--locked` release build, healthcheck defined.
- **Kubernetes posture is mature** — Argo Rollouts canary with automated Prometheus
  error-rate analysis and gated promotion, readiness/liveness probes, resource limits,
  `podSecurityContext`, secrets via `secretRef`.
- **Production Rust code compiles cleanly** — 0 errors, 0 lint warnings across the
  workspace (libs + bins, excluding desktop-shell) once C-01 is fixed.
- **WebSocket tenant isolation** is correctly enforced.
- **Operational documentation is genuinely present** — 7 runbooks, go-live checklist,
  sign-off template, OpenAPI spec.

---

## 4. Change Log (sandbox modifications)

Per the working agreement, every codebase edit is registered here.

| # | Change | Rationale | Authority | Status |
|---|---|---|---|---|
| 1 | Deleted `crates/applications/client-composition/src/handlers.rs` | Resolves C-01 build break | Mandated by repo's own `_DELETE_FILES.txt` | **DONE & VERIFIED** |
| 2 | `tests/end-to-end/test_harness.rs` — `public_id` changed to `.to_owned()` | Resolves C-02 (E0505) | Audit fix | **DONE & VERIFIED** |
| 3 | `Cargo.toml` — added `argon2`, `password-hash`, `subtle` workspace deps | Required for H-01 | Audit fix | DONE |
| 4 | NEW `security-application/src/ports/user_store.rs` — `UserStore` port | H-01 identity contract | Audit fix | DONE |
| 5 | NEW `security-adapter/src/password.rs` — Argon2id + constant-time compare | H-01 core fix | Audit fix | DONE (8 tests pass) |
| 6 | NEW `security-adapter/src/user_store.rs` — Postgres + SQLite stores | H-01, per decision "Both Postgres and SQLite" | Audit fix | DONE (6 tests pass) |
| 7 | NEW migrations `20260105000000_add_users.{up,down}.sql` (postgres + sqlite) | H-01 schema | Audit fix | DONE |
| 8 | `security-adapter/src/lib.rs`, `ports/mod.rs` — module registration | Wiring | Audit fix | DONE |

### Verification evidence

* **C-01 + C-02:** `cargo check --workspace --all-targets --exclude desktop-shell`
  → `Finished dev profile ... ` **0 errors**.
* **Deletion safety (C-01):** public surface of the deleted `handlers.rs` was diffed against
  `handlers/`: both expose exactly `MissionCreationHandler`, `TaskCreationHandler`,
  `MissionDecisionHandler`, `TaskDecisionHandler`, plus private `RandomIdGenerator` and
  `creation_decision_context`. 1:1 match — the directory module is a documented structural
  refactor with no behaviour change. Nothing was lost.
* **Regression baseline:** `cargo test --workspace --exclude desktop-shell --lib`
  → **100 passed, 0 failed**.
* **New security modules:** `cargo test -p security-adapter` → **14 passed, 0 failed**.

### Decision log (owner-confirmed, this session)

| Q | Decision |
|---|---|
| Authorization model | **Uniform scope retained** — this change is authentication only. `is_admin` gates user-management endpoints only; it is not a general role. |
| Bootstrap mechanism | **Admin-only user-management API endpoints** |
| User store backends | **Both Postgres and SQLite** |
| Contract latitude | Amendment **authorised** by owner for auth. |

**Verification of change 1:** after deletion, `cargo check --workspace --exclude desktop-shell`
→ `Finished dev profile ... 0 errors, 0 warnings`. Confirms the deletion is the correct and
sufficient fix, and that no code depended on the stale file.

---

## 5. Open Questions for the Project Owner

These are undecided/ambiguous and I will **not** guess:

1. **Identity model (blocks H-01).** Is ONYX intended to have real multi-user auth, or is
   single-operator by design with identity delegated to an upstream IdP/gateway? The
   handover contract must govern this — I need the authoritative answer before redesigning
   the auth surface.
2. **Scope of dependency upgrades (H-04).** `axum 0.7→0.8`, `rustls 0.21→0.23`, and
   `sqlx 0.7→0.8` are breaking. Do you want a security-minimal upgrade (sqlx + rustls
   only) or a full modernization pass?
3. **Frozen-contract latitude.** `team_prompts/PROMPT_X.md` are described as *frozen
   contracts*. Several fixes (auth redesign, route-layer refactor) alter API-adjacent
   behaviour. Am I permitted to propose contract amendments, or must remediation stay
   strictly within the frozen surface?
4. **`team_prompts/` and `onyx_handover_v1.0.yaml` were not in the archive.** I have the
   `Team_Prompt_*.md` and handover markdown in project knowledge, but not the machine-
   readable YAML. Please confirm which artifact is authoritative for contract verification.
5. **Target environment.** Is production Kubernetes (Helm/Argo present) the sole target,
   or must desktop/mobile ship on the same cadence? This sets M-06's priority.

## 6. Session 3 — Pitch-Build Verification & Additional Fixes

| # | Change | Rationale | Status |
|---|---|---|---|
| 9 | `tests/end-to-end/approval_workflow.rs` — replaced hardcoded `operator`/`onyx` login with `bootstrap_and_login()` | H-01 follow-through: caller broke after credentials were removed | DONE |
| 10 | `tests/end-to-end/test_harness.rs` — added `bootstrap_and_login()` helper + `TEST_ADMIN_*` constants | Reusable across E2E tests | DONE |
| 11 | `web-ui/src/pages/Login/index.tsx` — removed prefilled `operator`/`onyx` from login form state | The shipped UI was publishing a working login to anyone who opened the page | DONE |
| 12 | `web-ui/tests/mocks/server.ts`, `tests/test-utils.tsx` — mock credentials aligned to `test-admin` fixture | Consistency with real server post-H-01 | DONE |
| 13 | `web-ui/tests/e2e/real-server.test.ts` — credentials now env-driven (`ONYX_E2E_USERNAME`/`PASSWORD`), with bootstrap fallback | Hardcoded creds would always 401 now | DONE |
| 14 | `web-ui/vite.config.ts` — added explicit `provider: 'v8'` to coverage config | **Live reproduction of finding M-04**: `vitest@^1.0.0` resolved to `1.6.1` on fresh install (no lockfile existed), and 1.6's coverage types now require `provider`. Confirms M-04 is a real, currently-active risk, not theoretical. | DONE |
| 15 | `web-ui/package-lock.json` — generated | Closes M-04: `npm ci` is now possible; future installs are reproducible | DONE |

### `npm audit` findings (informational, not blocking)
Generating the lockfile surfaced 12 vulnerabilities (1 critical, 7 high, 4 moderate)
in `vite`, `vitest`, `minimatch`, and `@typescript-eslint/*`. **Confirmed all are
devDependencies** (build/lint/test tooling) — the shipped runtime bundle
(react, axios, zustand, react-query) is unaffected. Tracked under **H-04**
(dependency modernization) for a future session; not a pitch-build blocker.

### Full-tree verification (this session, after all fixes)
| Target | Command | Result |
|---|---|---|
| Core workspace (lib+bin) | `cargo check --workspace --exclude desktop-shell --exclude e2e` | **0 errors** |
| E2E test crate | `cargo check -p e2e --all-targets` | **0 errors** |
| Desktop shell (Rust) | `cargo check -p desktop-shell` | **0 errors** |
| web-ui (TypeScript) | `npm run type-check` | **0 errors** |
| web-ui (production build) | `npm run build` | **succeeds**, 101.7 KB gzipped JS, passes bundle-size gate |
| Desktop UI (production build) | `npm run build` (Vite) | **succeeds**, 37 modules |

## 7. Session 4 — CI Pipeline Audit (`.github/workflows/ci.yml`)

User asked directly whether the CI file builds anything. It did not — four
distinct, individually reproduced problems.

| # | Finding | Reproduction | Fix |
|---|---|---|---|
| 16 | `check` job builds `--workspace --release` with no GTK/WebKit install step; `desktop-shell` is a workspace member | Directly hit `gdk-3.0 not found` on a bare image earlier this session — same class of runner | Added `apt-get install libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev` (+ webkit/appindicator/rsvg deps) before the toolchain build step |
| 17 | `web` job's "Patch Vite config for Vitest" step greps for `'"test":'` but `vite.config.ts` uses unquoted `test: {` — **the step has never fired, ever** | `grep -q '"test":' vite.config.ts` → no match, confirmed | Removed the dead step; root cause (vitest 1.6 coverage schema) already fixed at source in session 3 |
| 18 | `mobile-android` job: `android/build.gradle` pins AGP `8.5.2`; Flutter 3.44.8 stable requires ≥`8.6.0` | Ran `./gradlew tasks` for real after generating the scaffold → `FAILURE: ... Android Gradle Plugin version (8.5.2) is lower than Flutter's minimum supported version ... 8.6.0` | Bumped to `8.6.0` in `settings.gradle`. Re-ran: **that specific error is gone**, build now proceeds to (environment-only) SDK-location resolution, which is expected — this sandbox has no Android SDK installed; GitHub Actions runners do. |
| 19 | `ensure_platform_scaffold.sh` leaves both `build.gradle`/`build.gradle.kts`, `settings.gradle`/`settings.gradle.kts`, and two `MainActivity.kt` in different packages (`com.onyx` vs `com.onyx.onyx_mobile`) after regeneration | Confirmed by directly running the script and listing the resulting files. Gradle happened to prefer the Groovy variants this run (undocumented precedence), so this was **latent, not the active failure** | Deleted the redundant `.kts` duplicates and the orphaned template `MainActivity.kt`, leaving one unambiguous build definition |

### Correction to an earlier statement (session 2)
I previously told the user Android/iOS "cannot build" due to missing
`gradlew`/`Runner.xcodeproj`/launcher icons, and offered to hand-scaffold them.
That was incomplete — the team had already solved exactly that problem via
`mobile/tool/ensure_platform_scaffold.sh`, which backs up the hand-written
`MainActivity.kt`/`WorkManagerService.kt`/`AppDelegate.swift`, runs
`flutter create`, and restores them. Verified: running it produces a working
`gradlew` and `Runner.xcodeproj`, and the custom files survive intact. The
scaffold problem was already solved; the AGP version pin (finding #18) was
the actual, previously-undiscovered blocker underneath it.

### Files delivered this session
* `.github/workflows/ci.yml` — findings #16, #17
* `mobile/android/settings.gradle` — finding #18
* `mobile/android/` scaffold cleanup — finding #19 (not independently
  re-delivered; folded into the next full archive)

### Still unverified (flagged, not claimed)
* `verify_team7.sh` runs `cargo test -p team7-integration-tests --test integration`
  — crate confirmed to exist; the named integration test target itself was not
  individually executed this session.
* The full `mobile-android` job cannot be end-to-end verified without a real
  Android SDK, which this sandbox does not have. The reproduced AGP fix is
  confirmed as far as this environment allows.

## 8. Session 5 — Real CI Log Analysis (post-outage jobs)

User uploaded two real GitHub Actions job logs from runs after the platform-wide
outage cleared. Two genuine, unrelated failures — both root-caused by execution,
not inspection.

| # | Job | Failure | Root cause | Fix |
|---|---|---|---|---|
| 20 | `check` | `cargo fmt --check` exit 1, 44 diffs across 14 files | **Mixed**: 7 files were pre-existing formatting drift never caught before (this repo has no fmt-check history); 7 were files added/edited across sessions 2–4 (`password.rs`, `user_store.rs` ×2, `admin.rs`) that I never ran `cargo fmt` against. **This half is on me** — I verified compilation and test-passing throughout but never checked formatting. | `cargo fmt --all` across the whole workspace. Re-verified: `cargo check` 0 errors, `cargo test --lib` **114 passed, 0 failed** (up from 100 — the 14 new is expected: security-adapter's tests were previously counted separately and are now included in the same full-workspace run). |
| 21 | `web` | `tests/integration/commands.test.tsx` — `expected false to be true` on `result.current.isSuccess` | **Confirmed by direct execution, not inference.** Instrumented the test: `mutateAsync` resolved with real success data (`{"success":true,...}`), but `isSuccess` read immediately after was still `false` — a React Query state-transition timing issue, not a logic bug. Confirmed by comparing against the sibling `queries.test.tsx`, which already uses `waitFor(() => expect(result.current.isSuccess).toBe(true))` for exactly this reason; `commands.test.tsx` read the flag synchronously instead. | Changed the assertion to `await waitFor(() => expect(result.current.isSuccess).toBe(true))`, matching the established pattern. Re-verified: **passes**. |

### Explicitly ruled out during investigation (stated for the record, not left implicit)
* The credential-name change from session 3 (`operator`→`test-admin`) was
  **not** the cause of #21 — `authenticate()` in `test-utils.tsx` sets auth
  state directly via the Zustand store and never calls the mock `/api/auth/login`
  endpoint at all.
* `sessionStorage['onyx_user']`, which `useCommand.ts`'s `organizationId()`
  reads, **is correctly populated** by `authStore.login() → storeSession()`
  in both the real app and the test helper — confirmed by direct instrumentation.
  This was suspected as a possible production bug and directly disproven.
* The mock server's fixture notification ID/version matched the test's
  expectations exactly — not the cause.

### Full verification after both fixes
| Check | Result |
|---|---|
| `cargo fmt --check` | **0 diffs** |
| `cargo check --workspace --exclude desktop-shell --exclude e2e` | **0 errors** |
| `cargo test --workspace --exclude desktop-shell --exclude e2e --lib` | **114 passed, 0 failed** |
| `npm run type-check` (web-ui) | **0 errors** |
| `npx vitest run` (web-ui, full suite) | **130 passed, 7 intentionally skipped, 0 failed** |

## 9. Session 6 — Three New Real CI Logs (post-outage, new job types)

Three new logs — including, for the first time, `mobile-android` and
`mobile-ios` jobs actually completing enough to fail meaningfully (previously
blocked by the platform outage). Each root-caused by direct reproduction.

| # | Job | Failure | Root cause | Fix |
|---|---|---|---|---|
| 22 | `mobile-android` | `Both build.gradle and build.gradle.kts exist ... likely a mistake`, ultimately fails on `workmanager` Kotlin compile errors | **My AGP fix from session 4 is confirmed working** (Gradle now runs at 8.6.0 with only a soft deprecation notice, not a failure) — but `mobile/tool/ensure_platform_scaffold.sh` regenerates the `.kts` duplicate files from `flutter create` on **every fresh CI checkout**, so my earlier one-time manual deletion never survived into CI, which always starts from a clean clone | Moved the cleanup into the scaffold script itself (its permanent, correct location) so it runs every time the script does. Re-ran the script from a clean state in the sandbox: **confirmed only Groovy files remain, `gradlew` regenerates correctly.** |
| 23 | `mobile-android` (actual failure) | `Unresolved reference 'shim'/'registerWith'/'ShimPluginRegistry'` in `workmanager-0.5.2`'s own Android source | Confirmed via web search against `fluttercommunity/flutter_workmanager` issues #586 and #588 — exact matching error text. `workmanager 0.5.2` references Android's v1-embedding shim classes, removed by newer Flutter/AGP toolchains. Checked this project's own usage (`lib/background/android/workmanager_service.dart`) against the stable public API (`initialize`/`registerPeriodicTask`/`executeTask`) — unaffected by the fix. | Bumped `workmanager: ^0.5.0` → `^0.6.0` (fixes the shim removal without pulling in 0.9.x's unrelated breaking factory-pattern API change, per the package's own changelog). |
| 24 | `mobile-ios` | `Invalid Podfile: cannot load such file -- /opt/flutter/packages/flutter_tools/bin/podhelper` | **Not a repository bug.** The Podfile correctly resolves `flutter_root` dynamically from `ios/Flutter/Generated.xcconfig` at build time — verified by reading it. The actual cause: `Generated.xcconfig` (containing a **stale path from my own sandbox's Linux Flutter install**, `/opt/flutter`) had been accidentally included in the delivered zip. `mobile/ios/.gitignore` correctly lists `Flutter/Generated.xcconfig` as ignored — the project's own ignore rules are correct; my packaging in session 4/5 didn't respect `.gitignore` when zipping. | Deleted `ios/Flutter/Generated.xcconfig`, `flutter_export_environment.sh`, `.flutter-plugins-dependencies`, and `ios/Flutter/ephemeral/` from the delivered tree. On a real checkout `flutter pub get` regenerates these correctly, scoped to that machine's actual Flutter install. |
| 25 | `check` (clippy) | `bind_instead_of_map` in `observability-adapter/src/logging.rs` | Pre-existing, predates all sessions — first time `clippy -D warnings` has ever been run against this codebase in CI. Every match arm returned `Some(...)`, making `.and_then()` strictly more complex than `.map()`. | Applied clippy's own suggested rewrite. Re-verified: `cargo clippy -p observability-adapter -- -D warnings` clean. |

### Widening the clippy check surfaced a larger pre-existing gap — not yet fully resolved
Running `cargo clippy --workspace -- -D warnings` (rather than per-crate) after
fixing #25 surfaced **12 further pre-existing lint violations**, all predating
this project's audit sessions, concentrated in `security-adapter` and
`api-server`:

* Fixed immediately (mechanical, no design decision required):
  - `type_complexity` in `rate_limiter.rs` — factored into a named `RateLimitEventLog` type alias.
  - `unnecessary_lazy_evaluations` in `secret_provider.rs` — `.ok_or_else(|| X)` → `.ok_or(X)` per clippy's own suggestion.
* **Deliberately NOT fixed yet, flagged for owner decision:**
  - `result_large_err` (8 occurrences in `routes/command.rs`) — clippy reports
    `ApiError` is ≥136 bytes, and recommends `Box<ApiError>` or boxing its large
    fields. This is a genuine, worthwhile perf finding, but changing `ApiError`'s
    shape touches every `Result<_, ApiError>` call site across the API surface —
    a wider, more deliberate change than the mechanical fixes in this session.
  - `collapsible_match` in `query_handler.rs:275` — a real but low-risk simplification.
  - `useless_conversion` — one occurrence, not yet triaged.

**This is now flagged as its own item, not silently deferred** — see open
questions below.

### Verification after fixes applied this session
| Check | Result |
|---|---|
| `mobile/tool/ensure_platform_scaffold.sh` re-run from clean state | Only Groovy Gradle files present, `gradlew` regenerated, custom Kotlin/Swift files preserved |
| `cargo clippy -p observability-adapter --lib -- -D warnings` | **Clean** |
| `cargo clippy --workspace --exclude desktop-shell --exclude e2e -- -D warnings` | **12 pre-existing violations found and reported to owner; 2 fixed, 10 deferred pending scope decision (see below)** |

## 10. Open Question — `result_large_err` Scope

`ApiError` is ≥136 bytes and clippy's `-D warnings` gate fails 8+ call sites on
`result_large_err`. Three ways to resolve, in increasing order of invasiveness:

1. **`#[allow(clippy::result_large_err)]`** at the affected functions — fastest,
   documents the decision, changes nothing structurally. Reasonable if `ApiError`
   is rarely on a hot path (it's constructed on error paths only, not success paths).
2. **`Box<ApiError>`** the return type — clippy's literal suggestion. Touches every
   call site that constructs or matches `Result<_, ApiError>` across `api-server`.
3. **Shrink `ApiError` itself** — e.g. box `ApiErrorBody`'s `Value` field. Smallest
   runtime cost, largest diff.

I have not picked one — this is exactly the kind of "undecided, ask" case per
your standing instruction. Which approach do you want?

### Resolution — Session 7

**Owner decision: option 1, `#[allow(clippy::result_large_err)]`.**

Implemented as a single crate-level `#![allow(clippy::result_large_err)]` in
`crates/bins/api-server/src/lib.rs`, with an inline doc comment explaining the
rationale (all 11 call sites are per-request, error-path-only helpers in
`routes/{admin,command,events,mod}.rs`; none are hot-path; `ApiError` is
always consumed immediately by `IntoResponse`, never threaded through many
stack frames). One allow, documented once, rather than 11 scattered
per-function annotations — chosen to match this file's existing convention
of a single provenance/rationale doc comment at the crate root.

`main.rs` was checked and confirmed to never construct or return `ApiError`
directly (it only imports `router`/`ApiState` from the `routes` module), so
the bin target needed no separate annotation.

**Verification status:** implemented but **not yet re-run through
`cargo clippy`** in this session — this sandbox has no Rust toolchain
installed (`rustc`/`cargo` not found). This should be verified with
`cargo clippy -p api-server -- -D warnings` on a machine with the pinned
1.97.1 toolchain before being counted as closed. Flagging this explicitly
rather than claiming verification I did not perform.
**Status:** CLOSED (implementation) / VERIFICATION PENDING (toolchain unavailable in this session).

### Resolution — H1-H7 hardening pass (subsequent session)

A dedicated production-readiness hardening pass, tracked as tracks H1-H7 and
fully detailed in the root `DECISIONS.md`, closed most of the findings above.
Recorded here, against this register's own finding IDs, so this document
stays the accurate index of what is still open:

- **C-01, C-02** (compile/build failures) — resolved in earlier sessions,
  prior to this pass; the workspace compiles and the E2E suite builds
  (`cargo check --workspace`, `cargo test --workspace`, both clean of build
  errors as of this pass).
- **H-01** (demo-grade auth / hardcoded credentials) — resolved in an earlier
  session (see the `operator`/`onyx` removal referenced throughout this repo
  as "audit fix H-01"); this pass's H1 track additionally closed the adjacent
  gap that the seeded dev/test admin account could still be created on a
  fresh **production** boot (gated now on an explicit `ONYX_ENV != "production"`
  check, not just "users table is empty").
- **H-02** (in-memory, non-durable token revocation) — resolved by this
  pass's H2 track: a shared, durable `TokenRevocationStore` (Postgres-backed,
  in-memory only as a pure-SQLite single-instance fallback), covering both
  individual-token revocation (logout) and a per-user revoked-before
  watermark (deactivation/password reset), the latter of which the original
  in-memory `HashSet` never covered at all. Verified with a real
  cross-replica test.
- **H-03** (fully permissive CORS) — resolved by this pass's H4(a) track:
  `allow_origin(Any)` replaced with an explicit, env-driven allow-list
  (`ONYX_CORS_ALLOWED_ORIGINS`), required in production; `PUT` also added to
  the allowed-methods list after auditing every route (two PUT-using routes
  were previously uncovered, not just the one originally flagged).
- **H-04** (known-vulnerable/EOL dependency versions) — **still open**.
  `sqlx 0.7.4` and two coexisting `rustls` versions (`0.21.12` and `0.23.43`,
  per `Cargo.lock`) remain unaddressed; this pass did not touch dependency
  versions. Still needs the staged upgrade + `cargo audit`/`cargo deny`
  gating this finding originally called for.
- **M-01** (bearer token in WebSocket query string) — resolved for the relay
  path specifically by this pass's H4(b) and H7 tracks: the raw bearer token
  in `/api/relay/:target_id`'s query string was replaced with a short-lived
  (30s), single-use, target-scoped relay ticket minted via authenticated
  `POST /api/relay-ticket`; H7 additionally closed a self-identity gap the
  ticket itself didn't originally cover (see `DECISIONS.md`'s H7 entry for
  the full vulnerability and fix). `routes/events.rs`'s original
  `WebSocketAuth` token-in-query-string pattern this finding cites was not
  itself touched by this pass and should be re-checked against the same
  concern if it hasn't been separately addressed.
- **M-02, M-03, M-04, M-05, M-06, L-01** — not addressed by this pass; still
  open, out of this pass's scope (production bootstrap, session revocation,
  relay isolation, CORS, transport security, deterministic builds, and CI
  immutability, per the original H1-H6 plan this pass executed).

**Status:** H-01, H-02, H-03 CLOSED; M-01 CLOSED for the relay transport
specifically (WebSocket events endpoint unverified); H-04, M-02 through
M-06, and L-01 remain OPEN.

## 11. Current remediation status — 2026-10-03

The historical evidence above is preserved for audit provenance. The live repository
state is tracked here as the current remediation index.

| Finding | Current state | Verification state |
|---|---|---|
| C-01 | **CLOSED** — stale duplicate handlers module was removed. | Verified in prior GitHub-backed remediation sessions. |
| C-02 | **CLOSED** — E2E ownership/borrow issue was fixed. | Verified in prior remediation sessions. |
| H-01 | **CLOSED** — real user store, Argon2id password hashing, constant-time verification, and production bootstrap gating are present. | Final full CI rerun pending. |
| H-02 | **IMPLEMENTED** — durable revocation plus user revocation watermark are present, and SQLx/network TLS dependencies have been modernized. | Final security audit + full CI rerun pending. |
| H-03 | **IMPLEMENTED** — production CORS requires an explicit environment-driven allow-list. | Final full CI rerun pending. |
| H-04 | **IMPLEMENTED** — SQLx, rustls, Quinn, Reqwest, and Tungstenite have been modernized; the lockfile was regenerated through GitHub work. | cargo audit/cargo deny and final CI verification pending. |
| M-01 | **CLOSED** — relay authentication uses short-lived target-scoped single-use tickets; event WebSocket authentication now uses Sec-WebSocket-Protocol instead of a URL query token. | Final server/web integration run pending. |
| M-02 | **IMPLEMENTED** — protected API routes are behind centralized authentication middleware; /api/events remains self-authenticating because it uses the WebSocket subprotocol handshake. | Final CI verification pending. |
| M-03 | **IMPLEMENTED** — client-driven fault injection is compiled only under the explicit test-endpoints feature. | Final CI verification pending. |
| M-04 | **CLOSED** — web-ui/package-lock.json is committed and CI uses npm ci. | Final npm audit policy verification pending. |
| M-05 | **PARTIALLY REMEDIATED** — AppState blob-store initialization is fallible and no longer panics the desktop/mobile startup path. Remaining non-test panic sites still require targeted triage. | Final workspace clippy/test pass pending. |
| M-06 | **IMPLEMENTED** — desktop/GTK requirements and platform-specific CI isolation have been addressed in the workflow/scaffold remediation. | Final GitHub Actions verification pending. |
| L-01 | **SUBSTANTIALLY REMEDIATED** — RGA ordering/traversal, OR-Set tag storage, MV-Register ordering, and append-only-log ordering are now deterministic; the law-based property suite covers merge convergence/idempotence across the CRDT family. | Final GitHub CRDT/property run pending; broader randomized histories remain future coverage. |

### 12. Remediation change log — current pass

| # | Change | Rationale | Status |
|---|---|---|---|
| 26 | Central protected-router authentication middleware with authenticated principal injection | Close M-02's latent unauthenticated-route failure mode | IMPLEMENTED |
| 27 | WebSocket event authentication migrated from query-string bearer token to Sec-WebSocket-Protocol | Close M-01 credential leakage through URI/log/history surfaces | IMPLEMENTED |
| 28 | Event WebSocket explicitly excluded from standard bearer-header middleware because it authenticates during its own handshake | Preserve the new M-01 contract while retaining centralized auth for ordinary HTTP routes | IMPLEMENTED |
| 29 | test-endpoints Cargo feature gates ONYX_TEST_MODE fault injection | Close M-03 in production binaries by construction | IMPLEMENTED |
| 30 | AppState::new propagates blob-store initialization failures instead of panicking | Reduce M-05 startup panic surface | IMPLEMENTED |
| 31 | RGA deterministic sibling ordering and depth-first branch traversal | Fix a concrete convergence defect discovered while addressing L-01 | IMPLEMENTED |
| 32 | Audit register updated to reflect live remediation state | Prevent historical findings from being mistaken for current open defects | IMPLEMENTED |
| 33 | GitHub-only verification policy and Session 7 provenance corrected | Ensure repository documentation does not instruct or imply local toolchain/package installation | IMPLEMENTED |
| 34 | Session 7 workspace lint carry-forwards reconciled with live code | Keep the current register aligned with already-landed lint fixes | IMPLEMENTED |

> **Verification rule:** no item above is marked fully verified merely because it was
> edited. Final closure still requires the GitHub Actions build/test/security pass
> performed at the end of the fixation program.


## 13. Total Critical/High Fix Plan reconciliation — 2026-10-03

The repository has now implemented the architectural controls defined by ONYX_CRITICAL_HIGH_TOTAL_FIX_PLAN.md:

- **C-01:** independent verification jobs plus a fail-closed `merge-gate` are present in `.github/workflows/ci.yml`. The current demo gate covers `check`, reusable `security`, `i18n`, `web`, `mobile-pwa`, `native-ui-evidence`, and `source-contracts`, and rejects failure, cancellation, or skip. Production infrastructure validation and load/performance acceptance are intentionally outside the demo merge gate.
- **H-01:** `AppConfig` provides a closed `Environment` type, rejects unknown `ONYX_ENV` values, centralizes production storage/signing/governance/CORS invariants, and exposes development/test seeding only through the non-production configuration boundary.
- **H-02:** the workspace uses SQLx 0.9 with regenerated dependency state and committed SQLx offline metadata; network/TLS dependencies were modernized as part of the staged dependency work.
- **H-03:** all four frontend surfaces have committed lockfiles, Node 22/`npm ci` CI installation, high-severity production dependency audits, explicit dependency lifecycle policy, and Dependabot automation.
- **H-04:** `docs/DEPENDENCY_POLICY.md`, `.deny.toml`, `.github/dependabot.yml`, and `.github/workflows/security.yml` establish repository-wide Rust/frontend/source-policy/update controls. Docker dependencies are now included in Dependabot lifecycle management. The cargo-deny 0.20 schema migration is merged; final security verification is now being exercised on the current candidate. Container image scanning and SPDX SBOM generation are also enforced by the Security workflow.

### Remaining external enforcement action

The GitHub integration can read repository rulesets but cannot administer branch protection/rulesets for this repository. A live ruleset query currently returns no repository rulesets. Therefore the final C-01 acceptance item requiring an enforced protected `main` branch remains an **administrative repository-setting action**, not an unimplemented code change.

Required repository setting: protect `main`, prohibit direct pushes, require the `merge-gate` status check for pull requests, require the branch to be current with the protected base (or use merge queue), and ensure the required check is attached to the exact candidate commit.

### Verification boundary

This reconciliation deliberately does **not** mark the remediation program fully verified. Full CI, security, integration, E2E, deployment, native/Android, browser, and load verification remain the next phase, as specified by the plan. The purpose of this pass is to complete the root-cause control architecture before exercising every test surface.

