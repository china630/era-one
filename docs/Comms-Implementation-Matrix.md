# ERA Communications — Implementation Matrix (evidence-based)

**Дата:** 4 августа 2026 г. (Deepen D0–D4 · CD-M lab closeout)  
**Приёмка:** [`Comms-Acceptance-System.md`](products/Comms-Acceptance-System.md)  
**Готовность продукта:** [`Comms-Product-Readiness-Matrix.md`](Comms-Product-Readiness-Matrix.md)  
**Deepen:** [`Comms-Deepen-Spec.md`](Comms-Deepen-Spec.md)  
**Канон:** [`ERA-Product-Acceptance-Standard.md`](products/ERA-Product-Acceptance-Standard.md)

**Легенда:** ✅ proof · 🟡 partial · `[ ]` нет · ⏸ поле · **Pilot lab** ≠ **Pilot field**

---

## Сводка изданий

| Издание | Disk | Scaffold / Lab | Pilot lab | Pilot field | Edition |
|---------|------|----------------|-----------|-------------|---------|
| Mail Server | ✅ | ✅ AuthZ + protocols; core status via ERA_MAIL_CORE_ADDR | [x] staging RT-01…08 | [ ] RT-09 ⏸ | **mvp** |
| Mail Client webmail | ✅ | ✅ OIDC/BFF + PKCE + policy JWT + lab banner | [x] RT-05 lab | [ ] | roadmap |
| Mail Connect | ✅ | ✅ AuthZ + Vault interface + live IMAP | [x] dovecot-lab / unit | [ ] RT-10 | **mvp** |
| Migration | ✅ | ✅ network IMAP + delta dedup + audit | [x] lab | [ ] cutover | **mvp** |
| Outlook Bridge | ✅ | ✅ AuthZ + 100MiB limit + upstream_mode | [x] lab | [ ] | **mvp** |
| Mail Moderation | ✅ | ✅ admin AuthZ + holds UI | [x] lab native | ⏸ IceWarp | **mvp** |
| Chat | ✅ | ✅ AuthZ + healthz stub contract | [x] lab | [ ] | **mvp** |
| Conference | ✅ | ✅ AuthZ + livekit/stub healthz | [x] lab | [ ] | **mvp** |
| Comms AI | ✅ | ✅ AuthZ + heuristic honesty | [x] lab | [ ] | **mvp** |

---

## PRD AC-C*

| AC | Proof | Scaffold | Pilot lab | Pilot field | Note |
|----|-------|----------|-----------|-------------|------|
| **AC-C1** | AuthZ; PG; core non-stub status; SMTP/IMAP TLS | ✅ | [x] | [ ] | D0-1 |
| **AC-C2** | OIDC PKCE + staging token + BFF Bearer | ✅ | [x] | [ ] | D2 lab; browser IdP field open |
| **AC-C3** | Autodiscover golden | ✅ | [x] | [ ] | staging RT-08 |
| **AC-C4** | REST 413 + SMTP 552 | ✅ | [x] | [ ] | staging RT-07 |
| **AC-C5** | Drive attach JWT + license deny | ✅ | [x] | [ ] | D0-2 |
| **AC-C6** | Connect AuthZ + live IMAP / stub=0 | ✅ | [x] | [ ] | D4 lab |
| **AC-C7** | CH require + readyz 503 if missing | ✅ | [x] | [ ] | D0-3 |
| **AC-C8** | CalDAV AuthZ + staging | ✅ | [x] | [ ] | Outlook field open |
| **AC-C9** | EWS AuthZ + staging | ✅ | [x] | [ ] | Outlook field open |

### Upsell / roadmap

| Area | Scaffold | Pilot lab | Pilot field | Note |
|------|----------|-----------|-------------|------|
| AC-MIG | ✅ | [x] | [ ] | CD-M-03…06 lab |
| Bridge | ✅ | [x] | [ ] | CD-M-09 100MiB |
| AC-MM | ✅ | [x] | ⏸ | CD-M-10 holds UI |
| Chat / Conf / AI | ✅ | [x] | [ ] | CD-M-11…13 healthz stubs |

Partner / `ga`: [`reports/comms-rt09-skip.md`](../reports/comms-rt09-skip.md).
