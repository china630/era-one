# ERA Office — Scenario Depth Wave L Plan (Docs H2H mid → deep, S/M/L)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.12 DL-01…22  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.12  
**Зависимость:** Wave [J](Office-Stage-SD-Wave-J-Plan.md) · [K](Office-Stage-SD-Wave-K-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **22** H2H-строки ERA Documents с `era=mid` и Effort **S / M / L** до **deep**: selection↔model↔UI/export sync; walls (не IRM/CryptoPro, не EPUB3, не cloud MT).

**Балл:** +0.5×22 → ERA ~**232/242**.

## Dual-target

1. Deepen [`wave_j.js`](../ui/docs/web/wave_j.js) via [`wave_l.js`](../ui/docs/web/wave_l.js).  
2. Solo `assets/docs-web`.  
3. `Targets: Browser | Solo | Corporate`.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| L1 | Quick S+M | DL-01…07 |
| L2 | Format L | DL-08…12 |
| L3 | Edit/View/File L | DL-13…18 |
| L4 | Insert/Tools L | DL-19…22 |

```mermaid
flowchart LR
  L1[L1 Quick] --> L2[L2 Format]
  L2 --> L3[L3 Chrome]
  L3 --> L4[L4 Insert Tools]
```

---

## L1 — Quick S+M

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DL-01 | Change case | Multi-block; undo | `wave_l.js` | [x] | [x] | |
| DL-02 | Dark mode | Pane tokens; prefers-color-scheme seed | `wave_l.js` | [x] | [x] | print light |
| DL-03 | Properties | Custom props; HTML meta | `wave_l.js` | [x] | [x] | ≠ customXml |
| DL-04 | Export HTML/TXT | `.html` + `.txt`; EPUB honesty | `wave_l.js` | [x] | [x] | ≠ EPUB3 |
| DL-05 | Cover page | Meta title/author blocks | `wave_l.js` | [x] | [x] | ≠ gallery XML |
| DL-06 | Drop cap | Lines option persist | `wave_l.js` | [x] | [x] | ≠ float frame |
| DL-07 | Reveal formatting | Clear / Apply Normal | `wave_l.js` | [x] | [x] | |

## L2 — Format L

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DL-08 | Borders & shading | Clear + side presets | `wave_l.js` | [x] | [x] | ≠ Bidi borders |
| DL-09 | Tabs | Click ruler add/remove | `wave_l.js` | [x] | [x] | ≠ tab leaders |
| DL-10 | Character spacing | Selection range | `wave_l.js` | [x] | [x] | ≠ kerning pairs |
| DL-11 | Text effects | Preset gallery + clear | `wave_l.js` | [x] | [x] | ≠ WordArt |
| DL-12 | Format polish | renderBlocks sync | `wave_l.js` | [x] | [x] | |

## L3 — Edit / View / File L

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DL-13 | Paste special | HTML→plain; ERA marks | `wave_l.js` | [x] | [x] | ≠ RTF clipboard |
| DL-14 | Clipboard history | Pin + plain | `wave_l.js` | [x] | [x] | ≠ OS manager |
| DL-15 | Smart cut/paste | Space/sentence repair | `wave_l.js` | [x] | [x] | |
| DL-16 | Navigation pane | Filter + level collapse | `wave_l.js` | [x] | [x] | ≠ Outline drag |
| DL-17 | Deep Options | Live-apply prefs | `wave_l.js` | [x] | [x] | |
| DL-18 | Protect / Restrict | Soft PIN hash | `wave_l.js` | [x] | [x] | ≠ IRM |

## L4 — Insert / Tools L

| ID | Feature | Deep deliverable | Paths | Browser AC | Solo AC | Honesty |
|----|---------|------------------|-------|------------|---------|---------|
| DL-19 | Signature / Quick parts | Gallery CRUD | `wave_l.js` | [x] | [x] | ≠ digsig/BB XML |
| DL-20 | Video / audio | Link + Solo path | `wave_l.js` | [x] | [x] | ≠ embed engine |
| DL-21 | Thesaurus | Larger offline map | `wave_l.js` | [x] | [x] | ≠ full DB |
| DL-22 | Translate | Air-gap glossary | `wave_l.js` | [x] | [x] | ≠ cloud MT |

## Exit checklist

- [x] Control §4.12 DL-01…22 `[x]`  
- [x] Canvas mid+S/M/L = 0  
- [x] Lab-Demo L-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (38)  

## Evidence

- Code: `ui/docs/web/wave_l.js` after `wave_k.js`  
- Solo: `apps/era-office-desktop/src-tauri/assets/docs-web/`  
- Score: ERA **232/242** (~96%); deep 101 · mid 20 (XL/Epic) · lite 0  

## Out of scope

IRM · EPUB3 · cloud MT · WordArt · Building Blocks XML · mid+XL/Epic→deep · Tables/Pres
