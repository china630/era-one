# ERA Trust Boundary Map

**Refs:** SQ-0 · [`ERA-Security-Quality-Program.md`](ERA-Security-Quality-Program.md)  
**Дата:** 4 августа 2026 г.

## 1. Диаграмма

```mermaid
flowchart LR
  Agent[era_agent] -->|Envelope_gRPC| Ingest[ingest_gateway]
  Ingest --> Kafka[Kafka]
  Kafka --> Detect[detection]
  UI[Control_Workspace_UI] --> CP[control_plane]
  UI --> Mail[mail_BFF]
  UI --> Drive[drive_docs]
  CP --> Identity[platform_identity]
  CP --> License[licensegate]
  Mail --> Identity
  Agent --> LicVerify[era_license_offline]
```

## 2. Boundaries (P0)

| Контур | Пути | Trust assumption | Риск |
|--------|------|------------------|------|
| AuthZ/BFF | `services/control-plane`, `services/comms/internal/httpauth`, `ui/mail` | Role from trusted proxy/API key; lab may use `ERA_RBAC_TRUST=dev` | IDOR, header spoof |
| License | `services/platform/licensegate`, `crates/era-license` | Offline Ed25519; no client edition claim | edition bypass |
| Staging OIDC | `platform/internal/oidc` `/oauth2/staging/*`, Office login | Lab-only | staging in prod |
| Ingest | `services/ingest-gateway` | Agent mTLS/token; `pii_sanitized=true` required | unauth push, PII |
| PII | `crates/era-agent-core` sanitize, collectors | Redact before send (ADR-0009) | raw PII in lake |
| UI redirect | `ui/office-shell/web/login.js` `next=` | Same-origin path only | open redirect |
| Deploy | `deploy/docker-compose*.prod*.yml` | No staging routes; strict env | default secrets |

## 3. Manual checklist (SQ-0)

| Check | Result (2026-08-04) | Notes |
|-------|---------------------|-------|
| AuthZ mutate + `ERA_RBAC_TRUST` | OK with caveat | Prod defaults to `proxy`/`api_key` when `ERA_PRODUCTION` set; bare lab defaults `dev` — expected |
| License vs UI hide-only | Track | Edition gates in licensegate; UI must not be sole gate — SEC backlog |
| Staging vs prod compose | Track | Staging handlers exist in identity; prod compose must not enable — verify SEC-STAGING-* |
| PII before send | OK pattern | ingest rejects `pii_sanitized=false`; collectors set flag after redact |
| Air-gap egress in agent | Track | Semgrep rule for non-localhost HTTP in agent path |
| Login `next=` same-origin | OK | Rejects `//` and non-`/`; `safeNext` checks origin |
| Legacy `/ui/*` redirects | OK | control-plane redirects observe/pam/cases/… → `/ui/control/*` |
| HTTP servers timeouts | OK pattern | Prefer `httpserver.Listen` / ReadHeaderTimeout; bare `ListenAndServe` = Semgrep target (SEC-002 fixed service-desk; SEC-003 N/A for wrapped mains) |

## 4. SQ-1 CI packages

См. Program §5.
