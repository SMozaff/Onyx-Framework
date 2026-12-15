# ONYX Slint: Contract Freeze v1 (DRAFT)

## Contents

- [1. C-07 Session lifecycle (Slint host)](#1-c-07-session-lifecycle-slint-host)
  - [Gaps that block freeze of C-07](#gaps-that-block-freeze-of-c-07)
- [2. C-08 Secret storage](#2-c-08-secret-storage)
  - [Gaps that block freeze of C-08](#gaps-that-block-freeze-of-c-08)
- [3. C-02 Core-to-UI commands and view models (partial)](#3-c-02-core-to-ui-commands-and-view-models-partial)
  - [Gaps that block freeze of C-02](#gaps-that-block-freeze-of-c-02)
- [4. Other contracts (status only)](#4-other-contracts-status-only)
- [5. Blockers still open for Gate 0b](#5-blockers-still-open-for-gate-0b)
- [6. Freeze procedure](#6-freeze-procedure)
- [Migration governance reference](#migration-governance-reference)
- [Dated amendment — 2026-12-06 (current-main source reconciliation; still DRAFT)](#dated-amendment--2026-12-06-current-main-source-reconciliation-still-draft)
  - [C-07 / C-08 current source evidence](#c-07--c-08-current-source-evidence)
  - [Other contract status at this baseline](#other-contract-status-at-this-baseline)
  - [Evidence still required before freezing](#evidence-still-required-before-freezing)
- [Dated governance amendment — 2026-12-07](#dated-governance-amendment--2026-12-07)
- [Dated amendment — 2026-12-08 (owner-authorized Tauri removal; still DRAFT)](#dated-amendment--2026-12-08-owner-authorized-tauri-removal-still-draft)

> **Latest source reconciliation:** [execution register](../migrations/slint/execution-register.md) records current defects and decisions needed before freeze. No approval implied.

> **Current navigation (2026-12-10):** [current migration status](../migrations/slint/MASTER-MIGRATION-RECORD.md). December 8 owner-authorized removal is present on main; this remains a draft contract, not a freeze or test certificate.

> **Current-reading notice (2026-12-07):** This document's original body is an October-era snapshot and contains source paths and behavior descriptions that are stale against current `main`. Do not treat it as a frozen contract. Read the dated source-reconciliation amendment at the end before relying on any C-02/C-07/C-08 statement. Gate 0b was administratively closed by project-owner direction on 2026-12-07 with open technical exceptions; its technical exit criteria are not certified as passed. Contract Freeze v1 remains DRAFT / NOT FROZEN.


Status: DRAFT. Not frozen. Gate 0b is NOT passed. This document records what the merged code does today, plus the gaps that block freezing. Freezing requires owner approval (see section 6).

Source of truth: the merged code at `8a482b0` and later, plus the owner decisions in the planning package. Every rule below cites the code it was read from.

## 1. C-07 Session lifecycle (Slint host)

Source: `crates/bins/desktop-slint/src/session_service.rs`.

Observable states:
- **Unauthenticated**: no token pair held. `current_access_token()` returns none.
- **Authenticated**: a token pair is held, with an access expiry.
- **LoggingOut**: `logging_out` is true. The local authority is disabled, and callers get no token while logout drains an in-flight refresh.

Rules as implemented:
- Login (`login(username, password)`) sends `client_type: "desktop"` to `POST /api/auth/login`. It clears the old pair and bumps `session_generation` first. A login response that arrives after logout was requested is never reported as success.
- Access token lifetime comes from the server's `expires_in` (3600 s in the Worker). A 30 s refresh skew is applied (`REFRESH_SKEW`).
- Refresh is single-flight (`refresh_gate`). The rotation runs in a detached task, so cancelling one caller does not discard a successful rotation.
- Logout disables local authority first, waits for any in-flight rotation, then calls `POST /api/auth/logout` with the latest accepted pair (bearer and refresh token).
- Tokens are never persisted by the Slint host and never formatted into diagnostics. `SessionIdentity` contains only non-secret fields.
- Identity returned to the UI: `user_id`, `organization_id`, `username`, `is_admin`, `role`. `role` is required by the parser.

Login response contract (Worker `authLogin`, `deploy/cloudflare/edge-gateway/src/index.ts`):
- Body: `access_token`, `refresh_token`, `expires_in`, `user`.
- `user`: `id`, `username`, `email` (nullable), `organization_id`, `is_admin`, `class` (nullable), `role`.
- Slint `LoginUser` matches this as of PR (branch `feat/session-login-type`). `email` and `class` are parsed but unused.

Refresh and logout contract (Worker `authRefresh`, `authLogout`):
- Refresh consumes the refresh token once. Replays and revoked sessions return `401 INVALID_REFRESH_TOKEN`.
- Logout accepts a bearer token, a refresh token, or both from the same session family.

### Gaps that block freeze of C-07
- **G-07-1 (decided by owner, 2026-10-28):** behaviour depends on the app.
  - **ONYX Admin (administration):** fail closed. Any refresh failure (401, network, or server error) clears the session and requires a fresh login. Admin tokens are memory-only (Q-01), so a restart also requires login.
  - **ONYX Desktop (staff operations):** keep the session until the user logs out intentionally. Refresh failures keep the current session and retry. Desktop must persist the session across restarts. The server still rejects revoked access tokens, so the app must show a clear message when a request is refused.
  - The Slint Desktop host does not yet implement this. Its current behaviour keeps the old pair on any failed refresh, and it has no persistent restore. Both are implementation work.
- **G-07-2:** Desktop's persistent restore (OS keyring) is not wired into the Slint host. Required by the decision above.
- **G-07-3:** Startup rule (what a fresh launch does with no restored session) is not defined in the Slint host.

## 2. C-08 Secret storage

Sources: `crates/bins/desktop-shell/src/secure_storage/keyring_adapter.rs`, `crates/bins/desktop-shell/src/session.rs`, `crates/bins/desktop-slint/src/main.rs`.

- **Desktop (existing shell):** OS keyring, service `com.onyx.platform`. One storage key `auth.session` holds one JSON blob for the whole session. Save and clear are atomic at the key level.
- **Slint host:** in-memory only. No keyring writes in this slice.
- **Admin (owner decision Q-01):** tokens in memory only, not in the keyring.
- **Never stored:** passwords, in any store or log. Enforced by the planned V-11 scan. Not yet implemented.
- **Keyring failure:** must never block sign-in; show a non-blocking notice. Not yet implemented in the Slint host.

### Gaps that block freeze of C-08
- **G-08-1:** the desktop keyring tests need a secret service. They fail in a sandbox without one (`No default store has been set`). CI on Ubuntu has one.
- **G-08-2:** the Admin keyring-failure notice path is not implemented.

## 3. C-02 Core-to-UI commands and view models (partial)

Desktop command surface today (`crates/bins/desktop-shell/src/lib.rs`):
- `execute_command(envelope: CommandEnvelope<serde_json::Value>) -> Result<serde_json::Value, ShellError>`
- `subscribe_events(organization_id) -> Result<String, ShellError>`
- `get_sync_status`, `upload_file`, `download_file`
- `get_current_session(storage, local_replica) -> Result<Option<SessionInfo>, ShellError>`

Slint host view models:
- `SessionIdentity { user_id, organization_id, username, is_admin, role }`
- `SessionSourceError` (opaque; no detail to the UI)

### Gaps that block freeze of C-02
- **G-02-1:** the Slint-side adapter for each Desktop command (envelope shape per screen) is not written.
- **G-02-2 (U-11):** `subscribe_events` has no matching unsubscribe command. The Slint host needs a teardown rule.
- **G-02-3:** the Admin view-model list (users, organizations, policy, profiles) is not defined. It depends on the Worker endpoints in `docs/production/api-contract.md`.

## 4. Other contracts (status only)

| Contract | Status |
|---|---|
| C-01 Worker API | Source in `docs/production/api-contract.md`; not pinned to a commit in this document. |
| C-03 Error taxonomy | Not frozen. `SessionSourceError` is opaque. The `LOGIN_*` mapping is not yet implemented in the Slint host. |
| C-04 Theme tokens | Not frozen. Dark token set is open (U-12). |
| C-05 Component API | Not frozen. U-01 and U-02 spikes are pending. |
| C-06 Localization | Not frozen. Q-14 persistence not implemented. Q-16 decided (Latin digits). |
| C-09 Fixtures | Not frozen. |
| C-10 Platform services | Not frozen. Notifications: Q-09 decided (approvals and messages). |
| C-11 Packaging | Not frozen. U-06 decided (unsigned for now). U-07 decided (MSI and AppImage). Q-15 decided (channel `slint`). |

## 5. Blockers still open for Gate 0b

- U-01: table sorting, paging, multiline input, Persian IME, bidi. Manual checks not run.
- U-02: Windows UI Automation and Linux AT-SPI. Not run.
- U-03: font shaping and licence. Coverage only.
- U-10: reduced-motion API per OS. Not verified.
- Q-14: persistence implementation.
- Unmaintained-crate decision for ttf-parser, zbus_names, zvariant, proc-macro-error (upgrade or documented acceptance).

## 6. Freeze procedure

1. G-07-1 is decided (see section 1). Owner confirms the Admin and Desktop rules are final.
2. Each gap in sections 1 to 3 is closed or explicitly deferred with an owner and date.
3. Blockers in section 5 have evidence and an approved disposition.
4. Owner approves freezing C-02, C-07, and C-08 at version 1. C-01 is frozen by reference to `docs/production/api-contract.md` at a named commit.

Until step 4, this document remains a draft and Gate 0b remains NOT PASSED.


## Migration governance reference

For current migration status, decision authority, outstanding blockers and Gate 0b requirements, consult [docs/migrations/slint/MASTER-MIGRATION-RECORD.md](../migrations/slint/MASTER-MIGRATION-RECORD.md). This contract snapshot is not itself a signed Gate 0b approval.

## Dated amendment — 2026-12-06 (current-main source reconciliation; still DRAFT)

**Audited baseline:** `main` `562021f4d31e57bec8b6989234dcfb6865785da0`. This amendment corrects the source-state description; it does not freeze C-02, C-07 or C-08 and does not approve any unresolved behavior.

### C-07 / C-08 current source evidence

**Admin Slint**
- Source: `crates/bins/admin-slint/src/auth.rs`, blob `f86285bd7da14eff9da7d6f92edbb6de561606dc`.
- `AdminSession` holds access and refresh tokens in memory; the module documents that it does not write to disk, OS keyring or browser storage.
- The inspected module defines `sign_in` and response parsing, but no refresh operation. Therefore the Admin memory-only storage rule is represented in source, but the complete Admin expiry/refresh/failure/logout/restart lifecycle is not established by this module alone and remains a C-07 acceptance item.

**Desktop Slint**
- Composition: `crates/bins/desktop-slint/src/composition.rs`, blob `2022bf608459c596cb1c50ca2dad50adbda4c93f`.
- It constructs `KeyringSecureStorage` using the service name `com.onyx.platform.slint` and creates the shared `SessionAuthority`.
- Shared session authority: `crates/applications/desktop-session/src/session_authority.rs`, blob `e38cbb0206ba5aec3dc96804296a7bb5ae8232ae`.
- Session record and HTTP API: `crates/applications/desktop-session/src/session.rs`, blob `e2027a552278276a486f8e2e5d96279ceab93fc9`.
- Current source documents refresh-token-only keyring persistence, access token in memory, startup restore by refresh/rotation, logout deleting the stored record and attempting server-side revocation. A keyring failure is treated as non-fatal for the current launch; persistence then lasts only for that launch.
- The shared crate's `lib.rs` (blob `19ab003b79e00c08c6d43a34a22df6607477c77d`) explicitly names both Tauri `desktop-shell` and Slint `desktop-slint` as hosts. The shared session crate is shell-independent; the existing Tauri host has not thereby been removed.

The old source path `crates/bins/desktop-slint/src/session_service.rs` cited in the original body is not present on this baseline. The original statements that the Slint host is in-memory only and has no keyring restore are superseded by the current source above. Retain the original text as historical evidence, but do not use it as the current implementation description.

### Other contract status at this baseline

| Contract | Current reconciliation |
|---|---|
| C-01 Worker API | `docs/production/api-contract.md` still cites `d330451`; current Worker source blob is `2199ca60b8129c05d552e8da8cde0bb6b7d2c0e2`. Re-run route/handler/DTO/auth/error reconciliation and relevant tests before freezing. |
| C-02 Core-to-UI | The original partial status remains a valid freeze warning. This amendment did not complete a command-by-command Desktop adapter and event teardown audit. |
| C-03 Error taxonomy | `docs/production/error-mapping.md` cites older source baseline `98a2258`; the C-03 map remains PROPOSED and requires current Worker and EN/FA review plus tests. |
| C-06 Localization / Q-14 | Preference persistence schema remains a proposal blocked by D-05; no exact approved storage/schema/default/fallback artifact is recorded. |
| C-09 Fixtures | Candidate schema identity and validator remain unconfirmed; provenance proposal is not a frozen fixture contract. |
| C-11 Packaging | The old status table remains a contract-freeze item; this amendment does not certify signed installers, upgrades or release artifacts. |

### Evidence still required before freezing

- Admin lifecycle tests for expiry, refresh behavior (or explicit no-refresh policy), failed requests, logout/revocation, process restart and secret redaction.
- Desktop keyring store/read/delete round trips on Windows, macOS and Linux, plus two-host Tauri/Slint coexistence and session/data-directory isolation.
- Complete C-02 command/view-model mapping and event subscription teardown contract.
- Current-pin C-01 and C-03 reconciliation, approved C-09 schema/provenance, and approved Q-14 schema with migration/corruption tests.
- All required platform/accessibility/localization evidence and approved fallback dispositions.

**Status:** DRAFT — NOT FROZEN. The original Freeze procedure still applies. The project owner must review and explicitly approve the exact contract versions and evidence before this file can be marked frozen or Gate 0b passed.


## Dated governance amendment — 2026-12-07

Gate 0b was closed by project-owner direction with open technical exceptions. This does **not** freeze this document or approve the current contract text. All contract gaps and evidence requirements in this document remain open until individually reconciled and accepted. Contract Freeze v1 remains **DRAFT / NOT FROZEN**. See [the owner-directed Gate 0b disposition](../migrations/slint/GATE-0B-CLOSURE-2026-12-07.md).


## Dated amendment — 2026-12-08 (owner-authorized Tauri removal; still DRAFT)

**Implementation baseline:** PR #557 branch `feat/desktop-s13-approvals-and-cutover-decisions`. This is a branch-level source update, not a merged-main or runtime certification.

- The legacy `crates/bins/desktop-shell/` and `crates/bins/admin-shell/` trees have been removed from this branch.
- The root Rust workspace and active CI/release workflows are being reconciled to use `desktop-slint` and `admin-slint` only. No Tauri dependency or React desktop/admin package is intended to remain in the active build graph.
- Desktop Slint uses the shared `desktop-session` authority and the stable keyring service namespace `com.onyx.platform.slint`. That namespace is deliberately retained; renaming it could orphan existing Slint session records.
- Admin Slint retains its memory-only token policy. No new persistence behavior is inferred.
- S13–S16 host/UI increments and an unsigned preview-artifact workflow are present on the branch. D-09 currently has a local two-client isolation/reconnect baseline; cross-client event delivery and synchronized visibility remain unverified.
- D-07, FILE-LOCAL-01, D-09, D-08 and S17 recommended defaults were approved for implementation. This does not resolve unrelated C-01/C-02/C-03/C-06/C-09/C-11 gaps or certify runtime parity.

The previous evidence requirement for **Tauri/Slint coexistence** is superseded by the owner's 2026-12-08 direction to remove Tauri. It is replaced by a requirement to verify the Slint-only session/data-directory/keyring behavior and ensure the stable Slint keyring namespace is preserved.

**Not claimed:** no Windows/macOS/Linux GUI runtime certification, OS-keyring round-trip evidence, Persian/IME/RTL/accessibility certification, macOS package, stable signed installer, or production deployment is claimed. Contract Freeze v1 remains **DRAFT / NOT FROZEN**; Gate 0b remains closed by owner direction with open technical exceptions, not technically passed.

## Dated amendment — 2026-12-15 (EX-06..EX-10 implementation candidates; still DRAFT)

Owner decisions for EX-06..EX-10 were recorded in `docs/migrations/slint/decision-log.md` on 2026-12-15. Source candidates were prepared on `feat/slint-ex06-ex10-completion`:

- **C-09:** dedicated API fixture schema/validator/fixtures added (`shared/fixtures/api-fixture.schema.json`, `scripts/verify/validate-api-fixtures.mjs`, Worker fixture test). Diagnostics schema and SQL fixtures remain separate.
- **C-06/Q-14:** shared non-secret `preferences.json` schema v1 implemented (`client-composition::preferences`) with Admin/Desktop load-before-first-frame and explicit controls; Desktop generated i18n catalog added; 13 Persian placeholder values translated and owner-approved by exact diff. RTL/window-direction behavior is not claimed beyond existing Slint/Flexbox capability evidence.
- **C-02/EX-08:** tenant-scoped local read-only list queries (`ListMissions/Tasks/Conversations/Messages`) and Desktop adapter scope validation were added; no new backend routes.
- **C-08/C-10/EX-09:** isolated two-client composition test added (separate SQLite/keyring mock stores). Real OS keyring and live non-production Worker convergence remain unproven.
- **C-11/EX-10:** preview rollback/upgrade/uninstall/evidence scaffold added; unsigned preview labels retained.

This amendment records implementation candidates and evidence boundaries only. It does **not** freeze any contract, close Gate 0b technical exceptions, authorize deployment/release, or substitute hosted CI/manual platform acceptance.
