# ERA Office — Scenario Depth Wave K Plan (Docs H2H lite → mid, XL/Epic)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.11 DK-01…20  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.11  
**Зависимость:** Wave [I](Office-Stage-SD-Wave-I-Plan.md) · [J](Office-Stage-SD-Wave-J-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **20** H2H-строки ERA Documents с `era=lite` и Effort **XL / Epic** до **mid**: демо без стыда; sync; walls (не OMML/VBA/CryptoPro/drawing).

**Балл:** +0.5×20 → ERA ~**221/242**.

## Dual-target

1. Deepen [`wave_i.js`](../ui/docs/web/wave_i.js) via [`wave_k.js`](../ui/docs/web/wave_k.js).  
2. Solo `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| K1 | View / File XL | DK-01…04 |
| K2 | Insert structure XL | DK-05…09 |
| K3 | Format / Review XL | DK-10…12 |
| K4 | Epic mid stubs | DK-13…20 |

```mermaid
flowchart LR
  K1[K1 View File] --> K2[K2 Insert]
  K2 --> K3[K3 Format Review]
  K3 --> K4[K4 Epic]
```

---

## K1 — View / File XL

| ID | Feature | Mid deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|-----------------|-------|------------|---------|---------|
| DK-01 | Digital signature | Seal in About; re-verify hash | `wave_k.js` | [x] | [x] | ≠ CryptoPro |
| DK-02 | View modes | Persist; Outline↔nav | `wave_k.js` | [x] | [x] | ≠ full Word modes |
| DK-03 | Split window | Scroll sync | `wave_k.js` | [x] | [x] | ≠ multi-window |
| DK-04 | Chrome polish | Mode CSS + seal badge | `index.html` | [x] | [x] | |

## K2 — Insert structure XL

| ID | Feature | Mid deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|-----------------|-------|------------|---------|---------|
| DK-05 | Chart | Bar CSS from table | `wave_k.js` | [x] | [x] | ≠ chart engine |
| DK-06 | Cross-reference | Click jump | `wave_k.js` | [x] | [x] | ≠ full fields |
| DK-07 | Caption / Index / Bib | Caption renumber; Index/Bib honesty | `wave_k.js` | [x] | [x] | ≠ engines |
| DK-08 | Citation / Sources | Side panel + caret insert | `wave_k.js` | [x] | [x] | ≠ CSL |
| DK-09 | Insert polish | Shared helpers | `wave_k.js` | [x] | [x] | |

## K3 — Format / Review XL

| ID | Feature | Mid deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|-----------------|-------|------------|---------|---------|
| DK-10 | Themes | Apply to H1–H3/Normal | `wave_k.js` | [x] | [x] | ≠ theme XML |
| DK-11 | List designer | Multi-item apply | `wave_k.js` | [x] | [x] | ≠ abstractNum |
| DK-12 | Combine revisions | Hunk accept path | `wave_k.js` | [x] | [x] | ≠ Word combine |

## K4 — Epic mid stubs

| ID | Feature | Mid deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|-----------------|-------|------------|---------|---------|
| DK-13 | Master documents | Link list UI + insert all | `wave_k.js` | [x] | [x] | ≠ include engine |
| DK-14 | Math | $$ wrap + style | `wave_k.js` | [x] | [x] | ≠ OMML |
| DK-15 | Shapes | Width % + presets | `wave_k.js` | [x] | [x] | ≠ drawing |
| DK-16 | Field codes | DATE on open; PAGE chrome | `wave_k.js` | [x] | [x] | ≠ field language |
| DK-17 | Content controls | Editable; Tab cycle | `wave_k.js` | [x] | [x] | ≠ forms/VBA |
| DK-18 | OLE | Honesty + banner | `wave_k.js` | [x] | [x] | ≠ OLE runtime |
| DK-19 | Grammar | Double-space / repeated word | `wave_k.js` | [x] | [x] | ≠ Editor AI |
| DK-20 | Macros / Add-ins / OOXML | Honesty polish | `wave_k.js` | [x] | [x] | ≠ VBA/store/VML |

## Exit checklist

- [x] Control §4.11 DK-01…20 `[x]`  
- [x] Canvas lite = 0 (XL/Epic → mid)  
- [x] Lab-Demo K-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (38)  

## Evidence

- Code: `ui/docs/web/wave_k.js` + `index.html` script order after `wave_i.js`/`wave_j.js`  
- Solo: `apps/era-office-desktop/src-tauri/assets/docs-web/`  
- Score: ERA **221/242** (~91%)  
- Walls kept: OMML · drawing · VBA · CryptoPro · CSL · Hunspell/Editor AI  

## Out of scope

OMML · drawing · VBA · CryptoPro · CSL · Tables/Pres · deep jump
