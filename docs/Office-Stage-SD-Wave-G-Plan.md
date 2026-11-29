# ERA Office — Scenario Depth Wave G Plan (Docs H2H mid → deep, all Effort)

**Дата:** 5 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-05 — Control §4.7 DG-01…36; H2H mid=0; ERA 158/242  

**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.7  
**Зависимость:** Wave [F](Office-Stage-SD-Wave-F-Plan.md) · [E](Office-Stage-SD-Wave-E-Plan.md)  
**Связано:** Lab-Demo · Product-Readiness · H2H Docs canvas

## Цель

Поднять **все 36** H2H-строки ERA Documents с `era=mid` (Effort `—` / XL / Epic) до **deep**: selection↔model↔export sync; демо без стыда; walls в notes (Hunspell / Word sections / layout crate / server PDF / full OOXML / Word TC wire / CRDT).

**Балл:** +0.5×36 → ERA ~**158/242**.

## Dual-target

1. UX в [`ui/`](../ui/) + cores.  
2. Solo lab pack / `resolve_asset_roots`.  
3. `Targets: Browser | Solo | Corporate`.  
4. Platform-only не маскировать как Solo.

## Порядок

| Step | Pack | IDs |
|------|------|-----|
| G1 | File & edit chrome | DG-01…09 |
| G2 | Body & format | DG-10…19 |
| G3 | Platform | DG-20…22 |
| G4 | XL/Epic | DG-23…36 |

```mermaid
flowchart LR
  G1[G1 File chrome] --> G2[G2 Body format]
  G2 --> G3[G3 Platform]
  G3 --> G4[G4 XL Epic]
```

---

## G1 — File & edit chrome

| ID | Feature | Deliverable |
|----|---------|-------------|
| DG-01 | New | Blank + page defaults; template path unchanged |
| DG-02 | Share / ACL | Share dlg: link + roles hint + Drive ACL deep-link |
| DG-03 | Print | Print chrome always synced from page setup before print |
| DG-04 | Save / snapshot | Dirty pill + last-saved status; conflict toast if remote newer |
| DG-05 | Save As / rename | Unified rename prompt Browser + Solo save-as |
| DG-06 | Undo / Redo | Coalesce typing bursts into one undo step |
| DG-07 | Cut / Copy / Paste | Multi-block rich paste of ERA marks |
| DG-08 | Paste plain | Multi-para plain; keep breaks, strip marks |
| DG-09 | Word count | Live selection vs doc; words/chars; pages honesty |

## G2 — Body & format

| ID | Feature | Deliverable |
|----|---------|-------------|
| DG-10 | Bookmark | Named bookmark + Go to; list in Go dialog |
| DG-11 | Page break | docx/ODT soft-page roundtrip (already + polish) |
| DG-12 | Hyperlink | Edit/remove dialog; Ctrl+click; docx `w:hyperlink` |
| DG-13 | Horizontal line | Width style persist + export border |
| DG-14 | Super / Subscript | Mutually exclusive; docx vertAlign golden |
| DG-15 | Text / Highlight color | Palette + clear; keep in export |
| DG-16 | Clear formatting | Marks + block style/indent/spacing → Normal |
| DG-17 | Indent ± | Left indent + optional first-line via ruler |
| DG-18 | Line spacing | Presets + export `w:spacing` |
| DG-19 | Paragraph spacing | Numeric before/after + toolbar sync |

## G3 — Platform

| ID | Feature | Deliverable |
|----|---------|-------------|
| DG-20 | Drive bind / ACL | 403 UX on forbidden open/snapshot |
| DG-21 | Offline Solo .erad | Crash-draft restore banner parity |
| DG-22 | Intent / edit links | Expired/bad-sig clear toast |

## G4 — XL / Epic (honest deep)

| ID | Feature | Deep = | Honesty wall |
|----|---------|--------|--------------|
| DG-23 | Print layout | Product CSS frames + hint | ≠ layout engine |
| DG-24 | Table | Header row · borders lite · thicker golden | ≠ Excel engine |
| DG-25 | Section break | Marker polish + I/O | ≠ Word sections |
| DG-26 | Footnote/Endnote | Renumber on delete · export polish | ≠ page-foot |
| DG-27 | Columns | Print/CSS polish | ≠ section columns |
| DG-28 | Spelling | Larger lists + UI | ≠ Hunspell |
| DG-29 | Track changes | Nav/accept polish | ≠ Word TC wire |
| DG-30 | Compare | Apply selected hunk | ≠ auto revisions |
| DG-31 | Mail merge | Multi-row apply + `<<field>>` highlight | ≠ Word fields |
| DG-32 | Real-time co-edit | Reconnect / gap toast | ≠ new CRDT |
| DG-33 | Native ODT | Wider import | ≠ LO parity |
| DG-34 | Native docx | Hyperlink + break fidelity | ≠ drawings/VML |
| DG-35 | Paginated layout | Preview product-grade | ≠ layout crate |
| DG-36 | Print-true | Print path product-grade | ≠ server PDF |

## Exit checklist

- [x] Control §4.7 DG-01…36 `[x]`  
- [x] Canvas mid = 0 (all Wave G → deep)  
- [x] Lab-Demo G-rows  
- [x] Solo asset sync  
- [x] `cargo test -p era-docs-core --lib` PASS (37)  

## Out of scope

none+XL/Epic Math/Charts/macros · Hunspell · layout crate · server PDF · Hybrid · Tables/Pres H2H
