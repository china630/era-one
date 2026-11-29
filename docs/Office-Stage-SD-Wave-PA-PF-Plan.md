# ERA Office — Scenario Depth Waves PA–PF (Presentations H2H ladder to deep)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.20–4.21  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Зависимость:** Pres H2H baseline · [`ERA-Presentations-vs-PowerPoint.md`](ERA-Presentations-vs-PowerPoint.md)  
**Связано:** Lab-Demo · Product-Readiness · canvas `presentations-h2h-ppt-libre`

## Цель

Закрыть полный Presentations H2H ladder **без пауз**:

| Wave | Filter | Target | Result |
|------|--------|--------|--------|
| **PA** | none/ui ∧ S/M/L | lite | UI + model (`hidden`, metadata, marks) |
| **PB** | none/ui ∧ XL/Epic/`—` | lite \| wall | XL/Epic → lite stubs; `—` walls stay **none** |
| **PC** | lite ∧ S/M/L | mid | batch mid thicken / honesty |
| **PD** | lite ∧ XL/Epic/`—` | mid | morph / invariants |
| **PE** | mid ∧ S/M/L | deep | honest deep |
| **PF** | mid ∧ XL/Epic/`—` | deep | honest deep |

**Canvas exit:** deep **140** · none **8** (walls) · score **280/296 (95%)**.

## Dual-target

1. Core: `crates/era-pres-core` — `ErapSlide.hidden` · deck `author`/`subject`/`keywords`.  
2. UI: [`ui/presentations/web/wave_pa.js`](../ui/presentations/web/wave_pa.js) + [`wave_ladder.js`](../ui/presentations/web/wave_ladder.js) + menus.  
3. Solo: `apps/era-office-desktop/src-tauri/assets/presentations-web/` (synced).

## Walls (stay `era=none`)

Animation pane/timeline · Rich Morph object morph · SmartArt · OLE · Designer/AI layout · Presenter coach · VBA/macros · Add-ins/COM/Office.js.

## Evidence

- `cargo test -p era-pres-core --lib` (16 PASS, incl. `hidden_field_roundtrip`)  
- Canvas callout Waves PA–PF · Control §4.20–4.21  

## Out of scope

PowerPoint twin · Morph engine · DrawingML shapes · GPL Impress runtime · full CRDT co-edit
