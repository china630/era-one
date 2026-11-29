# ERA Security & Code Quality Program (SQ-0…SQ-4)

**Статус:** Active  
**Дата:** 4 августа 2026 г.  
**Refs:** ADR-0009 · ADR-0010 · ADR-0014 · ADR-0025 · Acceptance Standard §8.1  
**План-источник:** Cursor plan `Security Quality Program` (не править plan-файл; канон здесь)

## 0. Цель

Снизить риск AuthZ / license / PII / air-gap дефектов и техдолга **без** big-bang rewrite монорепо: анализ глобально, фиксы волнами по blast radius.

## 1. Инварианты

- Air-gap: сканеры offline/local/CI; нет phone-home SaaS в рантайме продукта.
- Не смешивать с `site/**` в одном коммите.
- Security-fix ≠ Scaffold ✅ / Pilot / Sell.
- Theme Matrix UI rewrite не повторять.
- После baseline: CI **fail-on-new** для Critical/High.

## 2. Стек

| Слой | Инструменты |
|------|-------------|
| SAST | golangci-lint (scoped) · clippy · Semgrep (`.semgrep/`) · gitleaks · govulncheck · cargo-deny |
| DAST | OWASP ZAP baseline · nuclei (local) · negative Go/Playwright · `scripts/run-dast-lab.ps1` |
| Local | `scripts/run-quality-gates.ps1` · `scripts/run-sast.ps1` |
| Reports | `reports/security/` · `reports/dast/` |

## 3. Волны

| Волна | Статус | DoD |
|-------|--------|-----|
| **SQ-0** Baseline | Implemented | Trust map + backlog + baseline report |
| **SQ-1** SAST expand | Implemented | CI scope + Semgrep ≥6 rules + fail-on-new policy |
| **SQ-2** DAST lab | Implemented | `run-dast-lab.ps1` + nightly workflow |
| **SQ-3** Remediation | Implemented | SEC-002/004/011–020 closed; RBAC/JWT/license/path gates + negatives |
| **SQ-4** Hygiene | Implemented | Legacy CP UI deleted/stubbed · token sync SSOT · dep-graph |

## 4. Политика triage

| Severity | SLA | CI после baseline |
|----------|-----|-------------------|
| Critical | 7d | block on **new** |
| High | 14d | block on **new** |
| Medium | 30–60d | warn |
| Low | backlog | no block |

Suppressions: только с expiry + `SEC-###` в [`ERA-Security-Backlog.md`](ERA-Security-Backlog.md).

## 5. SQ-1 CI gate packages

- `services/platform/licensegate`, `httpserver`
- `services/comms/internal/httpauth`
- `services/ingest-gateway/internal/server|pipeline`
- `services/control-plane/internal/api|rbac`
- `ui/mail` (Go module)
- clippy: `era-agent-core`, `era-license`

## 6. DAST suite (D-01…D-06)

См. `scripts/run-dast-lab.ps1` и workflow `dast-lab.yml`. Стенды: compose.dev / comms / office — только loopback.

## 7. SQ-3 remediation order

1. control-plane RBAC + proxy — **done** (SEC-014/015/020)  
2. mail JWT / httpauth — **done** (SEC-016/018)  
3. licensegate + agent verify — **done** (SEC-017/019)  
4. drive/docs ACL + path safety — **done** (SEC-013; Drive ACL already gated)  
5. staging isolation prod compose — **done** (SEC-004)  
6. PII agent path — **done** (SEC-012)  

## 8. Операции

- Еженедельно: triage SAST/DAST → backlog (30–60 мин).
- Перед Pilot/TE: Critical=0; High=0/waiver.
- Перед PR AuthZ/license: `pwsh -File scripts/run-quality-gates.ps1`.
- Коммиты: `fix(security): …` · `Refs: SQ-x · SEC-###`.

## 9. Program DoD

- [x] Program + Trust map + Backlog живые  
- [x] SAST расширен + fail-on-new задокументирован  
- [x] DAST lab скрипт + nightly workflow  
- [x] Critical=0; High закрыты/mitigated (см. backlog)  
- [x] Staging не в prod compose (CI check-prod-no-staging)  
- [x] Acceptance consistency — не ломать false-green  

## 10. Связанные документы

- [`ERA-Trust-Boundary-Map.md`](ERA-Trust-Boundary-Map.md)
- [`ERA-Security-Backlog.md`](ERA-Security-Backlog.md)
- [`../ERA-UI-Shell-Theme-Matrix.md`](../ERA-UI-Shell-Theme-Matrix.md) (login/redirects)
- [`.semgrep/`](../../.semgrep/)
