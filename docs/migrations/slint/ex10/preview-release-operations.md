# EX-10 — Slint preview release operations and evidence scaffold

**Status:** Draft evidence scaffold. No stable release, installer signing, release-channel promotion, production deployment, or contract freeze is authorized by this document.

## Scope

This covers the existing unsigned Slint preview artifacts produced by `.github/workflows/slint-preview.yml` and the manual Debian test package workflow `.github/workflows/desktop-slint-test-build.yml`. It does not authorize stable distribution.

## Artifact classes

| Artifact | Workflow | Intended use | Trust/label |
|---|---|---|---|
| Linux/Windows unsigned preview binaries + manifest/checksums/SBOM | `slint-preview.yml` (`build`) | Internal/non-production preview verification | **UNSIGNED PREVIEW — NOT A STABLE RELEASE** |
| Tag-gated GitHub prerelease assets | `slint-preview.yml` (`publish-preview`, tags `slint-preview-*`) | Controlled preview distribution only | Unsigned prerelease; no Authenticode/signing/notarization claim |
| Debian 13 amd64 test package | `desktop-slint-test-build.yml` (manual) | Manual install/launch/uninstall smoke on Debian 13 | **TEST BUILD / NOT FOR PRODUCTION** |

## Safety gates (must remain)

- Compiled default API origin remains a non-production placeholder (`https://api.example.invalid`) unless an explicit non-production origin is supplied for a test build.
- Production Worker origin is rejected by the manual Debian test-build workflow.
- Preview/stable release workflows must not publish production credentials, D1 mutations, or stable Slint client releases.
- `release.yml` stable release remains separate and must not be repurposed for unsigned Slint stable distribution.
- Signing, installer format, update channel, auto-update, and stable promotion decisions remain owner-approved items.

## Upgrade

- Unsigned preview binaries are not an auto-updating channel. "Upgrade" means replace the artifact with a newer preview from the same trusted workflow run/tag after checksum verification.
- Before replacing a preview binary/package, record the source commit SHA, workflow run/tag, artifact name, and SHA-256 checksum.
- For the Debian test package, install the newer `.deb` with `sudo apt install ./onyx-desktop-slint-test_*_amd64.deb` only after `sha256sum -c SHA256SUMS` succeeds.
- If an upgrade changes the compiled API origin or storage format, record it as a release note; do not silently reuse production endpoints/data.

## Rollback

- Keep the previous known-good preview artifact and its SHA256SUMS/SBOM/manifest.
- Rollback is performed by reinstalling/replacing with the previous preview artifact (or previous Debian test package version) from its recorded workflow run.
- Rollback must not delete user data directories. Native Slint data locations are per-user app data folders (`onyx-slint` for Desktop, `onyx-admin` for Admin preferences as implemented) and OS keyring entries in the Desktop Slint namespace.
- If a rollback is needed because of auth/session behavior, preserve evidence first (logs, artifact id, commit SHA, platform). Do not clear production data or run D1 rollback steps.

## Uninstall

- Debian test package: `sudo apt remove onyx-desktop-slint-test`.
- Raw preview binaries: remove the downloaded binary/artifact files.
- Uninstall does not delete per-user app data or OS keyring secrets. Any data/keyring cleanup is a separate, explicit, owner-approved maintenance action and must be documented before execution.
- Windows/macOS uninstall procedures are not evidenced here; they require platform-specific packaging decisions and manual verification.

## Platform evidence scaffold (pending)

Record each row only when evidence exists. Do not mark pass without artifacts/logs/screenshots/owner review as appropriate.

| Platform | Artifact | Install/startup | Login/session restore | Upgrade | Rollback | Uninstall | Accessibility/RTL/Persian GUI | Evidence |
|---|---|---|---|---|---|---|---|---|
| Linux x86_64 (Debian/Ubuntu-class) | preview binary / Debian test package | pending | pending | pending | pending | pending | pending | CI artifact/build logs only; no GUI acceptance |
| Windows x86_64 | unsigned preview binary | pending | pending | pending | pending | pending | pending | CI artifact/build logs only; no GUI acceptance |
| macOS | none | blocked (no packaging/signing decision/evidence) | blocked | blocked | blocked | blocked | blocked | no artifact |

## EX-10 acceptance boundary

- Code/workflow/docs present in source control: not acceptance.
- CI green on a candidate revision: required verification signal, not release approval.
- Required before stable release: owner-approved signing/notarization strategy, installer/update channel, platform GUI/accessibility/Persian/RTL/manual acceptance, rollback/upgrade/uninstall evidence on target platforms, and explicit release authorization.
