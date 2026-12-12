# C-02 — Desktop Slint host adapter contract

**Status:** Source-derived implementation contract for S10; not a freeze of unresolved domain contracts.  
**Source baseline:** `main` at `ceea9a27657d2fc00edc930200360fddffa6ced7` (2026-12-07).  
**Purpose:** document the native Slint host boundary from the current Tauri host, Slint adapter, and shared client-composition registries before implementing operational UI.

## 1. Ownership and security boundary

- Rust owns `SlintComposition`, `SessionAuthority`, the OS-keyring adapter, SQLite, `AppState`, the command/query registries, event bus, sync agent, and file coordinator.
- Slint receives non-secret presentation data only. Access/refresh tokens, passwords after submission, keyring values, and bearer headers must never be exposed as Slint properties or view-model fields.
- The active session is authoritative for user, organization, device, and server identity. UI-provided identity values must not override those values.
- The Slint `DesktopCommandQueryAdapter` is the enforcement boundary: it checks command actor user/org/device and target organization against the active session; it checks local aggregate tenant ownership before dispatch; `ListNotifications` is restricted to the active session user.
- Do not add a parallel command model or dispatch directly to domain handlers from the UI.

## 2. Command request / response

### UI-to-host callback

`command-requested(request_id: string, envelope_json: string)`

The JSON string must deserialize as `platform_contracts::CommandEnvelope<serde_json::Value>`. The envelope fields are the Rust contract fields:

- `command_id`, `operation_id`, `command_type`, `schema_version`
- `target` (aggregate id, type, organization id)
- `expected_version`, `expected_lifecycle_epoch`, `expected_authority_epoch`
- `actor` (user id, device id, organization id)
- `authority_proof`
- `issued_at`, `vector_clock`, `correlation_id`, `causation_id`
- `payload`

The UI must construct the canonical envelope using the existing shared contract/view-model helpers. It must not synthesize missing epochs, authority proofs, actor identity, or concurrency values. If a required source is unavailable, the action is unavailable rather than sending a guessed envelope.

### Host-to-UI response

The `adapter-response` property receives JSON:

- success: `{ request_id, ok: true, result }`
- failure: `{ request_id, ok: false, error }`

The request id correlates concurrent requests. Error strings are display diagnostics; UI behavior must not infer authorization or concurrency policy from free-form text.

### Registered command types

The current `AppState` registry contains these command types (exact source names):

- Mission: `CreateMission`, `CreateBlueprintRevision`, `SubmitBlueprint`, `RequestApproval`, `RejectApproval`, `ActivateMission`, `PauseMission`, `OperationalHaltMission`, `ResumeMission`, `RestartMission`, `TriggerReview`, `CloseMission`, `ArchiveMission`, `CancelMission`.
- Task: `CreateTask`, `MarkReady`, `AssignOwner`, `ChangePriority`, `AddDependency`, `StartTask`, `PauseTask`, `BlockTask`, `ResumeTask`, `UnblockTask`, `SubmitCompletion`, `RejectTask`, `ApproveTask`, `CloseTask`, `ReopenTask`, `CancelTask`.
- Conversation: `CreateConversation`, `AddMember`, `ArchiveConversation`.
- Message: `PostMessage`, `EditMessage`, `RedactMessage`, `AddReaction`, `RemoveReaction`.
- File asset/upload: `CreateFileAsset`, `CreateVersion`, `GrantFileAccess`, `RevokeFileAccess`, `QuarantineFile`, `ArchiveFile`, `StartUpload`, `AppendChunk`, `FinalizeUpload`.
- Policy/legal hold: `CreatePolicy`, `CreatePolicyVersion`, `PublishPolicyVersion`, `EvaluatePolicy`, `RegisterViolation`, `RetirePolicy`, `ApplyLegalHold`, `ReleaseLegalHold`.
- Connections/notifications: `SendConnectionRequest`, `AcceptConnectionRequest`, `DeclineConnectionRequest`, `RevokeConnectionRequest`, `Acknowledge`.

Registration does not prove that a UI flow, payload schema, authorization condition, or backend deployment is ready. Each screen must use the matching domain command contract and existing handler semantics.

## 3. Query request / response

### UI-to-host callback

`query-requested(request_id: string, query_type: string, target_id: string)`

