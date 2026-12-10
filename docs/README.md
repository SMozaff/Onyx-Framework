# ONYX documentation index

**Document ID:** ONYX-DOC-INDEX · **Reviewed:** 2026-12-10

## Contents

- [1. Reading order](#1-reading-order)
- [2. Document rules](#2-document-rules)
- [3. Document inventory](#3-document-inventory)
- [4. Compatibility paths and archive](#4-compatibility-paths-and-archive)
- [5. Other repository documentation](#5-other-repository-documentation)

## 1. Reading order

| Subject | Canonical document |
|---|---|
| Repository | [Structure](architecture/repository-structure.md) |
| Backend | [Architecture](architecture/backend-architecture.md) |
| Security | [Authentication](security/authentication-model.md), [Dependencies](security/dependency-policy.md) |
| Governance | [Increment decisions](governance/increment-decisions.md), [Phase 1 decisions](../DECISIONS.md) |
| Slint | [Migration index](migrations/slint/README.md), [Current status](migrations/slint/current-status.md), [Execution register](migrations/slint/execution-register.md) |
| Contracts | [API](production/api-contract.md), [OpenAPI](api/openapi.json), [Slint draft](slint/CONTRACT_FREEZE_V1.md) |
| Audits | [Audit register](audits/audit-register.md), [UI inventory](audits/desktop-ui-ux-forensic-inventory/README.md) |

## 2. Document rules

One canonical current record per subject. Distinguish requirements, source implementation, verified test evidence and acceptance. Date claims and pin evidence. Preserve historical decisions; newer explicit owner decisions supersede conflicting older instructions. New documents use lowercase kebab-case paths, stable IDs, numbered headings and linked contents. Compatibility redirects are not independent documents. Machine-consumed paths stay unchanged unless tooling is reconciled. The current Slint status is maintained only in its canonical record.

## 3. Document inventory

### docs

- [MOBILE_V11_STATIC_REPORT.json](MOBILE_V11_STATIC_REPORT.json)
- [README.md](README.md)
- [TEAM8_STATIC_REPORT.json](TEAM8_STATIC_REPORT.json)

### docs/api

- [api/openapi.json](api/openapi.json)

### docs/architecture

- [architecture/backend-architecture.md](architecture/backend-architecture.md)
- [architecture/repository-structure.md](architecture/repository-structure.md)

### docs/audits

- [audits/audit-register.md](audits/audit-register.md)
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

### docs/governance

- [governance/increment-decisions.md](governance/increment-decisions.md)

### docs/migrations

- [migrations/slint/C-02-DESKTOP-ADAPTER-CONTRACT.md](migrations/slint/C-02-DESKTOP-ADAPTER-CONTRACT.md)
- [migrations/slint/CUTOVER-DECISION-PROPOSALS-2026-12-08.md](migrations/slint/CUTOVER-DECISION-PROPOSALS-2026-12-08.md)
- [migrations/slint/GATE-0B-CLOSURE-2026-12-07.md](migrations/slint/GATE-0B-CLOSURE-2026-12-07.md)
- [migrations/slint/P-01-B1-auth-provider-contract-2026-10-27.md](migrations/slint/P-01-B1-auth-provider-contract-2026-10-27.md)
- [migrations/slint/P-01-B1-investigation-2026-10-27.md](migrations/slint/P-01-B1-investigation-2026-10-27.md)
- [migrations/slint/P-01-evidence-summary-2026-11-01.md](migrations/slint/P-01-evidence-summary-2026-11-01.md)
- [migrations/slint/README.md](migrations/slint/README.md)
- [migrations/slint/admin-parity-matrix.md](migrations/slint/admin-parity-matrix.md)
- [migrations/slint/backend-accounts-creation-report-spec.md](migrations/slint/backend-accounts-creation-report-spec.md)
- [migrations/slint/backend-accounts-current-state.md](migrations/slint/backend-accounts-current-state.md)
- [migrations/slint/backend-accounts-handover.md](migrations/slint/backend-accounts-handover.md)
- [migrations/slint/bound-execution-plan.md](migrations/slint/bound-execution-plan.md)
- [migrations/slint/current-status.md](migrations/slint/current-status.md)
- [migrations/slint/decision-log.md](migrations/slint/decision-log.md)
- [migrations/slint/execution-register.md](migrations/slint/execution-register.md)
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

### docs/security

- [security/authentication-model.md](security/authentication-model.md)
- [security/dependency-policy.md](security/dependency-policy.md)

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

## 4. Compatibility paths and archive

Old filenames remain compact redirects to preserve existing links and external references. Historical evidence remains in Git history, not copied into competing active documents.

- [docs/DECISIONS.md](DECISIONS.md) → [docs/governance/increment-decisions.md](governance/increment-decisions.md)
- [docs/BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md) → [docs/architecture/backend-architecture.md](architecture/backend-architecture.md)
- [docs/DEPENDENCY_POLICY.md](DEPENDENCY_POLICY.md) → [docs/security/dependency-policy.md](security/dependency-policy.md)
- [docs/SECURITY_AUTHENTICATION_MODEL.md](SECURITY_AUTHENTICATION_MODEL.md) → [docs/security/authentication-model.md](security/authentication-model.md)
- [docs/Structure.md](Structure.md) → [docs/architecture/repository-structure.md](architecture/repository-structure.md)
- [docs/AUDIT_REGISTER.md](AUDIT_REGISTER.md) → [docs/audits/audit-register.md](audits/audit-register.md)
- [docs/ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md](ONYX_Slint_Migration_BOUND_Plan_Execution_Ready.md) → [docs/migrations/slint/bound-execution-plan.md](migrations/slint/bound-execution-plan.md)
- [docs/migrations/slint/MASTER-MIGRATION-RECORD.md](migrations/slint/MASTER-MIGRATION-RECORD.md) → [docs/migrations/slint/current-status.md](migrations/slint/current-status.md)
- [Short increment ledger](DECISIONS%201-5.md), [old structure](Structure%201-5.md), [old auth](Onyx%20Auth%20system.md), [old status](migrations/slint/CUTOVER-IMPLEMENTATION-STATUS-2026-12-08.md), [old inventory](migrations/slint/DOCUMENT-INVENTORY.md).

## 5. Other repository documentation

- [.github/CACHE_PURGE_GUIDE.md](../.github/CACHE_PURGE_GUIDE.md)
- [.github/COMPLETION_REPORT.md](../.github/COMPLETION_REPORT.md)
- [.opencontext/admin-slint-migration-status.md](../.opencontext/admin-slint-migration-status.md)
- [.opencontext/desktop-slint-session-architecture.md](../.opencontext/desktop-slint-session-architecture.md)
- [.opencontext/index.md](../.opencontext/index.md)
- [.opencontext/security.md](../.opencontext/security.md)
- [.opencontext/slint-id-display-convention.md](../.opencontext/slint-id-display-convention.md)
- [.opencontext/verification-ci-only.md](../.opencontext/verification-ci-only.md)
- [DECISIONS.md](../DECISIONS.md)
- [LEGAL/IP_OWNERSHIP_REGISTER.md](../LEGAL/IP_OWNERSHIP_REGISTER.md)
- [LEGAL/PROPRIETARY_NOTICE.md](../LEGAL/PROPRIETARY_NOTICE.md)
- [LICENSE.md](../LICENSE.md)
- [ONYX_PHASE_1_REPORT.md](../ONYX_PHASE_1_REPORT.md)
- [ONYX_Remaining_Work_Technical_Source.md](../ONYX_Remaining_Work_Technical_Source.md)
- [README.md](../README.md)
- [ci-remediation-trigger.md](../ci-remediation-trigger.md)
- [crates/synchronization/README.md](../crates/synchronization/README.md)
- [crates/synchronization/crdt/README.md](../crates/synchronization/crdt/README.md)
- [deploy/cloudflare/edge-gateway/README.md](../deploy/cloudflare/edge-gateway/README.md)
- [deploy/cloudflare/edge-gateway/SECURITY_REMEDIATION_01.md](../deploy/cloudflare/edge-gateway/SECURITY_REMEDIATION_01.md)
- [deploy/cloudflare/edge-gateway/SECURITY_REMEDIATION_02.md](../deploy/cloudflare/edge-gateway/SECURITY_REMEDIATION_02.md)
- [mobile-pwa/README.md](../mobile-pwa/README.md)
- [shared/diagnostics/README.md](../shared/diagnostics/README.md)
- [shared/i18n/README.md](../shared/i18n/README.md)
- [web-ui/README.md](../web-ui/README.md)
- [web-ui/test-reports/README.md](../web-ui/test-reports/README.md)
