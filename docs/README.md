# ONYX documentation index

## Contents

- [1. Reading order](#1-reading-order)
- [2. Documentation rules](#2-documentation-rules)
- [3. Complete repository documentation inventory](#3-complete-repository-documentation-inventory)
  - [docs/ (root)](#docs-root)
  - [docs/api](#docsapi)
  - [docs/audits](#docsaudits)
  - [docs/design](#docsdesign)
  - [docs/diagnostics](#docsdiagnostics)
  - [docs/migrations](#docsmigrations)
  - [docs/product](#docsproduct)
  - [docs/production](#docsproduction)
  - [docs/slint](#docsslint)
  - [reports/auth-repair](#reportsauth-repair)
  - [reports/slint-migration](#reportsslint-migration)
- [4. Historical and duplicate records](#4-historical-and-duplicate-records)

**Document ID:** ONYX-DOC-INDEX  
**Reviewed:** 2026-12-10  
**Source baseline:** [`34a5be81bc32`](https://github.com/SMozaff/Onyx-Framework/commit/34a5be81bc32edb2c4d56c4f2c82cec175bfd39f)

## 1. Reading order

| Subject | Start here |
|---|---|
| Repository layout | [Structure](Structure.md) |
| Backend architecture | [Backend architecture](BACKEND_ARCHITECTURE.md) |
| Authentication / security | [Authentication model](SECURITY_AUTHENTICATION_MODEL.md), [dependency policy](DEPENDENCY_POLICY.md) |
| Product policies | [Files](product/file-transfer.md), [staff and teams](product/staff-and-team-rules.md), [web scope](product/web-ui-postponed.md) |
| Slint migration | [Reading order](migrations/slint/README.md), [current status](migrations/slint/MASTER-MIGRATION-RECORD.md) |
| Contracts | [API](production/api-contract.md), [OpenAPI](api/openapi.json), [Slint draft](slint/CONTRACT_FREEZE_V1.md) |
| Governance | [Increment decisions](DECISIONS.md), [Phase 1 decisions](../DECISIONS.md) |
| Audit / diagnostics | [Audit register](AUDIT_REGISTER.md), [forensic UI inventory](audits/desktop-ui-ux-forensic-inventory/README.md) |

## 2. Documentation rules

Use one canonical current record per subject. Distinguish requirements, implementation, verification and acceptance. Date status claims and pin evidence to a commit/run. Keep historical owner decisions verbatim or link the immutable original. Use stable IDs and numbered headings, with clickable contents for long documents. Keep paths referenced by tests, tooling and contracts stable until dependency checks establish that renames are safe. Prefer lowercase kebab-case for new files.

## 3. Complete repository documentation inventory

The following inventory enumerates docs/ and reports/ blobs at the reviewed commit, plus the new Slint index. Reports and machine-readable artifacts are included for discoverability, not promoted to current requirements.

### docs/ (root)

- [AUDIT_REGISTER.md](AUDIT_REGISTER.md)
- [BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md)
- [DECISIONS 1-5.md](DECISIONS%201-5.md)
- [DECISIONS.md](DECISIONS.md)
- [DEPENDENCY_POLICY.md](DEPENDENCY_POLICY.md)
- [MOBILE_V11_STATIC_REPORT.json](MOBILE_V11_STATIC_REPORT.json)
- [ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md](ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md)
- [Onyx Auth system.md](Onyx%20Auth%20system.md)
- [SECURITY_AUTHENTICATION_MODEL.md](SECURITY_AUTHENTICATION_MODEL.md)
- [Structure 1-5.md](Structure%201-5.md)
- [Structure.md](Structure.md)
- [TEAM8_STATIC_REPORT.json](TEAM8_STATIC_REPORT.json)

### docs/api

- [api/openapi.json](api/openapi.json)

### docs/audits

- [audits/desktop-ui-ux-forensic-inventory/README.md](audits/desktop-ui-ux-forensic-inventory/README.md)
- [audits/desktop-ui-ux-forensic-inventory/animation-inventory.csv](audits/desktop-ui-ux-forensic-inventory/animation-inventory.csv)
- [audits/desktop-ui-ux-forensic-inventory/application-inventory.md](audits/desktop-ui-ux-forensic-inventory/application-inventory.md)
- [audits/desktop-ui-ux-forensic-inventory/assets-and-tokens.csv](audits/desktop-ui-ux-forensic-inventory/assets-and-tokens.csv)
- [audits/desktop-ui-ux-forensic-inventory/counts-and-methodology.md](audits/desktop-ui-ux-forensic-inventory/counts-and-methodology.md)
- [audits/desktop-ui-ux-forensic-inventory/diagram-and-spreadsheet-inventory.md](audits/desktop-ui-ux-forensic-inventory/diagram-and-spreadsheet-inventory.md)
- [audits/desktop-ui-ux-forensic-inventory/evidence-register.csv](audits/desktop-ui-ux-forensic-inventory/evidence-register.csv)
- [audits/desktop-ui-ux-forensic-inventory/forms-and-fields.csv](audits/desktop-ui-ux-forensic-inventory/forms-and-fields.csv)
- [audits/desktop-ui-ux-forensic-inventory/interactive-elements.csv](audits/desktop-ui-ux-forensic-inventory/interactive-elements.csv)
- [audits/desktop-ui-ux-forensic-inventory/navigation-and-flows.md](audits/desktop-ui-ux-forensic-inventory/navigation-and-flows.md)
- [audits/desktop-ui-ux-forensic-inventory/organizational-data-model.md](audits/desktop-ui-ux-forensic-inventory/organizational-data-model.md)
- [audits/desktop-ui-ux-forensic-inventory/platform-differences.md](audits/desktop-ui-ux-forensic-inventory/platform-differences.md)
- [audits/desktop-ui-ux-forensic-inventory/rust-ui-integration.md](audits/desktop-ui-ux-forensic-inventory/rust-ui-integration.md)
- [audits/desktop-ui-ux-forensic-inventory/screen-inventory.csv](audits/desktop-ui-ux-forensic-inventory/screen-inventory.csv)
- [audits/desktop-ui-ux-forensic-inventory/screen-structure.md](audits/desktop-ui-ux-forensic-inventory/screen-structure.md)
- [audits/desktop-ui-ux-forensic-inventory/unresolved-facts.md](audits/desktop-ui-ux-forensic-inventory/unresolved-facts.md)

### docs/design

- [design/dark-theme-tokens.md](design/dark-theme-tokens.md)
- [design/id-sequences.md](design/id-sequences.md)

### docs/diagnostics

- [diagnostics/login-stage-1.md](diagnostics/login-stage-1.md)
- [diagnostics/stage-2-internal-mechanisms.md](diagnostics/stage-2-internal-mechanisms.md)
- [diagnostics/stage-3-unified-diagnostics.md](diagnostics/stage-3-unified-diagnostics.md)

### docs/migrations

- [migrations/slint/C-02-DESKTOP-ADAPTER-CONTRACT.md](migrations/slint/C-02-DESKTOP-ADAPTER-CONTRACT.md)
- [migrations/slint/CUTOVER-DECISION-PROPOSALS-2026-12-08.md](migrations/slint/CUTOVER-DECISION-PROPOSALS-2026-12-08.md)
- [migrations/slint/CUTOVER-IMPLEMENTATION-STATUS-2026-12-08.md](migrations/slint/CUTOVER-IMPLEMENTATION-STATUS-2026-12-08.md)
- [migrations/slint/DOCUMENT-INVENTORY.md](migrations/slint/DOCUMENT-INVENTORY.md)
- [migrations/slint/GATE-0B-CLOSURE-2026-12-07.md](migrations/slint/GATE-0B-CLOSURE-2026-12-07.md)
- [migrations/slint/MASTER-MIGRATION-RECORD.md](migrations/slint/MASTER-MIGRATION-RECORD.md)
- [migrations/slint/P-01-B1-auth-provider-contract-2026-10-27.md](migrations/slint/P-01-B1-auth-provider-contract-2026-10-27.md)
- [migrations/slint/P-01-B1-investigation-2026-10-27.md](migrations/slint/P-01-B1-investigation-2026-10-27.md)
- [migrations/slint/P-01-evidence-summary-2026-11-01.md](migrations/slint/P-01-evidence-summary-2026-11-01.md)
- [migrations/slint/README.md](migrations/slint/README.md)
- [migrations/slint/admin-parity-matrix.md](migrations/slint/admin-parity-matrix.md)
- [migrations/slint/backend-accounts-creation-report-spec.md](migrations/slint/backend-accounts-creation-report-spec.md)
- [migrations/slint/backend-accounts-current-state.md](migrations/slint/backend-accounts-current-state.md)
- [migrations/slint/backend-accounts-handover.md](migrations/slint/backend-accounts-handover.md)
- [migrations/slint/decision-log.md](migrations/slint/decision-log.md)
- [migrations/slint/desktop-token-storage-policy.md](migrations/slint/desktop-token-storage-policy.md)
- [migrations/slint/gate-0b/C-01-route-reconciliation.PROPOSED.md](migrations/slint/gate-0b/C-01-route-reconciliation.PROPOSED.md)
- [migrations/slint/gate-0b/C-03-error-map.PROPOSED.md](migrations/slint/gate-0b/C-03-error-map.PROPOSED.md)
- [migrations/slint/gate-0b/C-09-fixture-provenance.PROPOSED.md](migrations/slint/gate-0b/C-09-fixture-provenance.PROPOSED.md)
- [migrations/slint/gate-0b/Q-14-preference-schema.PROPOSED.md](migrations/slint/gate-0b/Q-14-preference-schema.PROPOSED.md)
- [migrations/slint/gate-0b/R-17-org-admin-dto.PROPOSED.md](migrations/slint/gate-0b/R-17-org-admin-dto.PROPOSED.md)
- [migrations/slint/gate-0b/R-29-fa-english-values.md](migrations/slint/gate-0b/R-29-fa-english-values.md)
- [migrations/slint/gate-0b/R-62-bound-plan-path.PROPOSED.md](migrations/slint/gate-0b/R-62-bound-plan-path.PROPOSED.md)
- [migrations/slint/gate-0b/README.md](migrations/slint/gate-0b/README.md)
- [migrations/slint/spike-agent-prompt.md](migrations/slint/spike-agent-prompt.md)
- [migrations/slint/spike-handover.md](migrations/slint/spike-handover.md)
- [migrations/slint/spike-results.md](migrations/slint/spike-results.md)
- [migrations/slint/u04-policy-parity.md](migrations/slint/u04-policy-parity.md)

### docs/product

- [product/file-transfer.md](product/file-transfer.md)
- [product/staff-and-team-rules.md](product/staff-and-team-rules.md)
- [product/web-ui-postponed.md](product/web-ui-postponed.md)

### docs/production

- [production/api-contract.md](production/api-contract.md)
- [production/error-mapping.md](production/error-mapping.md)
- [production/fixture-provenance.md](production/fixture-provenance.md)

### docs/slint

- [slint/CONTRACT_FREEZE_V1.md](slint/CONTRACT_FREEZE_V1.md)

### reports/auth-repair

- [reports/auth-repair/01-baseline.md](../reports/auth-repair/01-baseline.md)
- [reports/auth-repair/02-auth-contract.md](../reports/auth-repair/02-auth-contract.md)
- [reports/auth-repair/03-d1-migrations.md](../reports/auth-repair/03-d1-migrations.md)
- [reports/auth-repair/04-allfather-provisioning.md](../reports/auth-repair/04-allfather-provisioning.md)
- [reports/auth-repair/05-pkce-and-identity-review.md](../reports/auth-repair/05-pkce-and-identity-review.md)
- [reports/auth-repair/06-onyx-credentials-migration.md](../reports/auth-repair/06-onyx-credentials-migration.md)

### reports/slint-migration

- [reports/slint-migration/B-01/B-01_Blockers_and_Decisions.md](../reports/slint-migration/B-01/B-01_Blockers_and_Decisions.md)
- [reports/slint-migration/B-01/B-01_C01_Dispatch_Reconciliation.md](../reports/slint-migration/B-01/B-01_C01_Dispatch_Reconciliation.md)
- [reports/slint-migration/B-01/B-01_C01_Worker_API_Contract_Draft.md](../reports/slint-migration/B-01/B-01_C01_Worker_API_Contract_Draft.md)
- [reports/slint-migration/B-01/B-01_C03_Error_Mapping_Proposal.md](../reports/slint-migration/B-01/B-01_C03_Error_Mapping_Proposal.md)
- [reports/slint-migration/B-01/B-01_Endpoint_Contract_Audit.md](../reports/slint-migration/B-01/B-01_Endpoint_Contract_Audit.md)
- [reports/slint-migration/B-01/B-01_Final_Report.md](../reports/slint-migration/B-01/B-01_Final_Report.md)
- [reports/slint-migration/B-01/B-01_Handover.md](../reports/slint-migration/B-01/B-01_Handover.md)
- [reports/slint-migration/B-01/B-01_Source_Inventory.md](../reports/slint-migration/B-01/B-01_Source_Inventory.md)
- [reports/slint-migration/B-01/B-01_Test_Coverage_and_Gaps.md](../reports/slint-migration/B-01/B-01_Test_Coverage_and_Gaps.md)
- [reports/slint-migration/B-01/README.md](../reports/slint-migration/B-01/README.md)

## 4. Historical and duplicate records

The old master/status/inventory records remain accessible at the pinned baseline through their current replacements. The overlapping increment decision ledgers retain their original paths pending full unique-content and cross-reference comparison. Superseded structure/authentication documents are compact redirects. Historical reports must not override dated owner decisions.
