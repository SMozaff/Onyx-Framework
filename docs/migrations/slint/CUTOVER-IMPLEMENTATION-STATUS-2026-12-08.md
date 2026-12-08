# Slint Cutover Implementation Status — 2026-12-08

**Branch:** `feat/desktop-s13-approvals-and-cutover-decisions`  
**Base:** `main`  
**Owner decision:** The five recommended defaults in `CUTOVER-DECISION-PROPOSALS-2026-12-08.md` are approved for implementation.

This is an implementation status record, not a runtime parity certificate or release approval.

## Approved implementation defaults

- **D-07:** In-app notification inbox, explicit refresh and `Acknowledge`; no OS-native notification integration in this increment.
- **FILE-LOCAL-01:** Existing coordinator-managed transfer path, native file dialogs, 100 MiB upload cap, explicit user-selected filesystem paths, no direct peer-to-peer route.
- **D-09:** Two isolated client instances for integration work; use local deterministic test infrastructure until a dedicated non-production Worker environment is available. Production D1 is excluded.
- **D-08:** Unsigned preview artifacts only. No stable Windows distribution before valid signing is configured. Installer technology and release-channel naming remain open.
- **S17:** No custom animation before an approved visual/motion specification. Unknown reduced-motion preference resolves to reduced motion.

## Implemented in this branch

### S13 — Approvals

- ID-based task lookup through the registered `GetTask` query.
- Only `Submitted` tasks are offered for review.
- `ApproveTask` and `RejectTask` use the active session identity and loaded expected version.
- Rejection requires a reason; the task is queried again after a successful decision.

### S14 — Notifications

- In-app inbox uses the registered `ListNotifications` query scoped to the active session user.
- Organization-filtered event-bus notifications are treated only as invalidation hints; the inbox is re-queried from the authoritative local replica after matching notification events.
- Explicit refresh is also available.
- `Acknowledge` re-reads the inbox, obtains the current version and lifecycle epoch, dispatches through the session-bound adapter, and refreshes the inbox.
- OS-native notifications are intentionally not implemented.

### S15 — Files

- Native open/save dialogs are used; paths are not typed into Slint.
- Uploads go through the existing `FileUploadCoordinator`; the host checks the file size before reading and bounds the read to 100 MiB + 1 byte. The coordinator independently rejects oversized byte slices before creating a `FileAsset`, avoiding an orphan aggregate. The existing domain also validates `StartUpload` and `CreateVersion`.
- Downloads require the file asset ID and content hash, re-query the asset, require Active status, require the current session user in the asset access list, and require the hash to be a recorded version. Returned bytes are checked against the recorded SHA-256 hash and rejected if oversized before writing. Downloads use a same-directory temporary file and atomic hard-link creation as a no-clobber finalization step; if the filesystem does not support hard links, the operation fails closed rather than overwriting a destination. Temporary files are cleaned up on errors. The current coordinator API materializes the blob before the host can check its returned length; it does not expose a bounded streaming reader.
- File assets can be loaded by ID; version hashes/sizes are displayed.
- Grant/revoke access, quarantine and archive commands use the loaded file version/lifecycle epoch.
- No direct peer-to-peer transport or invented Local route was added.

### S16 — Messaging and Connections

- ID-based conversation creation/lookup, member addition, message posting/lookup/edit/redact/reactions, and connection request send/lookup/accept/decline/revoke are wired through the registered query/command adapter. SubTeam creation and member addition verify parent Supergroup type and membership from the local parent aggregate; the UI cannot assert the membership boolean.
- The UI explicitly states that no collection/list query exists; it does not invent conversation lists or a scrolling message thread.
- A local two-client isolation/reconnect harness baseline now creates independent AppState instances, SQLite pools, replica/device identities and blob directories, and verifies that one client's local aggregate does not leak into the other after reconnect. Cross-client visibility after event delivery/re-query remains unverified because the local fixture has no Worker pull/sync server.

### S17 — Motion

- No custom login artwork or motion language is introduced by this branch.
- Functional screens remain usable without custom animation.
- OS motion preference readers and live-update behavior are not expanded here; the approved unknown-state fallback remains reduced motion.

### S18 — Preview packaging

- Added `.github/workflows/slint-preview.yml` to build Desktop and Admin Slint binaries for Linux and Windows on relevant pull requests and on `slint-preview-*` tags. Tag pushes publish unsigned GitHub prereleases only after the platform builds pass.
- Each platform artifact carries source/target metadata, SHA-256 checksums and a CycloneDX 1.5 SBOM generated from `cargo metadata --locked`.
- A `slint-preview-*` tag creates a GitHub prerelease only after both platform build/test and advisory/license gates pass. Artifacts are raw unsigned binaries, not installers.
- Preview Desktop and Admin binaries compile with `https://api.example.invalid` as the safe default; a runtime `ONYX_API_ORIGIN` override can point to a dedicated non-production Worker. Production D1 and credentials are not for preview tests.
- Stable `v*` releases exclude Desktop/Admin. Windows signing, installer technology and stable channel naming remain unresolved.
- Installer format, release-channel naming, and signing-certificate availability remain unresolved and must not be inferred.

## Additional parity gap identified

The retired Desktop React host exposed an EN/FA language switcher and used the shared localization catalog. The current Desktop Slint UI still contains hard-coded English labels and has no locale selector; the localization generator now targets the web/mobile React clients and Admin Slint, not Desktop Slint. Therefore Desktop EN/FA localization and RTL layout parity are **not implemented**. This must be addressed before claiming full Desktop feature parity or production cutover acceptance. Persian/IME/RTL review is not a substitute for implementing the missing locale path.

## Not claimed

- No Slint GUI runtime, manual Persian/IME/RTL/accessibility, or physical OS-keyring round-trip verification is claimed.
- macOS build/package coverage is not present in the new preview workflow.
- D-09 has a deterministic local two-client isolation/reconnect harness covering local conversation creation, message posting and re-query persistence on separate SQLite stores. End-to-end cross-client event delivery and synchronized aggregate visibility are not implemented or verified.
- Cargo.lock was regenerated after removal of the Tauri workspace members; the regenerated lock contains no Tauri packages or legacy shell package entries. Latest PR workflow runs for the current branch head are queued; no current-head compile/test results are available yet.
- No production Worker deployment, D1 mutation, DNS change, user-data migration, or stable release is included.

## Cutover sequencing

The legacy Tauri/React shell trees and the retired `deploy/docker/desktop-shell.Dockerfile` have been removed from the implementation branch. Workspace membership, Cargo.lock, CI, security, debug/release workflows, Dependabot, i18n generation, route-contract tests and the Team 8 static Dockerfile inventory have been reconciled. `scripts/verify/verify_slint_only_cutover.sh` checks the retired shell directories, Tauri configs, active Tauri references, Tauri-family Cargo graph/lock entries and retired desktop Dockerfile. Historical migration/audit documents and the existing Admin branding asset remain as records/assets, not active Tauri build paths. The backend Worker, D1, sync relay and Supabase service integrations are preserved.
