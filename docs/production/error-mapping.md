# Typed error mapping (C-03)

**Status:** Source-reconciled for EX-05 candidate; not a frozen contract. Owner approved the Rust/Worker category direction on 2026-10-29. Worker source pin: [`d79d5870`](https://github.com/SMozaff/Onyx-Framework/commit/d79d587033cc1ad84c4ff1cb369cff5980129bf7). Admin consumer changes are on PR #577 and require the exact final CI revision before acceptance.

## Sources

- Rust protocol: `crates/kernel/platform-contracts/src/error.rs` (`DomainError::category`, `retryability`). Guarded by tests, including `retryability_mapping_matches_ruling_table`.
- Worker: `deploy/cloudflare/edge-gateway/src/index.ts`. Each error response carries `error`, `category`, and `retryability`.

## Protocol values

| Field | Rust protocol | Worker also emits |
|---|---|---|
| `category` | `DOMAIN`, `AUTHORITY`, `CONCURRENCY` | `VALIDATION`, `INFRASTRUCTURE` |
| `retryability` | `RETRYABLE`, `NON_RETRYABLE` | `TRANSIENT` |

## Rust mapping

| Code | Category | Retryability |
|---|---|---|
| `INVALID_TRANSITION` | DOMAIN | NON_RETRYABLE |
| `UNAUTHORIZED` | AUTHORITY | NON_RETRYABLE |
| `VERSION_CONFLICT` | CONCURRENCY | RETRYABLE |
| `EPOCH_CONFLICT` | CONCURRENCY | RETRYABLE |
| `NOT_FOUND` | DOMAIN | NON_RETRYABLE |
| `ALREADY_EXISTS` | DOMAIN | NON_RETRYABLE |
| `INVALID_ARGUMENT` | DOMAIN | NON_RETRYABLE |
| `CONFLICT_PENDING` | DOMAIN | RETRYABLE |

## Worker mapping (observed in source)

- The Worker uses route-specific envelopes. Common fields are `error`, `category`, and `retryability`; command/query envelopes and selected success/error bodies are nested or otherwise route-specific. Callers must validate the route's actual schema.
- Categories observed in the Worker include `AUTHORITY`, `DOMAIN`, `VALIDATION`, `CONCURRENCY`, `INFRASTRUCTURE`, and `FEATURE_UNAVAILABLE`.
- Retryability values include `NON_RETRYABLE`, `RETRYABLE`, and `TRANSIENT`. These are descriptive contract metadata, not permission for an adapter to replay an arbitrary mutation. In particular, single-use refresh tokens and uncertain staff/org-admin creation outcomes are not replayed.
- The dispatch fallback is HTTP `501` with stable code `ROUTE_NOT_MIGRATED`, category `FEATURE_UNAVAILABLE`, and non-retryable metadata. It is an unavailable feature, never a successful response.

### Backend accounts codes (2026-11-01)

| Code | HTTP | Category | Retryability | Where |
|---|---|---|---|---|
| `PASSWORD_CHANGE_REQUIRED` | 409 | AUTHORITY | NON_RETRYABLE | Any gated route while `must_change_password` is set |
| `CURRENT_PASSWORD_INCORRECT` | 403 | AUTHORITY | NON_RETRYABLE | `POST /api/auth/password` |
| `PASSWORD_UNCHANGED` | 400 | DOMAIN | NON_RETRYABLE | `POST /api/auth/password` |
| `INVALID_PASSWORD_CHANGE` | 400 | DOMAIN | NON_RETRYABLE | `POST /api/auth/password` |
| `PASSWORD_CHANGE_UNAVAILABLE` | 503 | INFRASTRUCTURE | TRANSIENT | `POST /api/auth/password` |
| `INVALID_STAFF_ROW` | 400 | DOMAIN | NON_RETRYABLE | Single creation (`messages` lists the column problems) |
| `EMAIL_EXISTS`, `ACCOUNT_ID_CONFLICT` | 409 (`USER_EXISTS`) | DOMAIN | NON_RETRYABLE | Single creation |
| `PARENT_NOT_FOUND` | 404 | DOMAIN | NON_RETRYABLE | Single creation |
| `ID_SEQUENCE_EXHAUSTED` | 409 | DOMAIN | NON_RETRYABLE | Single creation (more than 9999 staff IDs in one organization and year) |
| `STAFF_CREATE_UNAVAILABLE` | 503 | INFRASTRUCTURE | TRANSIENT | Single creation |
| `IMPORT_MISSING_COLUMN` | 400 | DOMAIN | NON_RETRYABLE | Import (`column` names the missing column) |

Import row results are not HTTP errors. They appear in the creation report's `account_status` as `created` or `failed: <CODE>`, using the same codes as above (for example `ACCOUNT_ID_CONFLICT`, `ID_SEQUENCE_EXHAUSTED`, `INVALID_STAFF_ROW`, `PARENT_NOT_FOUND`, `STAFF_CREATE_UNAVAILABLE`).

## Decision (2026-10-31)

1. **Keep the Worker's `VALIDATION` and `INFRASTRUCTURE` categories, and its `TRANSIENT` retryability.** The Worker already emits them on dozens of codes. Clients depend on them, so removing them would break responses.
2. **Extend the Rust protocol to match.** Add the two categories and the one retry value, plus tests. This is a follow-up change, not part of this document.
3. **Specific policy codes** (`DRAFT_ALREADY_PENDING`, `NO_DRAFT_VERSION`, `NO_PUBLISHED_VERSION`) follow the U-04 decision.

## Reason

The Rust mapping is the design source, but the Worker is what clients see today. Matching the Worker to Rust would change production responses. Extending Rust to the Worker's values avoids that.

## EX-05 Admin Slint interpretation (candidate, 2026-12-12)

`crates/bins/admin-slint/src/policy.rs` is the shared HTTP response classifier for Admin operations that return ordinary Worker responses. It recognizes both a flat `{error:"CODE"}` body and the command form `{error:{code:"CODE"}}`. HTTP `401` and `403` take precedence over body content. Only known stable concurrency identifiers on a client-error response map to the typed concurrency variants; infrastructure responses, unknown identifiers, malformed JSON, and wrong field types stay generic. `501 ROUTE_NOT_MIGRATED` maps to the localized feature-unavailable state. Raw bodies and server messages are not surfaced.

The shared classifier is consumed by policy/command, users, organizations, profiles/import/export, legal holds, and mobile-access settings. Staff creation remains special: a received invalid success response or uncertain server/transport outcome is not represented as a confirmed rollback and does not trigger automatic replay. On the explicit `501 ROUTE_NOT_MIGRATED` fallback it reports the feature as unavailable.

Admin's `UsersError::Conflict` retains the four stable identifiers `LIFECYCLE_EPOCH_REQUIRED`, `AUTHORITY_EPOCH_REQUIRED`, `EPOCH_MISMATCH`, and `VERSION_CONFLICT`. They select localized presentation keys; machine identifiers are never translated. The English and Persian catalogs carry the same keys, and EX-05 now gives the Persian concurrency messages Persian translations. Desktop still uses a separate local/transport error boundary and has no completed shared Desktop error catalog; that integration remains deferred and must not be reported as completed by EX-05.
