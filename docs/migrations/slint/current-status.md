# Slint migration — current status

## Contents

- [1. Governance](#1-governance)
- [2. Source implementation](#2-source-implementation)
- [3. Remaining work and acceptance](#3-remaining-work-and-acceptance)
- [4. Approved scope exclusions](#4-approved-scope-exclusions)
- [5. Evidence and historical records](#5-evidence-and-historical-records)
- [6. Status vocabulary](#6-status-vocabulary)
- [7. Original blocker identifiers](#7-original-blocker-identifiers)

**Document ID:** ONYX-MIG-SLINT-STATUS  
**Reviewed:** 2026-12-10  
**Source baseline:** [`34a5be81bc32`](https://github.com/SMozaff/Onyx-Framework/commit/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f)

**Status:** Active implementation record; not release acceptance.

## EX-05 candidate update (2026-12-12)

The EX-05 corrective candidate is being prepared on `feat/ex05-error-contracts` and remains unaccepted. The current source changes add shared Admin Worker error classification for profile/import/export and mobile-access calls, localized Persian concurrency and feature-unavailable messages, Worker route-level R-17 coverage, and a separate EX-04 relay cancellation fix. The detailed requirement-to-evidence matrix and verification limits are in the [execution register](execution-register.md#ex-05-corrective-candidate--2026-12-12).

The Worker suite passed locally (17 files; 270 tests passed, one existing TODO), including 45 route-completeness cases and three R-17 behavior cases. I18n synchronization validation passed. Rust formatting, compilation, Clippy, and Rust tests have not been run locally because Cargo and rustfmt are unavailable. The exact pushed head still requires hosted required-check verification; this candidate does not close C-01/C-02/C-03, authorize deployment, or freeze the contract.

## 1. Governance

Gate 0b was closed by owner direction on 2026-12-07 with open technical exceptions. The owner separately authorized removal of Tauri on 2026-12-08, as recorded in the [decision log](decision-log.md) and [original master record](https://github.com/SMozaff/Onyx-Framework/blob/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f/docs/migrations/slint/MASTER-MIGRATION-RECORD.md). This resolves the apparent conflict with the earlier preservation instruction. Contract Freeze v1 remains [DRAFT / NOT FROZEN](../../slint/CONTRACT_FREEZE_V1.md). No production deployment, D1 mutation, DNS change, data migration or stable release is authorized by those decisions.

## 2. Source implementation

| Area | Observed state | Outstanding |
|---|---|---|
| Tauri retirement | Legacy Admin/Desktop trees absent; Slint-only workspace and cutover guard present | Maintain guard; do not infer release acceptance |
| Native Admin | Authentication, users, organizations, policies, legal holds, mobile policy, profiles/import/export, EN/FA | Live lifecycle, contract and platform verification |
| Native Desktop | Shell, shared desktop-session, login/password/logout, mission/task lookup/create, approvals, notifications, files, messaging/connection commands | Full UX and integration evidence; EN/FA and RTL implementation |
| Messaging / sync | ID-based operations, local isolation/reconnect baseline reported | Collection/history contracts and remote convergence unverified |
| Packaging | Unsigned Linux/Windows preview workflow; stable release excludes Slint clients | Installer, signing, channel, upgrade/rollback, macOS evidence |
| Security / CI | PR #567 merged to update yanked Serde and Debian runtime | Required current-head checks and security disposition must be verified; merge is not a test result |

Source: [workspace](../../../Cargo.toml), [Desktop host](../../../crates/bins/desktop-slint/src/main.rs), [Admin host](../../../crates/bins/admin-slint/src/main.rs), [cutover guard](../../../scripts/verify/verify_slint_only_cutover.sh), [preview](../../../.github/workflows/slint-preview.yml), [stable release](../../../.github/workflows/release.yml), [PR #567](https://github.com/SMozaff/Onyx-Framework/pull/567). The source assessment derives from the preceding audited baseline and current tree; no GUI or production test is claimed.

## 3. Remaining work and acceptance

See the [contract reconciliation and prioritized execution register](execution-register.md) for source-backed defects, decision dependencies and acceptance tests. CI run [48508741314](https://github.com/SMozaff/Onyx-Framework/actions/runs/48508741314) passed security/check/i18n/native UI evidence but failed source-contracts and merge-gate due to the relocated decision ledger. The verifier path correction is included with the execution register; fresh CI evidence is required.

| ID | Work | State |
|---|---|---|
| SL-R01 | Current CI, security/advisory/license evidence | Open |
| SL-R02 | Reconcile outstanding contracts C-01/C-02/C-03/C-06/C-07/C-08/C-09/C-11, Q-14, R-17; obtain freeze | Open |
| SL-R03 | Desktop EN/FA catalog, locale switching, RTL/IME | Open |
| SL-R04 | Real OS keyring, restart/revocation, Admin memory-only lifecycle | Open |
| SL-R05 | Dedicated non-production Worker and two-client event delivery/re-query convergence | Open |
| SL-R06 | Operator-facing collection/navigation UX; approve missing query contracts before implementing | Open |
| SL-R07 | Filesystem/platform tests and bounded download reader assessment | Open |
| SL-R08 | Linux/Windows/macOS GUI, accessibility, Persian review | Open |
| SL-R09 | Installers, signing, stable channel, rollback/upgrade/uninstall, release approval | Open |

## 4. Approved scope exclusions

See [December 8 decisions](CUTOVER-DECISION-PROPOSALS-2026-12-08.md): OS-native notifications, direct P2P transfer and custom animation are deferred; preview only. Unknown motion preference resolves to reduced motion. The existing Slint keyring namespace is retained. The former Tauri coexistence requirement is superseded by the owner-authorized removal, not by a successful coexistence test.

## 5. Evidence and historical records

- [Decision log](decision-log.md) — dated owner decisions; later dispositions control.
- [Gate 0b closure](GATE-0B-CLOSURE-2026-12-07.md) — administrative closure and exceptions.
- [Execution plan](bound-execution-plan.md) — historical requirements; later decisions supersede sequencing.
- [Original master record](https://github.com/SMozaff/Onyx-Framework/blob/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f/docs/migrations/slint/MASTER-MIGRATION-RECORD.md) — original detailed blocker IDs, evidence and amendments, preserved immutably.
- [December 8 implementation record](https://github.com/SMozaff/Onyx-Framework/blob/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f/docs/migrations/slint/CUTOVER-IMPLEMENTATION-STATUS-2026-12-08.md) — branch-era detailed implementation evidence.
- [Admin parity matrix](admin-parity-matrix.md) — historical source mapping, not live certification.

## 6. Status vocabulary

Implemented means source present; tested means named test passed on a named baseline; accepted means applicable evidence and owner approval recorded. Do not equate any of these states. Percentage estimates are not acceptance evidence.

## 7. Original blocker identifiers

Preserve original IDs for cross-reference; SL-R numbers are navigation groupings, not replacements or closures. See the [original detailed register](https://github.com/SMozaff/Onyx-Framework/blob/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f/docs/migrations/slint/MASTER-MIGRATION-RECORD.md#5-unified-blocker-register) for exact evidence and assigned roles.

| Original ID | Current tracking |
|---|---|
| FILE-ROUTE-01 | Route decisions preserved in ledger; verify implementation and acceptance |
| G0B-01 | Administrative closure recorded; technical freeze remains open |
| G0B-02 | Open or unverified; consult original acceptance criteria |
| G0B-03 | Open or unverified; consult original acceptance criteria |
| G0B-04 | SL-R04; Tauri coexistence superseded |
| G0B-05 | Open or unverified; consult original acceptance criteria |
| G0B-06 | Open or unverified; consult original acceptance criteria |
| G0B-07 | Open or unverified; consult original acceptance criteria |
| G0B-08 | Open or unverified; consult original acceptance criteria |
| G0B-09 | Open or unverified; consult original acceptance criteria |
| G0B-10 | Open or unverified; consult original acceptance criteria |
| G0B-11 | Open or unverified; consult original acceptance criteria |
| G0B-12 | Open or unverified; consult original acceptance criteria |
| G0B-13 | SL-R01; current evidence required |
| G0B-14 | SL-R01; current evidence required |
| DEP-01 | SL-R01; current evidence required |
| DEP-02 | SL-R01; current evidence required |
| I18N-FA-01 | Open or unverified; consult original acceptance criteria |
| FILE-LOCAL-01 | Approved implementation default; coordinator source present; SL-R07 verification remains |
| DOC-BOUND-01 | Plan exists at canonical repository path; review/approval still outstanding |
| DEPLOY-01 | Open or unverified; consult original acceptance criteria |
| I18N-DOC-01 | Open or unverified; consult original acceptance criteria |

## EX-06..EX-10 implementation candidate (2026-12-15)

Owner-approved EX-06..EX-10 implementation candidates were prepared on `feat/slint-ex06-ex10-completion` (see [execution register](execution-register.md#ex-06ex-10-owner-approved-implementation-candidate-2026-12-15) and [decision log](decision-log.md#owner-decisions-for-remaining-execution-register-stages--2026-12-15)). Source now includes: C-09 dedicated API fixture schema/validator/fixtures; Q-14 non-secret per-app preference store with Admin/Desktop wiring and generated Desktop i18n catalog; 13 Persian placeholder translations with 6 intentional identical keys retained; tenant-scoped local list query handlers/adapter scoping and Desktop list/select UI over local replica; isolated two-client composition/keyring-mock regression test; EX-10 preview rollback/upgrade/uninstall evidence scaffold.

This is not acceptance. Hosted CI for the pushed revision, real OS keyring/manual non-production Worker evidence, GUI accessibility/Persian/RTL/platform evidence, signing/installer/channel/stable release decisions, and Contract Freeze remain outstanding.
