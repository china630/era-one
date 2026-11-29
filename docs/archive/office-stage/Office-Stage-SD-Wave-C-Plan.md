# ERA Office — Scenario Depth Wave C Plan (Solo Store витрина)

**Дата:** 4 августа 2026 г.  
**Статус:** Listing-ready scaffold 2026-08-04 — SS-07/04/06/03 path; SS-05 human upload remains `[ ]`  
**Targets: Browser ❌ · Solo ✅ · Corporate ❌**  
**Канон:** [`Office-Scenario-Depth-Control.md`](../../Office-Scenario-Depth-Control.md) §4.3  
**Зависимость:** Wave [A](Office-Stage-SD-Wave-A-Plan.md) A1–A3 минимум (чтобы Store-витрина показывала ту же глубину сценария)  
**Уже сделано:** SS-01 Lab pack · SS-02 SKU matrix ([SKU-Distro](../../Office-Stage-Solo-SKU-Distro.md), [Lab-Demo](../../Office-Stage-Solo-Lab-Demo.md))  
**Связано:** Wave [B](Office-Stage-SD-Wave-B-Plan.md) (параллельно после A; не блокирует C)

## Цель

От lab portable pack к **готовности listing**: NSIS smoke, EV config slots, brand slots, license UX. Partner Center upload — ops human gate (SS-05), не автоматический `[x]` в коде.

## Порядок задач

| Step | ID | Зависимости |
|------|-----|-------------|
| C1 | SS-07 License activate UX | Solo shell |
| C2 | SS-03 NSIS install smoke | overlays + tauri-cli/NSIS |
| C3 | SS-04 EV sign config slots | docs only until cert exists |
| C4 | SS-06 Brand icons / screenshots brief | designer |
| C5 | SS-05 Partner Center upload | human ops; after C2–C4 |

Можно параллелить C1 с Wave B; C2 требует Windows + NSIS tooling.

---

## SS-03 — NSIS install smoke

| | |
|--|--|
| **Deliverable** | Полный `build-office-sku.ps1 -Sku <x>` (не только `-SkipBundle`) + чеклист: install, file assoc, `era-office://`, uninstall |
| **Paths** | [`scripts/build-office-sku.ps1`](../../../scripts/build-office-sku.ps1); `tauri.conf.sku-*.json`; SKU-Distro |
| **AC** | Хотя бы один SKU (docs) + suite: installer собирается; assoc/protocol verified **или** residual залогирован (тогда deep-link plugin follow-up) |
| **Evidence** | `reports/office-sku-nsis-*.log` + Control SS-03 |

## SS-04 — EV / code signing config

| | |
|--|--|
| **Deliverable** | Задокументированные слоты `certificateThumbprint` / `timestampUrl` / CI secrets; **без** секретов в git |
| **Paths** | SKU-Distro EV table; optional commented example in tauri conf docs |
| **AC** | Ops может включить подпись по runbook; репозиторий чист от `.pfx`/паролей |
| **Evidence** | Control SS-04 `[x]` when slots documented; actual signing may stay `[ ]` until cert purchased |

## SS-05 — Partner Center listing upload

| | |
|--|--|
| **Deliverable** | Ops checklist only (4 SKUs + privacy URL + screenshots) |
| **AC** | Checklist complete in SKU-Distro; `[x]` только после реального upload человеком |
| **Evidence** | Control SS-05 — default `[ ]` |

## SS-06 — Branded icons / screenshots

| | |
|--|--|
| **Deliverable** | Brief для дизайнера + замена `icons/sku-*` placeholders; Store screenshot slot list |
| **Paths** | `apps/era-office-desktop/src-tauri/icons/`; SKU-Distro |
| **AC** | Checklist items for assets; placeholders marked until brand arrives |
| **Evidence** | Control SS-06 |

## SS-07 — License activate UX

| | |
|--|--|
| **Deliverable** | UI: вставить ERA1 token / показать demo status; не только `ERA_SOLO_LICENSE` env |
| **Paths** | Solo launcher UI или in-SPA Solo settings; `license.rs` / commands; boot skin |
| **AC** | User activates module license from UI; save over demo cap works when token valid |
| **Evidence** | unit + Lab-Demo row; Control SS-07 |
| **Targets** | Browser ❌ · Solo ✅ · Corporate ❌ |

---

## Exit Wave C (code/scaffold)

- SS-03: `[x]` or residual documented  
- SS-04: documentation `[x]`  
- SS-06: brief `[x]` (final art may lag)  
- SS-07: `[x]`  
- SS-05: may remain `[ ]` — Wave C «listing-ready» ≠ «published»  
- Product-Readiness: Sell Solo = lab/internal until SS-05 + EV live  

## Lab regression (обязательно)

После C1/C7: `smoke-office-solo-lab.ps1` + pack; Lab-Demo GUI rows for license + Wave A features.

## Out of scope

Partner Center automation, EV certificate purchase as engineering task, Mail/AI Solo SKU, Hybrid Drive.
