# ERA Office — Scenario Depth Wave H Plan (Docs H2H none → lite, S/M/L)

**Дата:** 5 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-05 — Control §4.8 DH-01…23; H2H none+S/M/L=0; ERA 180/242  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.8  
**Зависимость:** Wave [G](Office-Stage-SD-Wave-G-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **23** H2H-строки ERA Documents с `era=none` и Effort **S / M / L** до **lite**: меню и сценарий есть; честные стены; не Word-parity и не mid/deep.

**Балл:** +1.0×22 canvas (+ DH-12 polish) → ERA ~**180/242**.

## Dual-target

1. UX в [`ui/`](../ui/) + cores при persist.  
2. Solo lab / `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.  
4. Cloud translate / OS clipboard / crypto protect — не маскировать.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| H1 | Quick S+M | DH-01…07 |
| H2 | Format L | DH-08…12 |
| H3 | Edit/View/File L | DH-13…18 |
| H4 | Insert/Tools L | DH-19…23 |

```mermaid
flowchart LR
  H1[H1 Quick S M] --> H2[H2 Format L]
  H2 --> H3[H3 Edit View File L]
  H3 --> H4[H4 Insert Tools L]
```

---

## H1 — Quick wins S+M

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DH-01 | Change case | UPPER / lower / Title Case on selection | — |
| DH-02 | Dark mode editor | View toggle + CSS class persist | Editor chrome only |
| DH-03 | Properties / metadata | Title/author/subject/keywords dialog → `doc.meta` | Not Word custom XML |
| DH-04 | Export HTML / EPUB / TXT | TXT + HTML lite download; EPUB toast | ≠ EPUB3 engine |
| DH-05 | Cover page | Insert title + subtitle + date block set | ≠ gallery |
| DH-06 | Drop cap | First-letter CSS on block (`drop_cap`) | ≠ float frame |
| DH-07 | Reveal formatting | Read-only pane: marks + block attrs | ≠ Word Reveal |

## H2 — Format L

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DH-08 | Borders & shading | Para border + background CSS | ≠ full Borders dialog |
| DH-09 | Tabs / tab stops | Block tab-stops mm + Tab key jump lite | ≠ ruler tabs UX |
| DH-10 | Character spacing | letter-spacing on selection/block | ≠ kerning pairs |
| DH-11 | Text effects / WordArt | shadow / outline CSS mark | ≠ DrawingML |
| DH-12 | (pack polish) | Apply CSS on renderBlocks | — |

## H3 — Edit / View / File L

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DH-13 | Paste special | Choose plain / keep ERA marks | ≠ full keep-source HTML |
| DH-14 | Clipboard history | Session 8 slots | ≠ OS history |
| DH-15 | Smart cut/paste | Trim spaces around paste | ≠ Word smart rules |
| DH-16 | Navigation pane | Headings sidebar jump | ≠ Outline modes |
| DH-17 | Deep Options | Prefs: autosave ms, zoom, dark, marks | ≠ Word Options |
| DH-18 | Protect document | Soft lock + password prompt (session) | ≠ crypto/IRM |

## H4 — Insert / Tools L

| ID | Feature | Deliverable | Honesty |
|----|---------|-------------|---------|
| DH-19 | Signature line | Signature placeholder block | ≠ digital sig |
| DH-20 | Quick parts | Insert from snippet list (session + builtins) | ≠ Building Blocks gallery |
| DH-21 | Video / audio | Link/placeholder block | ≠ media pipeline |
| DH-22 | Restrict editing | Read-only body until unlock | Soft; pairs with protect |
| DH-23 | Thesaurus / Translate | Offline stub / Platform-only toast | Air-gap; ≠ cloud |

## Paths

- [`ui/docs/web/wave_h.js`](../ui/docs/web/wave_h.js) · [`index.html`](../ui/docs/web/index.html) · [`app.js`](../ui/docs/web/app.js) as needed  
- [`crates/era-docs-core/src/model.rs`](../crates/era-docs-core/src/model.rs) — optional `meta` / `protect` / format attrs  
- Solo: `apps/era-office-desktop/src-tauri/assets/docs-web/`

## Exit checklist

- [x] Control §4.8 DH-01…23 `[x]`  
- [x] Canvas none+S/M/L = 0 (→ lite)  
- [x] Lab-Demo H-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (37)  

## Out of scope

none+XL/Epic · Hunspell/grammar · layout crate · server PDF · Hybrid · Tables/Pres H2H
