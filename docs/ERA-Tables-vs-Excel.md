# ERA Tables vs Microsoft Excel — honest limits



**Дата:** 6 августа 2026 г.  

**Издание:** ERA Tables (`.erat`) · Platform + Solo  

**PRD:** [`PRD-Office-P2.md`](products/PRD-Office-P2.md) · ADR: [`0026-sovereign-office-engine.md`](adr/0026-sovereign-office-engine.md)  

**H2H matrix:** Cursor canvas `tables-h2h-excel-libre.canvas.tsx` (Excel · Libre Calc · МойОфис Таблица)  

**Inventory:** [`Office-UI-Feature-Inventory.md`](Office-UI-Feature-Inventory.md) §Tables (`TBL-*`)  

**Wave TA:** [`Office-Stage-SD-Wave-TA-Plan.md`](Office-Stage-SD-Wave-TA-Plan.md) — executed (TA-01…54)  
**Waves TB–TF:** [`Office-Stage-SD-Wave-TB-TF-Plan.md`](Office-Stage-SD-Wave-TB-TF-Plan.md) — executed (ladder to deep)

## Позиционирование

«Типовые отчёты и расчёты **в контуре**» (air-gap / Drive / Solo) — **не** полный Excel.  

Балл H2H — покрытие сценариев по канону глубины; `deep` ≠ twin calc/chart/Pivot Excel.  

После Waves TA–TF: canvas catalog **268/282 (95%)**; deep=134; **Plan A 2026-08-13:** in-scope open = **0**; 7 walls stay in catalog as `closed wall / out of scope` (VBA · PQ · LAMBDA · external links · Solver · Add-ins · track-changes) — not backlog.



## Что есть сейчас (lab / thick MVP)



| Capability | Reality (2026-08) |

|------------|-------------------|

| Native format | `.erat` — SSOT; Drive bind Platform; Solo local path |

| Grid | Engine **10 000 rows × 621 cols** (A–WW); UI viewport expand-on-scroll |

| Sheets | **Multi-sheet** tabs + active sheet; structure protect lite |

| Formulas (live) | See **Live formula list** below — one-pass recalc; circular → `#CIRC!` (no iterate); named ranges resolve |

| Lookups | `VLOOKUP` / `HLOOKUP` / `INDEX` / `MATCH` / `XLOOKUP` / `CHOOSE` / `OFFSET` — **exact match** (INDIRECT same-sheet only) |

| Format | Number/percent/date locale presets, bold/align/wrap, per-side borders, merge, CF highlight lite, cell style presets, format painter |

| View | Freeze / freeze panes, zoom, gridlines toggle, show formulas, split panes lite |

| Edit | Fill down/right/series, find/replace (values+formulas), paste values/formulas/formats, Go To |

| Data | Sort + multi-key client lite, AutoFilter, validation lite, dedupe, text-to-columns, Subtotal/Consolidate/What-if/Scenarios stubs |

| Charts | Client **SVG** bar/line/pie/combo + sparkline — shared `chart_to_svg` in `era-tables-core`; legend/axis labels; persist on `charts[]`; **≠ Excel chart engine / DrawingML** |

| Protect | Sheet + ranges + workbook structure lite |

| Notes | Cell notes rail; threaded comments honesty lite |

| I/O | **xlsx** multi-sheet progressive formulas; **ODS** (ERA+); **CSV**; print/page setup CSS + browser PDF; **xlsx export skips chart embed** (charts stay in `.erat`) |

| Co-edit | WS OpLog fan-out + presence; **ADR-0028 Class A** last-write lab — conflict honesty banner |
| Macros | **VBA runtime never** (ADR-0032). Path: migrate `.xlsm` → Era Script (AST+EOM+optional on-prem LLM); see [Script-Migration Master](Office-Stage-Script-Migration-Master-Plan.md) |

| Storage | Platform: ERA Drive only (fail-closed without token). Solo: local `.erat` (demo cell-cap) |

| License | Module `office-tables`; fail-closed |



**Paths:** `ui/tables` · `crates/era-tables-core` · `services/platform/tables-engine` · Solo `assets/tables-web`.



### Live formula list (`era-tables-core` / `calc.rs`)



| Pack | Functions |

|------|-----------|

| Core | `SUM`, `AVERAGE`/`AVG`, `MIN`, `MAX`, `ROUND`, `COUNT`, `COUNTIF`, `IF` |

