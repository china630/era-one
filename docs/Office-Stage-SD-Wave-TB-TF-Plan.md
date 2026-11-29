# ERA Office — Scenario Depth Waves TB–TF (Tables H2H ladder to deep)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.15–4.19  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Зависимость:** [Wave TA](Office-Stage-SD-Wave-TA-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · canvas `tables-h2h-excel-libre` · [`ERA-Tables-vs-Excel.md`](ERA-Tables-vs-Excel.md)

## Цель

Закрыть полный Tables H2H ladder **без пауз**:

| Wave | Filter | Target | Result |
|------|--------|--------|--------|
| **TB** | none ∧ XL/Epic/`—` | lite \| wall | XL/Epic → lite; `—` walls stay **none** |
| **TC** | lite ∧ S/M/L | mid | batch mid thicken |
| **TD** | lite ∧ XL/Epic/`—` | mid | dirty/recalc + invariants |
| **TE** | mid ∧ S/M/L | deep | honest deep |
| **TF** | mid ∧ XL/Epic/`—` | deep | honest deep |

**Canvas exit:** deep **134** · none **7** (walls) · score **268/282 (95%)**.

## Dual-target

1. Core: `crates/era-tables-core` — AND/OR/NOT/XOR · INT/ABS/MOD/SIGN · XLOOKUP · CHOOSE · OFFSET · INDIRECT (same-sheet).  
2. UI: [`ui/tables/web/wave_ladder.js`](../ui/tables/web/wave_ladder.js) + menus in `index.html`.  
3. Solo: `apps/era-office-desktop/src-tauri/assets/tables-web/`.

## Walls (stay `era=none`)

LAMBDA/LET · External workbook links · Solver · Power Query · Track changes (legacy) · VBA/XLSM · Add-ins/COM/Office.js.

## Evidence

- `cargo test -p era-tables-core`  
- Canvas callout Waves TA–TF · Control §4.15–4.19  

## Out of scope

Excel twin · Pivot cache · DrawingML charts · CryptoPro · GPL runtimes · Pres H2H (next surface)
