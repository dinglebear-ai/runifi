---
title: "Runifi API expansion and limitations"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi API expansion and limitations

The goal is broad UniFi Network coverage with explicit named MCP tools and a stable direct CLI. The capability registry is the shared dispatch boundary.

Current implementation models the documented Network Integration API and runtime-supported internal Network controller endpoints. Convenience and hybrid operations are preserved, including RF/client history. The [API coverage inventory](unifi_api_coverage.md) tracks authoritative counts, modeled endpoints and known exclusions.

## Remaining verification and schema work

- Upstream models and endpoint contracts do not prove every controller version, device model, license or permission set supports each operation.
- Generated endpoints may have generic query/body fields rather than a fully operation-specific schema. Prefer typed parameters when they exist; follow the discovered tool schema.
- Internal controller APIs are not stable public contracts, so test against supported controller versions and document compatibility gaps.
- Verify read-only operations on explicitly approved hardware and collect evidence; require explicit operator intent for writes and maintenance actions.
- Do not add arbitrary HTTP dispatch, unmodeled endpoints, credential brokerage, or support promises for other UniFi applications without a separate design and evidence.

Use the maintained coverage document, contract verifier and tests rather than historical expansion plans for current implementation decisions.
