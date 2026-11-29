# ERA Office — Scenario Depth Wave J Plan (Docs H2H lite → mid, S/M/L)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-06 — Control §4.10 DJ-01…22; lite+S/M/L=0; ERA 211/242  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.10  
**Зависимость:** Wave [H](Office-Stage-SD-Wave-H-Plan.md) · [I](Office-Stage-SD-Wave-I-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **22** H2H-строки ERA Documents с `era=lite` и Effort **S / M / L** до **mid** (канон Wave D): демо без стыда; sync selection↔model↔UI/export; walls остаются walls.

**Балл:** +0.5×22 → ERA ~**211/242**.

## Dual-target

1. Deepen [`wave_h.js`](../ui/docs/web/wave_h.js) via [`wave_j.js`](../ui/docs/web/wave_j.js).  
2. Solo `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| J1 | Quick S+M | DJ-01…07 |
| J2 | Format L | DJ-08…12 |
| J3 | Edit/View/File L | DJ-13…18 |
| J4 | Insert/Tools L | DJ-19…22 |

```mermaid
flowchart LR
  J1[J1 Quick] --> J2[J2 Format]
  J2 --> J3[J3 Chrome]
  J3 --> J4[J4 Insert Tools]
```

---

## J1 — Quick S+M

| ID | Feature | Mid deliverable |
|----|---------|-----------------|
| DJ-01 | Change case | Selection range + sentence case |
| DJ-02 | Dark mode | Persist; print unaffected; contrast |
| DJ-03 | Properties | `doc.meta` roundtrip; About shows meta |
| DJ-04 | Export TXT/HTML | HTML with marks; EPUB honesty |
| DJ-05 | Cover page | Style options dialog |
| DJ-06 | Drop cap | First para only; status honesty |
| DJ-07 | Reveal formatting | Live on selectionchange; copy |

## J2 — Format L

| ID | Feature | Mid deliverable |
|----|---------|-----------------|
| DJ-08 | Borders & shading | Status + CSS persist (export hint) |
| DJ-09 | Tabs | Ruler hint + stops persist |
| DJ-10 | Character spacing | Apply to selection range |
| DJ-11 | Text effects | Apply to selection/block |
| DJ-12 | Format polish | renderBlocks sync |

## J3 — Edit / View / File L

| ID | Feature | Mid deliverable |
|----|---------|-----------------|
| DJ-13 | Paste special | Plain / ERA marks / keep structure |
| DJ-14 | Clipboard history | Side panel UI |
| DJ-15 | Smart cut/paste | Prefs + trim wired |
| DJ-16 | Navigation pane | Highlight active heading |
| DJ-17 | Deep Options | Wire autosave/zoom/dark/marks |
| DJ-18 | Protect / Restrict | Dirty guard + unlock mid UX |

## J4 — Insert / Tools L

| ID | Feature | Mid deliverable |
|----|---------|-----------------|
| DJ-19 | Signature / Quick parts | Insert at caret; gallery persist |
| DJ-20 | Video / audio | Clickable link + poster class |
| DJ-21 | Thesaurus | Offline expand replace |
| DJ-22 | Translate | Air-gap honesty (Platform toast) |

## Exit checklist

- [x] Control §4.10 DJ-01…22 `[x]`  
- [x] Canvas lite+S/M/L = 0 (→ mid)  
- [x] Lab-Demo J-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS  

## Out of scope

lite+XL/Epic mid · engines · CryptoPro · EPUB3 · Tables/Pres H2H · deep jump
