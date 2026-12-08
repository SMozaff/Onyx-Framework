# Desktop Slint cutover — decision proposals

**Status:** APPROVED FOR IMPLEMENTATION — not a contract freeze  
**Prepared:** 2026-12-08  
**Repository baseline:** `main` at `1ab2dc03ec4cbbf9db49e13625db2aaed966cdcd`  
**Authority:** The project owner approved all five recommended defaults on 2026-12-08.  
**Rule:** These approvals authorize implementation of the recommended defaults only. They do not authorize production deployment, D1 mutation, DNS changes, user-data migration, or a stable signed release. Items marked DEFERRED remain unresolved.

## 1. D-07 — OS-native notifications (S14)

### Source facts
- The Slint adapter subscribes to the active organization's event bus; events are best-effort broadcasts and a lagging subscriber must re-query authoritative state.
- The query registry exposes `ListNotifications` for the active session user.
- The command registry exposes `Acknowledge`.
- C-02 explicitly says the event-stream contract does not define D-07 notification UX or a new event schema.

### Proposal
1. Keep the S14 baseline as an in-app Notifications screen backed by `ListNotifications`.
2. Provide explicit refresh and per-notification acknowledge through the existing `Acknowledge` command.
3. Do not generate OS-native notifications in the first Slint cutover. Add them only in a separately scoped increment after event categories, timing, privacy/redaction, duplicate suppression, permission prompts, and platform behavior are approved.
4. Treat event-bus messages as invalidation hints only; re-query the authoritative notification collection after relevant events. Do not treat broadcast delivery as durable history.
5. Do not surface notification bodies or sensitive metadata in OS notification previews by default.

### Owner decision status
- **APPROVED — D-07a:** In-app-only notifications for the first cutover; native notifications are deferred.
- **DEFERRED — D-07b:** Native notification event categories, timing and privacy/preview policy are not required for this cutover.

**Recommendation:** Approve D-07a. This avoids inventing event semantics and keeps the initial cutover within already registered query/command contracts.

## 2. FILE-LOCAL-01 — Local file transport and filesystem behavior (S15)

### Source facts
- The Slint adapter's upload path reads a local path, then delegates bytes to the existing `FileUploadCoordinator`.
- The download path asks the same coordinator for content by content hash, then writes bytes to a caller-supplied destination.
- C-02 requires a 100 MiB limit, native path selection, persistence tests, OS path-permission tests, and explicitly says local-vs-relay transport semantics remain unresolved.
- The inspected Tauri UI used path-like text fields; the Slint migration requirement is to use native dialogs.

### Proposal
1. Keep the existing coordinator as the only upload/download authority; the UI must not implement an alternate direct-peer or filesystem-copy transport.
2. Enforce the documented 100 MiB maximum before reading the entire file into memory and again at the coordinator boundary if its API supports a bounded stream.
3. Use native open-file and save-file dialogs; never accept an arbitrary path typed into an unvalidated UI field as the only path-selection mechanism.
4. Upload one selected file per operation. Preserve the coordinator's returned content hash and upload outcome; do not infer a local/relay route.
5. Download only after the user selects a destination; write atomically via a temporary sibling file and rename only after a complete successful write, where the platform permits it.
6. Treat cancellation as a no-op, surface permission/I/O errors, and never broaden filesystem access beyond the selected path.
7. Keep the unresolved transport route unchanged until the owner selects Local, Relay, or a source-supported automatic policy.

### Owner decision status
- **APPROVED — FILE-LOCAL-01a:** Retain coordinator-managed transport; no direct local/P2P route.
- **APPROVED — FILE-LOCAL-01b:** Native dialogs, 100 MiB cap, per-file operation and atomic-download behavior.
- **DEFERRED — FILE-LOCAL-01c:** No direct local-transfer route is authorized or required for this cutover.

**Recommendation:** Approve 01a and 01b; defer 01c. The current source supports coordinator-mediated transfer but does not support a safe claim about direct local transfer semantics.

## 3. D-09 — Two-client Messaging test environment (S16)

### Source facts
- Messaging commands are registered for conversations, members, messages, reactions and connection requests.
- C-02 lists aggregate-by-ID queries for conversations and messages, but no general collection/list/search/paging query.
- The current Desktop source does not establish a two-client test account or environment.
- Event delivery is best-effort and must not be used as durable message history.

### Proposal
1. Build a deterministic integration harness with two isolated client compositions and two distinct device identities, connected to the same test organization and the same test Worker/API environment.
2. Give each client an independent SQLite data directory and independent session/keyring namespace; never share local DB files or tokens between clients.
3. Exercise create conversation, add member, post message, read by known message ID, edit, redact, add/remove reaction, and connection request transitions only where their exact registered payloads and handler contracts are verified.
4. Verify cross-client visibility by querying the second client after event notification and after reconnect; do not rely on event delivery alone.
5. Use disposable test organization data and non-production credentials. Do not run these flows against production D1.
6. Keep UI navigation limited to source-supported ID lookups until a collection query is actually registered.

### Owner decision status
- **APPROVED — D-09a:** Build the two-client isolated integration harness.
- **APPROVED — D-09b:** Use deterministic local integration tests as the interim environment until a dedicated non-production Worker organization and identities are available. Production D1 is excluded.