- `target_id` is a string containing the canonical Serde wire form of `ObjectId`: a bare JSON array of exactly 16 byte values (for example, `[12,34,...]`). It is not a UUID string. This matches the Tauri frontend's `Id16` definition in `desktop-shell/ui/src/types/onyx.ts`.
- The Slint host parses the array into `platform_kernel::ObjectId` in Rust, then dispatches `QueryEnvelope { query_type, target_id }` through `QueryRegistry`.
- Response uses the same `adapter-response` success/error envelope and request correlation as commands.

### Registered query types

The current `QueryRegistry` registers:

`GetMission`, `GetTask`, `GetConversation`, `GetMessage`, `GetFileAsset`, `GetUploadSession`, `GetPolicy`, `GetLegalHold`, `GetConnectionRequest`, `GetNotification`, `ListNotifications`.

These are aggregate-by-id queries except `ListNotifications`, which returns the active user's notification collection. The current registry does **not** provide general list/search/filter/paging projections for missions, tasks, conversations, files, or approvals. Do not invent those query types or represent aggregate-by-id as a collection endpoint.

## 4. Event stream

- Host subscription: `DesktopCommandQueryAdapter::subscribe_events()`.
- Subscription filter is the active session's organization id and all event types.
- Each event is a JSON `DomainEventEnvelope`-shaped value. Tenant filtering reads `audit_metadata.tenant_isolation_key`; event names are in `event_type`.
- Event delivery is best-effort broadcast. A lagging subscriber may miss intermediate events; affected screens must re-query authoritative local state after a notification rather than treating events as durable history.
- Event subscriptions must be scoped to the current session and stopped/replaced on logout or session replacement.
- This contract records the existing event bus shape; it does not define D-07 notification UX or a new event schema.

## 5. Sync status

The existing `SyncAgent::status()` snapshot serializes:

- `online: bool`
- `pending_outbox_count: u64`
- `open_conflict_count: usize`
- `last_sync_attempt: Option<Timestamp>`
- `last_sync_result: Option<String>`

The S10 shell polls the snapshot every 5 seconds. A transient adapter failure must not erase the last successfully displayed status. The shell must not claim a successful sync merely because the local app is authenticated.

## 6. File operations boundary

The adapter exposes Rust methods for upload and download through the existing `FileUploadCoordinator`. The current Slint UI does not yet expose native file dialogs or a complete file screen. S15 must implement the specified 100 MiB limit, native path selection, persistence, OS path permissions, and error states. Local-vs-relay file transport semantics remain unresolved (FILE-LOCAL-01); do not implement a guessed direct-transfer route.

## 7. Shell navigation parity source

The current Tauri Desktop `MainLayout` registers exactly eight primary destinations:

1. Overview / Dashboard (`/`)
2. Missions (`/missions`)
3. Tasks (`/tasks`)
4. Approvals (`/approvals`)
5. Messaging (`/messaging`)
6. Files (`/files`)
7. Notifications (`/notifications`)
8. Settings (`/settings`)

The S10 Slint shell uses these eight destinations. This is navigation parity only; individual operational screens are delivered in S11–S16.

## 8. Explicit gaps and non-decisions

- Dashboard and Settings details remain D-06-dependent (S11).
- Live notification behavior remains D-07-dependent (S14).
- Messaging/connections details remain D-09-dependent (S16).
- Mission/task list projections are not currently registered. S12 implements only the source-confirmed ID lookup, aggregate detail, create, and Task Mark Ready flows; it does not add or simulate a collection/list query.
- Approval actions must preserve expected version and session actor context; only submitted tasks are reviewable per the migration source.
- No production cutover, deployment, D1 mutation, or Tauri removal is authorized by this adapter contract.


## Cutover amendment — 2026-12-08

The Tauri Desktop host and React frontend referenced in the original source baseline have been removed from PR #557's implementation branch. This document's Tauri-derived source descriptions remain historical evidence only.

Current implementation details for S13–S16:

- The Slint UI sends typed callback values. Rust validates ObjectIds, reads the active session, loads expected aggregate versions/lifecycle epochs, constructs command envelopes and dispatches through `DesktopCommandQueryAdapter`.
- S13 Approvals uses `GetTask`, `ApproveTask` and `RejectTask`.
- S14 Notifications uses `ListNotifications` and `Acknowledge`, with explicit refresh and organization-filtered event-bus invalidation hints that trigger a fresh query.
- S15 Files uses the existing coordinator and `GetFileAsset`, plus the registered access/quarantine/archive commands. Native dialogs supply local paths; uploads are capped at 100 MiB.
- S16 Messaging/Connections uses registered ID-based queries and commands. The registry does not expose a conversation/message collection query; no list or scrolling thread is fabricated.
- No new backend query, route or domain command was introduced by these screens.

