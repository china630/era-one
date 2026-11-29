# ERA Office — Paper Wave 05: Tables charts floor + analytics narrative

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)  
**Wave ID:** `PAPER-05`  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Effort:** L (charts) + S (Pivot narrative)  
**Depends on:** Tables H2H TB–TF · `ChartSpec` on sheet tab · SVG bar/line/combo stubs  
**Unblocks:** PDF tables with charts (Paper-03) · TE «смета + диаграмма»  
**Goal contribution:** close “toy charts” gap vs Calc/Excel perception without Pivot engine

---

## 1. Цель

### Charts floor (must)

1. **Data model:** multi-series ranges, chart type enum (`bar|line|pie|combo`), title, legend on/off, axis labels lite.  
2. **Render:** deterministic SVG (or canvas) from model — not one-off DOM hacks.  
3. **Edit:** change range / type / title without recreating.  
4. **Persist:** in `.erat` sheet tab `charts[]` (already exists — thicken).  
5. **Export:** xlsx chart **honesty** (embed image or skip with banner) — document choice.  
6. **Print/PDF:** rasterize SVG to image in Paper-03 job when available.

### Analytics narrative (must, docs)

1. Crosstab wizard remains **≠ Excel Pivot**.  
2. PRD / vs-Excel / sell sheet: «аналитика: crosstab + формулы SUMIFS; не Pivot cache / не Power Query».  
3. Inventory Pivot rows stay wall or crosstab deep — **no fake Pivot**.

**Не цель:** Excel DrawingML chart XML parity · PivotTables · sparklines Excel engine · 3D charts.

---

## 2. As-is

| Item | Reality |
|------|---------|
| `ChartSpec` | `chart_type`, `range`, `title`, `series[]`, `legend`, `x_label`, `y_label` on `SheetTab` |
| Engine | `era-tables-core::chart_to_svg` — bar/line/pie/combo deterministic SVG |
| UI | `wave_paper05.js` — legend/labels, type switch, paint-hook re-render; dual-target synced |
| H2H | Charts area mostly deep after ladder |
| Export | xlsx **skip embed** — comment + UI banner; charts in `.erat` only |
| Honesty | ≠ chart engine / ≠ Pivot — [`ERA-Tables-vs-Excel.md`](ERA-Tables-vs-Excel.md) |

Gap closed for Paper-05 floor; PDF rasterize deferred to Paper-03.

---

## 3. Work packages

### P05-A — Model & engine

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P05-A1 | Extend `ChartSpec`: `series[]` or `ranges[]`, `legend`, `x_label`, `y_label` | `era-tables-core` | serde tests ✅ |
| P05-A2 | `SetCharts` op already — validate schema | sync | ✅ |
| P05-A3 | Pure function `chart_to_svg(spec, values) -> String` | `chart_svg.rs` | golden SVG ✅ |

### P05-B — UI

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P05-B1 | Chart dialog: type, range, title, legend | `ui/tables` / `wave_paper05.js` | ✅ |
| P05-B2 | Re-render on data change (hook paint / recalc notify) | `addPaintHook` | ✅ |
| P05-B3 | Combo chart uses shared renderer | wave_paper05 combo | ✅ |
| P05-B4 | Solo sync | assets | ✅ |

### P05-C — I/O honesty

| ID | Task | AC |
|----|------|-----|
| P05-C1 | xlsx export: embed PNG/SVG as image **or** drop + banner — pick one, document | convert.rs comment + export UI banner ✅ |
| P05-C2 | Import: ignore foreign charts with dropped-features banner | existing import path |
| P05-C3 | ODS: best-effort or honesty | unchanged |

### P05-D — Narrative

| ID | Task | AC |
|----|------|-----|
| P05-D1 | vs-Excel charts + Pivot sections rewritten | ✅ |
| P05-D2 | PRD-Office-P2 / Vision one paragraph | deferred |
| P05-D3 | Crosstab About string «≠ Pivot» | wave_ladder existing |
| P05-D4 | Canvas notes if needed | deferred |

### P05-E — Closeout

| ID | Task | AC |
|----|------|-----|
| P05-E1 | goldens + `cargo test -p era-tables-core` | ✅ 46/46 PASS |
| P05-E2 | Lab-Demo chart smoke | manual |
| P05-E3 | Matrix / Control Paper-05 | ✅ Rhyg / GA checklist |
| P05-E4 | Master executed | ✅ |

---

## 4. Exit checklist

- [x] Multi-series bar+line+pie from shared renderer  
- [x] Persist + reload chart  
- [x] Export policy documented and implemented (skip embed)  
- [x] Pivot narrative locked (no engine)  
- [x] Dual-target synced  

---

## 5. Evidence

```
cargo test -p era-tables-core
# 43 lib + 3 gov_corpus = 46 PASS (2026-08-06)
# chart_svg::chart_bar_golden_svg — testdata/chart_bar.golden.svg
# model::chart_spec_backward_compat_serde
# model::chart_spec_multi_series_roundtrip
```

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Scope creep to Excel charts | Cap types to 4 |
| Perf on 10k rows | Chart samples max N points with warning |

---

## 7. Handoff

Paper-03 PDF should call chart SVG→image. Paper-08 may include xlsx with chart fixture.
