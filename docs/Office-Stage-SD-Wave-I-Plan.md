# ERA Office — Scenario Depth Wave I Plan (Docs H2H none → lite, XL/Epic)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-06 — Control §4.9 DI-01…20; H2H none=0; ERA 200/242  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.9  
**Зависимость:** Wave [H](Office-Stage-SD-Wave-H-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **20** H2H-строки ERA Documents с `era=none` и Effort **XL / Epic** до **lite**: меню/stub/сценарий; жёсткие walls (не Math/Shapes/VBA/OOXML engines).

**Балл:** +1.0×20 → ERA ~**200/242**.

## Dual-target

1. UX в [`ui/`](../ui/) (+ core attrs при persist).  
2. Solo `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.  
4. CryptoPro / VBA / cloud grammar — не маскировать.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| I1 | View / File XL | DI-01…04 |
| I2 | Insert structure XL | DI-05…09 |
| I3 | Format / Review XL | DI-10…12 |
| I4 | Epic stubs + walls | DI-13…20 |

```mermaid
flowchart LR
  I1[I1 View File] --> I2[I2 Insert]
  I2 --> I3[I3 Format Review]
  I3 --> I4[I4 Epic]
```

---

## I1 — View / File XL

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DI-01 | Digital signature | Seal stub + doc hash toast | ≠ CryptoPro |
| DI-02 | Web/Draft/Outline/Read | Read + Outline modes | ≠ full Word modes |
| DI-03 | Split window | Side-by-side clone pane | ≠ multi-window app |
| DI-04 | (chrome polish) | Mode CSS + menu wiring | — |

## I2 — Insert structure XL

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DI-05 | Chart | Table placeholder as chart | ≠ chart engine |
| DI-06 | Cross-reference | Insert link to bookmark/heading | ≠ full fields |
| DI-07 | Caption / Index / Bib | Caption prefix; Index/Bib honesty | ≠ engines |
| DI-08 | Citation / Sources | Sources list + insert cite | ≠ CSL |
| DI-09 | (pack) | Shared insert helpers | — |

## I3 — Format / Review XL

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DI-10 | Style gallery / themes | Theme presets (font/color) | ≠ theme XML |
| DI-11 | Multilevel list designer | Levels + markers dialog | ≠ abstractNum |
| DI-12 | Combine revisions | Merge/accept from compare path | ≠ Word combine |

## I4 — Epic stubs + walls

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DI-13 | Master documents | Subdoc link list stub | ≠ master engine |
| DI-14 | Equation / Math | Unicode/LaTeX stub insert | ≠ OMML |
| DI-15 | Shapes / SmartArt | CSS shape box block | ≠ drawing canvas |
| DI-16 | Field codes | DATE/PAGE refresh lite | ≠ field language |
| DI-17 | Content controls | Placeholder block | ≠ forms |
| DI-18 | OLE / embedded | Honesty toast | ≠ OLE |
| DI-19 | Grammar / Editor | Stub → Spelling honesty | ≠ Editor AI |
| DI-20 | Macros / Add-ins / OOXML | Menu honesty toasts | ≠ VBA/VML |

## Paths

- [`ui/docs/web/wave_i.js`](../ui/docs/web/wave_i.js) · [`index.html`](../ui/docs/web/index.html)  
- Solo: `apps/era-office-desktop/src-tauri/assets/docs-web/`

## Exit checklist

- [x] Control §4.9 DI-01…20 `[x]`  
- [x] Canvas none = 0 (XL/Epic → lite)  
- [x] Lab-Demo I-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (37)  

## Out of scope

MathML/OMML · drawing canvas · VBA · CryptoPro · full bib · Hunspell/grammar AI · Tables/Pres H2H · lite→mid