The current adapter and host source are `crates/bins/desktop-slint/src/adapter.rs`, `crates/bins/desktop-slint/src/main.rs`, and `crates/bins/desktop-slint/ui/main.slint`. The branch also includes a local two-client isolation/reconnect test baseline, but not cross-client event delivery or synchronized visibility.

**Status:** C-02 remains a source-derived implementation contract, not a frozen contract or runtime parity certificate. CI, GUI runtime, OS-keyring, localization, accessibility and platform evidence remain separate acceptance requirements.

## 9. EX-05 current adapter map — Admin Slint

**Status:** Source map for the EX-05 candidate. The HTTP route contract is separate from the native Rust/Axum router. Worker route behavior is specified in [`docs/production/api-contract.md`](../../production/api-contract.md); Admin calls below target the configured Cloudflare Worker origin.

| Admin screen / module | Adapter operations and Worker routes | Authority and mapping boundary |
|---|---|---|
| Authentication (`auth.rs`, `main.rs`) | Sign-in `POST /api/auth/login`; demand-driven refresh `POST /api/auth/refresh`; bounded best-effort revoke `POST /api/auth/logout`; first-login password change through `/api/auth/password`. | Admin session remains memory-only. Protected calls obtain a token through the active generation; stale UI callbacks are discarded. Refresh is serialized and is not replayed after uncertain single-use token consumption. |
| Users (`users.rs`) | List/create staff, class, reporting parent, activate/deactivate, password reset through `/api/admin/users` and its `:id` actions. | Worker enforces organization-admin role and tenant scope. Staff creation preserves the one-time workbook / uncertain outcome distinction. |
| Organizations and organization admins (`orgs.rs`) | List/create/rename/toggle organizations; tenant-filtered admin listing and admin creation; reactivation/deactivation. Routes under `/api/allfather/organizations`, `/api/allfather/admins`, and the All-Father account deactivation route. | All-Father-only calls use the All-Father session. List DTO and creation DTO are intentionally distinct; listing includes and validates tenant/timestamps, creation validates the `201` flags/role/tenant and does not fabricate timestamps. |
| Profiles and import/export (`profiles.rs`) | `GET /api/profiles`, `PUT /api/admin/profiles`, `POST /api/admin/profiles/import`, `GET /api/admin/profiles/export`. | Worker authorizes organization scope. Import/export reports are treated as sensitive in-memory file data; save operations use generation checks. |
| Mobile access (`settings.rs`) | `GET` and `PUT /api/admin/mobile-access`; PUT carries the projection's `expected_version`. | Worker checks organization-admin authority and optimistic version. The adapter rejects invalid version ranges and does not invent a missing expected version. |
| Policies (`policy.rs`) | List/detail via `GET /api/query`; creation via `POST /api/admin/policies`; lifecycle/evaluation via `POST /api/command`. | Query results must provide version/lifecycle/authority values before a mutation is enabled. Policy creation retains its idempotency key for the same action; lifecycle commands are not retried on conflict. |
| Legal holds (`legal_hold.rs`) | List/detail via `GET /api/query`; apply via `POST /api/admin/legal-holds`; release via `POST /api/command`. | Tenant scope comes from the signed-in session. Apply keeps the user action's idempotency key; release requires the observed concurrency values. |

All network response interpretation above uses `policy::check` for shared flat/nested Worker errors. `401` and `403` remain authoritative; known concurrency codes map to typed local errors; `501 ROUTE_NOT_MIGRATED` is feature-unavailable; unknown/malformed response bodies stay generic. The stable code is not replaced by translated text. Exact EN/FA Admin presentation is in `shared/i18n/{en,fa}.json`; Desktop has a separate local error model and no completed canonical Desktop error catalog.

This matrix maps source paths and modules; it does not claim that every response path has a dedicated per-endpoint behavioral test, that native UI runtime behavior has been exercised, or that Worker routes are deployed at a particular revision.
