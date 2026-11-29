# ERA Office — Scenario Depth Wave TA Plan (Tables H2H none → lite, S/M/L + ui)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.14 TA-01…54 (TA1–TA4 + **TA-UI**)  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.14  
**Связано:** Lab-Demo · Product-Readiness · H2H Tables canvas · [`ERA-Tables-vs-Excel.md`](ERA-Tables-vs-Excel.md)

## Цель

1. Поднять **35** H2H-строки ERA Tables с `era=none` и Effort **S / M / L** до **lite** (honest).  
2. **Amendment:** поднять **все** строки с `era=ui` (любой Effort: S/M/L/XL/Epic/—) до **lite** в этой же волне — pack **TA-UI** (~19 строк).

**Балл:** +1×35 (none→lite) + +0.5×19 (ui→lite) ≈ **+44.5**. Стены Effort `—` с `era=none` (VBA/PQ/LAMBDA…) — **не** трогаем.

## Dual-target

1. Core: [`crates/era-tables-core`](../crates/era-tables-core) (`calc.rs`, named ranges, circular detect).  
2. UI: [`ui/tables/web/wave_ta.js`](../ui/tables/web/wave_ta.js) + menus in `index.html` / `app.js`.  
3. Solo mirror: `apps/era-office-desktop/src-tauri/assets/tables-web/`.  
4. `Targets: Browser | Solo | Corporate`.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| TA1 | Formulas S/M | TA-01…12 |
| TA2 | Formulas L + named + circ | TA-13…21 |
| TA3 | File / View / Edit chrome | TA-22…27 |
| TA4 | Insert / Format / Data / Charts / Review | TA-28…35 |
| TA-UI | All canvas `era:ui` (any Effort) | TA-36…54 |

```mermaid
flowchart LR
  TA1[TA1 Formulas SM] --> TA2[TA2 Formulas L]
  TA2 --> TA3[TA3 Chrome]
  TA3 --> TA4[TA4 Data UI]
  TA4 --> TAUI[TA-UI pack]
```

---

## TA1 — Formulas S/M

| ID | Feature | Lite deliverable | Honesty |
|----|---------|------------------|---------|
| TA-01 | ISBLANK / ISTEXT / ISNUMBER | Live in `calc.rs` | |
| TA-02 | COUNTA / COUNTBLANK | Live | |
| TA-03 | IFS / SWITCH | Live | ≠ Excel quirks |
| TA-04 | IFERROR / IFNA / ISERROR | Live on `#N/A`/`#VALUE!`/… | |
| TA-05 | Text LEFT/RIGHT/MID/LEN/TRIM | Live | |
| TA-06 | Text CONCAT/TEXTJOIN/TEXT/VALUE | Live subset | TEXT format lite |
| TA-07 | Text UPPER/LOWER/PROPER/SUBSTITUTE/FIND | Live | |
| TA-08 | Date TODAY/NOW/DATE/TIME | Live (serial days) | ≠ Excel 1900 leap quirk |
| TA-09 | Date YEAR/MONTH/DAY/EOMONTH/EDATE | Live | |
| TA-10 | Math POWER/SQRT/EXP/LN/LOG/PI | Live | |
| TA-11 | Insert Functions menu (TA pack) | Menu items | |
| TA-12 | Formula bar insert templates | Templates | |

## TA2 — Formulas L + named + circular

| ID | Feature | Lite deliverable | Honesty |
|----|---------|------------------|---------|
| TA-13 | COUNTIFS / SUMIFS / AVERAGEIFS | Live multi-criteria | |
| TA-14 | VLOOKUP / HLOOKUP | Exact match | No approx binary |
| TA-15 | INDEX / MATCH | Basic | |
| TA-16 | NETWORKDAYS / WORKDAY / DATEDIF | Live subset | Holidays optional |
| TA-17 | Finance PMT/FV/PV (+ NPV/IRR lite) | Live | ≠ Excel IRR edge |
| TA-18 | Stats MEDIAN/STDEV/VAR/PERCENTILE | Live | PERCENTILE inc |
| TA-19 | SUMPRODUCT | Live pairwise | |
| TA-20 | Named ranges define + in formulas | Model + resolve | |
| TA-21 | Circular ref detect (+ Engine row) | `#CIRC!` detect | Iterate = wall later |