| Type / logic | `ISBLANK`, `ISTEXT`, `ISNUMBER`, `COUNTA`, `COUNTBLANK`, `IFS`, `SWITCH`, `IFERROR`, `IFNA`, `ISERROR`, `AND`, `OR`, `NOT`, `XOR` |
| Criteria | `SUMIF`, `AVERAGEIF`, `COUNTIFS`, `SUMIFS`, `AVERAGEIFS` |
| Text | `LEFT`, `RIGHT`, `MID`, `LEN`, `TRIM`, `CONCAT`/`CONCATENATE`, `TEXTJOIN`, `TEXT`, `VALUE`, `UPPER`, `LOWER`, `PROPER`, `SUBSTITUTE`, `FIND` |
| Date | `TODAY`, `NOW`, `DATE`, `TIME`, `YEAR`, `MONTH`, `DAY`, `EOMONTH`, `EDATE`, `NETWORKDAYS`, `WORKDAY`, `DATEDIF` |
| Math | `POWER`, `SQRT`, `EXP`, `LN`, `LOG`, `PI`, `ABS`, `INT`, `MOD`, `SIGN` |
| Lookup | `VLOOKUP`, `HLOOKUP`, `INDEX`, `MATCH`, `XLOOKUP`, `CHOOSE`, `OFFSET`, `INDIRECT` (exact / same-sheet) |
| Finance | `PMT`, `FV`, `PV`, `NPV`, `IRR` (lite) |

| Stats | `MEDIAN`, `STDEV`/`STDEV.S`, `VAR`/`VAR.S`, `PERCENTILE`, `SUMPRODUCT` |

| Engine | Named ranges in formulas; circular detect → `#CIRC!` |



## Чего нет (намеренно — closed walls / out of scope)

Plan A 2026-08-13: catalog rows stay; **in-scope open = 0**. Not product: VBA · PQ · LAMBDA · Solver · Add-ins · external links · track-changes.



| Wall | Note |

|------|------|

| **VBA / macros / XLSM execute** | `TBL-VBA` 🚫 never |

| **Power Query / Get & Transform engine** | Import wizards only if ever; no M engine |

| **Excel calc quirk-parity / 400+ functions** | Curated gov set is the goal |

| **LAMBDA / LET / modern Excel dynamic-array parity** | Out of scope (canvas Effort `—`) |

| **PivotTables as Excel Pivot** | Crosstab wizard + `SUMIFS`/`COUNTIFS` analytics — **≠ Pivot cache / calculated fields / Power Query** (no fake Pivot) |

| **Solver** | Closed wall |

| **Add-ins / COM / Office.js** | Contour has no marketplace |

| **External workbook links / IMPORTRANGE-class** | Air-gap invariant |

| **GPL Libre/OnlyOffice runtime** | Rejected (ADR-0026) |

| **Approximate VLOOKUP / iterative circular** | Exact only; iterate = wall (Wave TB+) |



## Где ERA сильнее по сценарию (не по calc)



- Air-gap / no phone-home  

- Solo offline SKU + Platform Workspace one shell  

- Drive ACL + versions as sole Platform storage  

- Sovereign engine + SBOM path  

- License-gated module fail-closed  

- Honest banners (dropped OOXML, sync mode, OpLog limits)



## H2H scoring (same as Docs)



- Competitors: `full=2 · partial=1 · none=0`  

- ERA: `deep=2 · mid=1.5 · lite=1 · ui=0.5 · none=0`  

- Max = features × 2 on the Tables canvas  

- Wave TA–TF executed; Plan A: in-scope open = 0 (walls closed OOS)



## Suggested next depth slices



1. Human TE sign-off / RT-O09 / Store EV — not more ladder rows  

2. **Do not chase as product:** VBA, PQ, LAMBDA, Solver, Add-ins, external links, track-changes, Pivot Epic, dynamic-array spill, quirk parity

### Charts floor (Paper-05)

- **Model:** `ChartSpec` — `chart_type`, `range`, `title`, optional `series[]`, `legend`, `x_label`, `y_label`.
- **Engine:** `era-tables-core::chart_to_svg` — deterministic SVG for bar/line/pie/combo; golden `testdata/chart_bar.golden.svg`.
- **UI:** `wave_paper05.js` — legend/labels, type switch, re-render on grid paint.
- **Export honesty:** xlsx carries cells/formulas only; chart specs are not embedded (no PNG/DrawingML in this wave).

### Analytics ≠ Pivot

Crosstab wizard (`wave_ladder.js`) builds grouped summaries from a source range — **not** an Excel PivotTable cache, slicers, or calculated fields. For pivot-like rollups use crosstab + criteria formulas (`SUMIFS`, `COUNTIFS`, `SUBTOTAL`). Do not market as «Pivot».



## Related



- [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) — Wave TA executed; next TB  

- [`Office-OSS-Delta.md`](Office-OSS-Delta.md) §Tables  

- [`Office-Product-Readiness-Matrix.md`](Office-Product-Readiness-Matrix.md) — Tables: не Excel; TE sign-off open  

- [`Office-Stage-Solo-Lab-Demo.md`](Office-Stage-Solo-Lab-Demo.md)


