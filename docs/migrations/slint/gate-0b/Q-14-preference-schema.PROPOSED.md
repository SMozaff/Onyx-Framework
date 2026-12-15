# Q-14 theme/language preference schema — APPROVED (2026-12-15)

**Status: APPROVED by the owner on 2026-12-15.** Historical filename remains `.PROPOSED.md` for
link stability; the approved schema below supersedes the 2026-11-23 proposal. The decision is
recorded in [decision-log.md](../decision-log.md#owner-decisions-for-remaining-execution-register-stages--2026-12-15).
This records schema approval and source implementation; Contract Freeze v1 is still not frozen.

## Source evidence

- Decision log 2026-11-23: "Persist theme and language preferences across launches." Later:
  "Remaining contract work: define storage location, schema/versioning, defaults, corruption
  fallback, and tests."
- Master record G0B-06 exit evidence: "Commit exact schema, defaults, storage location, versioning,
  corruption fallback and tests."
- BOUND brief B-04: separate non-secret preference storage; never store theme/language inside
  authentication tokens or the auth-session record; define restore timing, corrupt/unavailable
  behavior, and All-Father inclusion.
- Owner approval 2026-12-15 (EX-07 / D-05 / Q-14): per-app non-secret `preferences.json` in the OS
  application-data directory outside auth/keyring, `schema_version` 1, `language` `"en" | "fa"`
  default `"en"`, `theme` `"light" | "dark"` default `"light"`, loaded before first frame;
  missing/corrupt/unreadable/unknown values fall back to defaults without logout; applies to
  All-Father too.

## Approved schema (version 1)

File: `preferences.json`, UTF-8 JSON object.

| Field | Type / allowed values | Default | Fallback rule |
|---|---|---|---|
| `schema_version` | integer `1` | required | Any other value or missing field resolves the whole document to defaults |
| `language` | `"en"` or `"fa"` | `"en"` | Unknown/missing/wrong-type value resolves to `"en"`; the other valid field is kept |
| `theme` | `"light"` or `"dark"` | `"light"` | Unknown/missing/wrong-type value resolves to `"light"`; the other valid field is kept |

Written form is a canonical JSON object with `schema_version`, `language`, and `theme`. No
authentication data, tokens, passwords, organization identity, or session identifiers belong in
this file.

## Storage boundary and timing

- **Location:** per OS application-data directory, per app:
  - Desktop Slint: `<data_dir>/onyx-slint/preferences.json` (`device::data_dir()`);
  - Admin Slint: `<data_dir>/onyx-admin/preferences.json` (`preferences::data_dir()`);
  - Windows uses `%APPDATA%`, macOS uses `~/Library/Application Support`, Linux uses
    `$XDG_DATA_HOME` or `~/.local/share`.
- **Boundary:** a separate non-secret file outside the auth session record, SQLite database, blob
  store, and OS keyring. Preferences survive logout and session replacement.
- **Timing:** loaded synchronously and applied to the UI catalogs/theme before the Slint window's
  first frame; changing them applies immediately and persists atomically (same-directory temp file
  then rename; Windows replaces only when the destination exists and rename rejects).
- **Failure policy:** missing file, unreadable path, corrupt JSON, non-object JSON, unsupported
  version, unknown values, or persistence failure fall back to defaults and never fail startup or
  logout. Persistence failure is non-blocking.
- **All-Father:** included; it uses the same Q-14 rules as other Admin sessions.

## Implementation and tests

- Shared parser/store/tests: `crates/applications/client-composition/src/preferences.rs`
  (`SCHEMA_VERSION`, `FILE_NAME`, `Language`, `Theme`, `Preferences`, `PreferencesStore`,
  `parse_preferences`). Unit tests cover missing, corrupt, unreadable (directory at path), unknown
  values, unsupported version, save/reload round-trip including replacement, and direction metadata.
- Admin host wiring: `crates/bins/admin-slint/src/preferences.rs` and `main.rs`; language and theme
  controls invoke `select-language` / `toggle-theme` and persist before logout-independent state.
- Desktop host wiring: `crates/bins/desktop-slint/src/{main.rs,i18n.rs}` and `ui/main.slint`; shared
  generated catalog in `i18n_catalog.rs`; locale/theme applied before first frame and persisted
  through the same store.
- Persian catalog review evidence: [R-29](R-29-fa-english-values.md).

## Remaining acceptance boundary

Schema approval, implementation, and host-local tests are recorded. Persian/English visual review,
RTL layout behavior (Slint 1.18 exposes layout direction as Flexbox layout direction, not a
confirmed window-wide RTL switch), IME, contrast, and per-OS GUI acceptance remain pending manual
platform evidence. Contract Freeze v1 remains DRAFT / NOT FROZEN.
