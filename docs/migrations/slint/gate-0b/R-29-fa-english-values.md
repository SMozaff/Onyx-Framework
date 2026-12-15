# R-29 — FA values byte-identical to EN (updated 2026-12-15)

**Status: owner-approved Persian translation change prepared for the remaining English placeholders
under EX-07 / C-06.** The named Persian reviewer is the project owner; approval was recorded in
[decision-log.md](../decision-log.md#owner-decisions-for-remaining-execution-register-stages--2026-12-15)
on 2026-12-15. Approval evidence is the exact catalog diff below plus owner confirmation; no
separate native-speaker review or automated linguistic proof is claimed. Contract Freeze v1 is not
frozen by this change.

## Baseline and method

At source baseline `80b48817`, `shared/i18n/en.json` and `shared/i18n/fa.json` each contain 580
keys. Comparing each value by UTF-8 bytes found **19 keys** byte-identical to English. The older
2026-11-23 list had 565 keys and 23 identical keys; four concurrency strings were already translated
before this change, so the baseline list here is the current 19-key list.

## Exact catalog diff applied (2026-12-15)

All 13 non-intentional English placeholders were translated in `shared/i18n/fa.json` using the
catalog's existing terminology (`گذرواژه` for password, `قانون` for rule, `نسخه` for version):

| Key | Before (EN placeholder) | After (FA) |
|---|---|---|
| `auth.changePasswordBody` | `Your account requires a new password before you can continue.` | `حساب شما برای ادامه نیاز به تعیین گذرواژهٔ جدید دارد.` |
| `auth.changePasswordSubmit` | `Change password` | `تغییر گذرواژه` |
| `auth.changePasswordTitle` | `Change your password` | `تغییر گذرواژه` |
| `auth.changingPassword` | `Changing password…` | `در حال تغییر گذرواژه…` |
| `auth.currentPassword` | `Current password` | `گذرواژهٔ کنونی` |
| `auth.newPassword` | `New password` | `گذرواژهٔ جدید` |
| `common.hideDetails` | `Hide details` | `پنهان کردن جزئیات` |
| `common.ruleType` | `Rule type` | `نوع قانون` |
| `common.showDetails` | `Show details` | `نمایش جزئیات` |
| `settings.addRule` | `Add rule` | `افزودن قانون` |
| `settings.createVersion` | `Create version` | `ایجاد نسخه` |
| `settings.removeRule` | `Remove rule` | `حذف قانون` |
| `settings.rulesPending` | `Rules pending` | `قوانین در انتظار` |

Remaining byte-identical keys after this change (6, intentionally identical):

| Key | Value | Reason |
|---|---|---|
| `app.name` | `ONYX` | Product name |
| `common.english` | `English` | Endonym in the language picker |
| `common.farsi` | `فارسی` | Endonym in the language picker |
| `common.id16Placeholder` | `[12,34,...]` | Wire-format example |
| `files.downloadPathPlaceholder` | `/home/user/downloads/report.pdf` | Path example |
| `files.uploadPathPlaceholder` | `/home/user/documents/report.pdf` | Path example |

## Evidence and synchronization

- `node scripts/sync-i18n.mjs` validated schema, EN/FA parity, interpolation, canonical ordering,
  terminology, and unresolved keys, then regenerated `web-ui`, `mobile-pwa`, Admin Slint, and
  Desktop Slint dictionaries from the shared catalog.
- `node scripts/sync-i18n.mjs --check` passes locally with 580 keys and both Slint catalogs in sync.
- Desktop `crates/bins/desktop-slint/src/i18n.rs` tests include
  `password_change_strings_are_translated_in_persian`; full hosted Rust CI and manual Persian/RTL
  review evidence remain required on the pushed revision.
