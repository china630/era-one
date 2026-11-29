# ERA Office — Scenario Depth Wave M Plan (Docs H2H mid → deep, XL/Epic)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.13 DM-01…20  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.13  
**Зависимость:** Wave [K](Office-Stage-SD-Wave-K-Plan.md) · [L](Office-Stage-SD-Wave-L-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **20** H2H-строки ERA Documents с `era=mid` и Effort **XL / Epic** до **deep** (honest deep): sync; walls (не OMML/VBA/CryptoPro/drawing/CSL/Editor AI).

**Балл:** +0.5×20 → ERA **242/242**.

## Dual-target

1. Deepen [`wave_k.js`](../ui/docs/web/wave_k.js) via [`wave_m.js`](../ui/docs/web/wave_m.js).  
2. Solo `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| M1 | View / File XL | DM-01…04 |
| M2 | Insert structure XL | DM-05…09 |
| M3 | Format / Review XL | DM-10…12 |
| M4 | Epic honest deep | DM-13…20 |

```mermaid
flowchart LR
  M1[M1 View File] --> M2[M2 Insert]
  M2 --> M3[M3 Format Review]
  M3 --> M4[M4 Epic]
```

---

## M1 — View / File XL

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DM-01 | Digital signature | Seal badge + HTML meta; re-verify | `wave_m.js` | [x] | [x] | ≠ CryptoPro |
| DM-02 | View modes | Persist; Outline↔nav live | `wave_m.js` | [x] | [x] | ≠ Word suite |
| DM-03 | Split window | Scroll sync + refresh on edit | `wave_m.js` | [x] | [x] | ≠ multi-window |
| DM-04 | Chrome polish | Mode CSS | `wave_m.js` | [x] | [x] | |

## M2 — Insert structure XL

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DM-05 | Chart | Multi-series bars; edit re-render | `wave_m.js` | [x] | [x] | ≠ chart engine |
| DM-06 | Cross-reference | Jump + label refresh | `wave_m.js` | [x] | [x] | ≠ REF fields |
| DM-07 | Caption / Index / Bib | Renumber; Bib from Sources; Index TOC | `wave_m.js` | [x] | [x] | ≠ CSL/Index |
| DM-08 | Citation / Sources | Panel CRUD + bib | `wave_m.js` | [x] | [x] | ≠ CSL |
| DM-09 | Insert polish | Shared helpers | `wave_m.js` | [x] | [x] | |

## M3 — Format / Review XL

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DM-10 | Themes | Live preview + persist styles | `wave_m.js` | [x] | [x] | ≠ theme XML |
| DM-11 | List designer | Preview + restart numbering | `wave_m.js` | [x] | [x] | ≠ abstractNum |
| DM-12 | Combine revisions | Hunk accept/reject | `wave_m.js` | [x] | [x] | ≠ Word Combine |

## M4 — Epic honest deep

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DM-13 | Master documents | Link list + jump | `wave_m.js` | [x] | [x] | ≠ include |
| DM-14 | Math | Palette + $$ wrap | `wave_m.js` | [x] | [x] | ≠ OMML |
| DM-15 | Shapes | Resize handle lite | `wave_m.js` | [x] | [x] | ≠ drawing |
| DM-16 | Field codes | DATE/PAGE/TIME | `wave_m.js` | [x] | [x] | ≠ field lang |
| DM-17 | Content controls | Placeholder vs value | `wave_m.js` | [x] | [x] | ≠ forms/VBA |
| DM-18 | OLE | Honesty + banner | `wave_m.js` | [x] | [x] | ≠ OLE |
| DM-19 | Grammar | Expanded local rules | `wave_m.js` | [x] | [x] | ≠ Editor AI |
| DM-20 | Macros / Add-ins / OOXML | Honesty polish | `wave_m.js` | [x] | [x] | ≠ VBA/VML |

## Exit checklist

- [x] Control §4.13 DM-01…20 `[x]`  
- [x] Canvas mid = 0  
- [x] Lab-Demo M-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (38)  

## Evidence

- Code: `ui/docs/web/wave_m.js` after `wave_l.js`  
- Solo: `apps/era-office-desktop/src-tauri/assets/docs-web/`  
- Score: ERA **242/242** (100%); deep 121 · mid 0 · lite 0  

## Out of scope

OMML · drawing · VBA · CryptoPro · CSL · Editor AI · Tables/Pres
