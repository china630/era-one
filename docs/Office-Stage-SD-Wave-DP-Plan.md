# ERA Office — Scenario Depth Waves DP-D / DP-T / DP-P (Deep polish)

**Дата:** 7 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.29  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Зависимость:** NX–NC donor extras deep · H2H canvases  

## Цель

Polish-pass по уже `era=deep` строкам с honesty-маркерами — без раздувания score и без снятия walls.

| Wave | Product | Focus |
|------|---------|-------|
| **DP-D** | Docs | Pageless↔print reminder · @mention rail CSS · PDF close-out menu path |
| **DP-T** | Tables | Named function persist · FILTER scalar status · crosstab pivot lite label |
| **DP-P** | Pres | Notes co-edit placeholder · Q&A layout · embed stale-link copy |

## Dual-target

- Docs: `ui/docs/web/wave_nx.js` (DP hooks)  
- Tables: `ui/tables/web/wave_ladder.js` + `app.js` named_functions  
- Pres: `ui/presentations/web/wave_ladder.js`  
- Solo: assets synced  

## Evidence

- `cargo test -p era-tables-core --lib wave_nx_named_function_and_filter_scalar` PASS  
- Canvas notes tagged `polish 2026-08-07` on shortlist rows  
- Control §4.29  

## Out of scope

Re-opening walls · Word/Excel/PPT twin · new product surfaces  
