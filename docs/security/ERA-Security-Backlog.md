# ERA Security Backlog

**Refs:** SQ-0…SQ-4 · [`ERA-Security-Quality-Program.md`](ERA-Security-Quality-Program.md)  
**Дата старта:** 2026-08-04

| ID | Sev | Area | Finding | Status | Evidence / PR |
|----|-----|------|---------|--------|---------------|
| SEC-001 | Medium | tooling | Local `run-quality-gates.ps1` govulncheck ran from repo root (no go.mod) → false FAIL | Fixed SQ-1 | Script uses module dirs like CI |
| SEC-002 | Medium | http | Bare `http.ListenAndServe(addr, h)` without Server timeouts (service-desk) | Fixed SQ-3.1 | `ListenAddr` + ReadHeaderTimeout |
| SEC-003 | Low | http | Many cmd mains call `httpSrv.ListenAndServe()` **with** ReadHeaderTimeout — not a defect | Closed N/A | Semgrep targets bare `http.ListenAndServe` only |
| SEC-004 | Medium | staging | `/oauth2/staging/*` lab-only — must stay out of prod compose | Mitigated SQ-3.5 | `check-prod-no-staging.ps1` in CI |
| SEC-005 | Low | AuthZ | Lab default `ERA_RBAC_TRUST=dev` when not production | Accepted | Waiver; prod forces proxy/api_key |
| SEC-006 | Medium | lint scope | control-plane + ui/mail not in CI golangci before SQ-1 | Fixed SQ-1 | ci.yml + run-quality-gates |
| SEC-007 | High | DAST | Need automated unauth/viewer/mail JWT checks | Fixed SQ-2 | run-dast-lab.ps1 D-01…D-06 |
| SEC-008 | Low | hygiene | Legacy `ui/observe` etc. still on disk after redirects | Fixed SQ-4 | CP-only dirs deleted; edition dirs → stubs |
| SEC-009 | Low | UI | Prefer CSS tokens over hardcoded accents | Fixed SQ-4 | shared-tokens SSOT + sync scripts + drift test |
| SEC-010 | Info | baseline | cargo-deny PASS; clippy era-agent-core PASS (2026-08-04) | Closed | reports/security/baseline-2026-08-04.md |
| SEC-011 | Medium | redirect | Strengthen login open-redirect contract in tests | Fixed SQ-3 | office-shell login.js test |
| SEC-012 | Info | PII | Ingest rejects unsanitized envelopes (ADR-0009) | Verified SQ-3.6 | validate.go + golden_pii CI |
| SEC-013 | High | path | `era-office-storage` `sanitize_segment` allowed `..` traversal | Fixed SQ-3.4 | reject empty/`..`/`/` + unit test |
| SEC-014 | High | AuthZ | CMDB network POST used `CanReadCases` (viewer mutate) | Fixed SQ-3.1 | POST requires `CanWriteCases` |
| SEC-015 | High | AuthZ | register / assets / case GET / hybrid GET missing role gates | Fixed SQ-3.1 | RBAC + `rbac_gaps_test.go` |
| SEC-016 | Medium | AuthZ | `/mail/api/policy` without JWT | Fixed SQ-3.2 | `withJWT` + `TestPolicyRequiresJWT` |
| SEC-017 | Medium | license | `licensegate.Allow(nil)` fail-open; shell modules all-true | Fixed SQ-3.3 | deny when `StrictMode()` |
| SEC-018 | Medium | AuthZ | JWT parse accepted tokens without `exp` | Fixed SQ-3.2 | `WithExpirationRequired` + MintDevJWT |
| SEC-019 | Medium | license | `era-license` missing verify/`valid_at` unit tests | Fixed SQ-3.3 | crate tests |
| SEC-020 | Medium | AuthZ | edition proxy forwarded client trust headers | Fixed SQ-3.1 | strip + BFF re-assert |

## Waivers

| ID | Expiry | Reason |
|----|--------|--------|
| SEC-005 | — | Lab trust mode by design; not a prod default when `ERA_PRODUCTION=1` |

## Triage notes

- Critical: none open at baseline.
- High: SEC-007/013/014/015 closed (DAST + SQ-3 remediation).
- Open follow-ups: none for SQ-0…SQ-4 program close; weekly SAST/DAST triage continues.