## TA3 — File / View / Edit chrome

| ID | Feature | Lite deliverable | Honesty |
|----|---------|------------------|---------|
| TA-22 | Page setup | Margins / orientation / fit print CSS | ≠ Excel pageSetup XML |
| TA-23 | Print titles / repeat rows | Repeat header rows on print | |
| TA-24 | Headers / footers + page numbers | Print header/footer | |
| TA-25 | Fill series | Dates / numbers drag-fill | |
| TA-26 | Show formulas | Formula view toggle | |
| TA-27 | Split window | Dual scroll panes lite | ≠ multi-window |

## TA4 — Insert / Format / Data / Charts / Review

| ID | Feature | Lite deliverable | Honesty |
|----|---------|------------------|---------|
| TA-28 | Insert image | data-URL overlay | ≠ floating DrawingML |
| TA-29 | Conditional formatting — highlight | Rule list lite | ≠ Excel CF engine |
| TA-30 | Cell styles / theme | Preset styles | ≠ theme XML |
| TA-31 | Data validation list/range/number | Client gate + banner | |
| TA-32 | Remove duplicates | Active column / range | |
| TA-33 | Text to columns | Split delimiter | |
| TA-34 | Combo chart | SVG bar+line stub | ≠ chart engine |
| TA-35 | Workbook protect structure | Block add/rename/delete sheet | ≠ password crypto |

## TA-UI — all canvas `era:ui` (any Effort) → lite

| ID | Feature | Lite deliverable | Honesty |
|----|---------|------------------|---------|
| TA-36 | New from template | Drive/template path | |
| TA-37 | Print polish | Page-setup CSS + browser print | ≠ Excel print engine |
| TA-38 | Paste formulas / formats | Internal clip buffer | |
| TA-39 | Find & replace deepen | Values + formulas; match-case | |
| TA-40 | Go To / name box | Prompt + address box | |
| TA-41 | Zoom | Toolbar + menu | |
| TA-42 | Show / hide gridlines & headers | CSS toggle | |
| TA-43 | Hyperlink | Insert URL into cell | |
| TA-44 | Symbol / special chars | Common symbols picker | |
| TA-45 | Date / time formats + locale | AZ/RU/ISO presets | ≠ full locale engine |
| TA-46 | Format painter | Capture → apply on next click | |
| TA-47 | Formula autocomplete / insert function UI | Datalist + Functions menu | |
| TA-48 | Dependency / precedence note | Status honesty (one-pass; `#CIRC!`) | ≠ Excel dirty graph |
| TA-49 | Multi-key sort | Client multi-key reorder | ≠ engine multi-key |
| TA-50 | Chart title / legend / labels | Edit chart meta lite | |
| TA-51 | Chart data range edit | Range prompt → redraw | |
| TA-52 | Threaded comments | Notes rail / local thread lite | ≠ Excel threads |
| TA-53 | Audit / previous authors lite | Versions + presence dialog | |
| TA-54 | Conflict resolution honesty | OpLog last-write banner | |

## Exit checklist

- [x] Control §4.14 TA-01…54 `[x]`  
- [x] Canvas none∧S/M/L = 0  
- [x] Canvas `era:ui` = 0 (TA-UI)  
- [x] Lab-Demo TA rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-tables-core` PASS  

## Evidence

- Code: `crates/era-tables-core/src/calc.rs` · `ui/tables/web/wave_ta.js`  
- Solo: `apps/era-office-desktop/src-tauri/assets/tables-web/`  
- Canvas: `tables-h2h-excel-libre` era→lite for TA + TA-UI rows  
- Tests: `cargo test -p era-tables-core` (35 passed; wave_ta golden)

## Out of scope (Wave TB+)

VBA · Power Query · LAMBDA/LET · external links · Solver · Pivot engine · Add-ins · XLOOKUP / dynamic arrays · none∧XL/Epic walls

## Roadmap TB–TF

| Wave | Filter | Target |
|------|--------|--------|
| TB | none ∧ XL/Epic/`—` | lite or wall-honesty |
| TC | lite ∧ S/M/L | mid |
| TD | lite ∧ XL/Epic/`—` | mid / wall |
| TE | mid ∧ S/M/L | deep |
| TF | mid ∧ XL/Epic/`—` | deep |
