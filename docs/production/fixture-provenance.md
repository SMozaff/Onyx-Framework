# Fixture inventory and provenance (C-09)

**Status:** Owner approved the dedicated API fixture schema on 2026-12-15 (`urn:onyx:api-fixture:1.0` at `shared/fixtures/api-fixture.schema.json`). SQL seeds, diagnostic events, and translation catalogs remain separate artifacts. Valid/invalid fixture validation runs in Cloudflare Worker CI with `scripts/verify/validate-api-fixtures.mjs`; the validator interprets only the schema subset used by this envelope.

## Fixture files

| File | Lines | First added | Origin | Purpose |
|---|---|---|---|---|
| `deploy/cloudflare/edge-gateway/test/fixtures/original-0002_onyx_identity_model.sql` | 35 | c97501d, 2026-10-24 (PR #294) | Copy of the original D1 migration `0002_onyx_identity_model`, kept for test reference | Identity model: Supabase for All-Father only; Admin and Staff credentials in D1 |
| `deploy/cloudflare/edge-gateway/test/fixtures/original-0003_supabase_identity.sql` | 6 | c97501d, 2026-10-24 (PR #294) | Copy of the original D1 migration `0003_supabase_identity` | Supabase Auth linkage |
| `tests/fixtures/seed.sql` | 129 | c97501d, 2026-10-24 (PR #294) | Deterministic SQLite seed (org `11111111-…`), "ONYX Team 6" | Test database seed |
| `shared/diagnostics/diagnostic-event.schema.json` | — | c97501d, 2026-10-24 (PR #294) | Versioned contract `urn:onyx:diagnostic-event:1.0` with `shared/diagnostics/README.md` | Diagnostic event format (not a test fixture) |
| `shared/fixtures/api-fixture.schema.json` | — | 2026-12-15 | Approved dedicated API fixture envelope `urn:onyx:api-fixture:1.0` | Endpoint/error JSON fixture schema (separate from SQL and diagnostics) |
| `shared/fixtures/valid/*.json` | — | 2026-12-15 | Source-referenced Worker contract examples pinned to `d79d5870` | Positive validator coverage |
| `shared/fixtures/invalid/*.json` | — | 2026-12-15 | Deliberate schema violations | Negative validator coverage |

Provenance for the four original artifacts is taken from git history: all four first appear in c97501d (merge of PR #294). Their content before that commit is not recorded here. New API fixtures carry per-file `provenance` fields naming the source commit, path, and origin.

## Approval record

- **Decision date:** 2026-12-15 (owner, ONYX project conversation).
- **Approved schema:** `shared/fixtures/api-fixture.schema.json`, `$id` `urn:onyx:api-fixture:1.0`, `schema_version` `"1.0"`.
- **Scope:** Worker endpoint/error JSON fixtures and mock view models when later added. SQL seeds and `shared/diagnostics/diagnostic-event.schema.json` are not governed by this schema.
- **Validator:** `node scripts/verify/validate-api-fixtures.mjs`, exercised by `deploy/cloudflare/edge-gateway/test/api-fixtures.test.ts` and Worker CI.
- **Acceptance boundary:** Schema approval and source-level validator coverage are recorded; deployment/live Worker behavior is not claimed by fixtures alone.