**Recommendation:** Approve 09a and use local deterministic tests until a dedicated non-production Worker test environment is available.

## 4. D-08 — Packaging and release (S18)

### Source facts
- S18 requires Windows installer and Linux packages from Slint binaries, tag-gated publishing, reuse of the icon set, and documented upgrade/uninstall/rollback/recovery.
- The decision log records Windows code signing availability, installer tool, and Slint release channel name as unresolved.
- No current source evidence in the inspected migration record establishes a signing certificate or approved installer technology.

### Proposal
1. Produce unsigned, clearly marked preview artifacts first; do not represent them as production-ready or trusted installers.
2. Use GitHub tag-gated release publishing only after all platform build/test jobs and the security/license gate pass.
3. Keep release channels explicit (for example, `preview` and `stable`) and never promote automatically from a CI build.
4. Generate Windows and Linux packages from the Slint binaries with reproducible version metadata, checksums, and an SBOM.
5. Document upgrade, uninstall, data preservation, rollback and recovery before the first stable release.
6. Require signing before a Windows stable release. Do not invent a certificate, signing identity, or secret.
7. Do not remove the last Tauri release artifact; retain it as a rollback/reference release while the Slint stable release is proven.

### Owner decision status
- **APPROVED — D-08a:** Unsigned preview artifacts only; stable Windows distribution is prohibited until signing is available.
- **DEFERRED — D-08b:** Installer technology remains unselected; current preview artifacts are raw binaries.
- **DEFERRED — D-08c:** Signing-certificate availability and control remain unconfirmed.
- **DEFERRED — D-08d:** Stable release-channel naming and promotion authority remain unresolved. The `slint-preview-*` tag prefix is used only for explicitly unsigned prereleases.

**Recommendation:** Approve 08a; choose installer technology and release channels after checking the actual distribution requirements. Do not infer signing availability.

## 5. S17 — Animation and reduced motion

### Source facts
- The migration record lists S17 as an animation layer for login visuals and transitions.
- U-10 records the conservative behavior that an unknown reduced-motion setting means reduced motion.
- The visual design is explicitly owner-specified and must not be invented by an implementer.
- Manual questions remain for live OS motion-setting updates, Windows fallback, Persian placeholder alignment and focus-ring behavior.

### Proposal
1. Keep all functional screens fully usable with animations disabled.
2. Treat unknown/unavailable OS reduced-motion state as reduced motion.
3. Do not introduce decorative login artwork, animated branding, or new motion language without an approved visual specification.
4. Until that specification exists, implement only functional state changes and native Slint transitions that do not add motion beyond the platform's standard behavior.
5. Add a runtime preference/OS setting integration only after its source contract and cross-platform behavior are defined.
6. Record manual checks for keyboard focus, focus visibility, Persian placeholder alignment, IME composition, RTL layout and Windows reduced-motion behavior.

### Owner decision status
- **APPROVED — S17a:** No custom animation before an approved visual specification; unknown reduced-motion state means reduced motion.
- **DEFERRED — S17b:** Animated login artwork and motion language require a separate owner-approved specification.

**Recommendation:** Approve 17a and defer custom animation until an actual visual specification is supplied.

## 6. Cutover controls that remain mandatory

These proposals do not waive:
- Real OS-keyring round-trip and restart/revocation evidence for Desktop.
- Admin memory-only session lifecycle evidence.
- Windows/Linux/macOS build and GUI smoke coverage; macOS is not established by the current CI evidence.
- Persian-speaker review, IME/RTL, accessibility and keyboard-navigation checks.
- Contract Freeze v1 reconciliation and accurate decision attribution.
- A complete Slint release candidate, tagged release, rollback plan and evidence-based release approval.
- A final dependency/source audit proving no Tauri runtime, Tauri plugin, React shell, frontend package or Tauri-specific build configuration remains in active source/build/release paths.

**No production Worker deployment, D1 mutation, DNS change or user-data migration is part of this proposal document.** The application cutover should preserve the existing Worker/D1 service contract and existing user data.

## Owner approval — 2026-12-08

The project owner approved all five recommended defaults for implementation:

- **D-07:** In-app notification inbox using the registered `ListNotifications` query and `Acknowledge` command; defer OS-native notifications.
- **FILE-LOCAL-01:** Use the existing coordinator-managed upload/download path; enforce the 100 MiB limit; use native file dialogs and explicit path access; do not introduce direct peer-to-peer transfer.
- **D-09:** Implement a two-client integration harness with independent client compositions, device identities, SQLite data directories and session/keyring namespaces. Use deterministic local integration tests until a dedicated non-production Worker test environment is available; never use production D1 for these tests.
- **D-08:** Permit clearly labelled unsigned preview artifacts only. Stable Windows distribution remains blocked until a valid signing certificate and approved installer/release channel are available. Tag-gated release, checksums, SBOM and upgrade/uninstall/rollback documentation are required.
- **S17:** Keep functional UI usable with custom animation disabled; unknown reduced-motion state means reduced motion; defer custom login artwork and motion language until an approved visual specification exists.

This approval authorizes implementation of these defaults. It does not approve production Worker deployment, production D1 mutation, DNS changes, user-data migration, or a stable signed release. Those operations retain their separate authorization and evidence requirements.
