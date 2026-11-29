# ERA Office — Scenario Depth Wave B Plan (Гос-витрина)

**Дата:** 4 августа 2026 г.  
**Статус:** Executed 2026-08-04 — seed script + Corp-Lab-Demo 30-min/HTTPS; GT-05 remains open; live TE signature = ops  
**Targets: Browser ✅ · Solo ❌ (не витрина) · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](../../Office-Scenario-Depth-Control.md) §3–4.2  
**Зависимость:** Wave [A](Office-Stage-SD-Wave-A-Plan.md) шаги **A1–A3** (templates, autosave/recovery, PDF) минимум `[x]`  
**Связано:** [Corp-Lab-Demo](../../Office-Stage-Corp-Lab-Demo.md) · [Tech-Eval-Gap-List](../../Office-Tech-Eval-Gap-List.md) · [Tech-Eval-Runbook](../../Office-Tech-Eval-Runbook.md) · [Pilot-Readiness](../../Office-Pilot-Readiness-Checklist.md)

## Цель

Тендерный показ за ~30 минут: Corporate desktop (или browser stand) → tenant Workspace → сценарий на **той же** начинке, что Wave A. Без второго UI и без Hybrid.

## Порядок задач

| Step | ID | Зависимости |
|------|-----|-------------|
| B1 | GT-01 Demo tenant + seed | Wave A templates существуют |
| B2 | GT-02 HTTPS customer-like | deploy profile |
| B3 | GT-04 30-min Corp scenario | B1; Corp shell S4 |
| B4 | GT-03 TE sign-off path | B3 runnable; Tech-Eval checklists |
| B5 | GT-05 RT-O09 | **не** блокер закрытия Wave B; отдельный pilot exit |

---

## GT-01 — Demo tenant + seed

| | |
|--|--|
| **Deliverable** | Документированный и воспроизводимый seed: tenant, пользователи lab, папки Drive, объекты из templates Wave A |
| **Paths** | bootstrap SQL / `scripts/` seed (как укажет существующий deploy); GAP-TE-01 |
| **AC** | Чистый стенд → один скрипт/runbook → можно открыть Drive с seed-доками |
| **Evidence** | log + Control GT-01 `[x]` |

## GT-02 — HTTPS customer-like URL

| | |
|--|--|
| **Deliverable** | Profile/runbook: TLS termination, URL вида customer-like; GAP-TE-02 |
| **Paths** | `deploy/` · Tech-Eval docs · Corp-Lab-Demo env section |
| **AC** | Corporate `server_url` на https://… открывает `/drive/` без mixed-content блокеров WebView |
| **Evidence** | Control GT-02; Corp-Lab-Demo checklist row |

## GT-03 — TE sign-off path

| | |
|--|--|
| **Deliverable** | Ясный путь к подписи технаря (Drive/Docs/Tables) **или** зафиксированный residual list в Product-Readiness |
| **Paths** | Tech-Eval-Checklist · Product-Readiness Demo/TE columns · Gap-List |
| **AC** | Либо живая подпись (дата/кто), либо 🟡 с enumerated residuals — без «вроде готово» |
| **Evidence** | Control GT-03; Matrix update |

## GT-04 — 30-min scenario on Corporate / stand

| | |
|--|--|
| **Deliverable** | Расширить Corp-Lab-Demo + Tech-Eval-Runbook: шаблон → правка → save → PDF/export → share/Drive |
| **Paths** | [`Office-Stage-Corp-Lab-Demo.md`](../../Office-Stage-Corp-Lab-Demo.md); Tech-Eval-Runbook |
| **AC** | Чеклист пройден на staging с Corporate shell (`ERA_OFFICE_PROFILE=corporate`) |
| **Evidence** | dated checklist или report log; Control GT-04 |

Сценарий должен использовать **Wave A** capabilities (templates/PDF), не обходить их скриншотами.

## GT-05 — Field / pilot RT-O09

| | |
|--|--|
| **Deliverable** | Трекинг в Pilot-Readiness; **не** требуется для статуса «Wave B plan executed» |
| **AC** | Статус в Control GT-05 обновляется при движении pilot; закрытие Wave B допускается при GT-05 `[ ]` |
| **Evidence** | Pilot-Readiness / Gap-List |

---

## Exit Wave B

- GT-01, GT-02, GT-04: `[x]`  
- GT-03: `[x]` (подпись) или `[x]` с residual enumeration в Matrix  
- GT-05: may remain `[ ]`  
- Product-Readiness Corporate Demo ссылается на обновлённый Corp-Lab-Demo  

## Out of scope

Solo Store publish, Hybrid, новый редактор, закрытие всего Pilot field как обязательный gate Wave B.
