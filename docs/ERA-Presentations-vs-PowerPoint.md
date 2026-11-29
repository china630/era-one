# ERA Presentations vs Microsoft PowerPoint — honest limits

**Дата:** 6 августа 2026 г.  

**Издание:** ERA Presentations (`.erap`) · Platform + Solo  

**PRD:** [`PRD-Office-P3.md`](products/PRD-Office-P3.md) · ADR: [`0026-sovereign-office-engine.md`](adr/0026-sovereign-office-engine.md)  

**H2H matrix:** Cursor canvas `presentations-h2h-ppt-libre.canvas.tsx` (PowerPoint · Libre Impress · МойОфис Презентации)  

**Inventory:** [`Office-UI-Feature-Inventory.md`](Office-UI-Feature-Inventory.md) §Presentations (`PRE-*`)  

**Waves PA–PF:** [`Office-Stage-SD-Wave-PA-PF-Plan.md`](Office-Stage-SD-Wave-PA-PF-Plan.md) — executed



## Позиционирование



«Тонкий пилот-дек **в контуре**» (air-gap / Drive / Solo) — **не** полный PowerPoint.  

Балл H2H — покрытие сценариев по канону глубины; `deep` ≠ twin Morph / DrawingML / free-form canvas.  

После Waves PA–PF: canvas catalog ≈ **280/296 (95%)**; mid=0 · lite=0 · ui=0. **Plan A 2026-08-13:** in-scope open = **0**; 8 walls stay as `closed wall / out of scope` (timeline · Morph · SmartArt · OLE · Designer · coach · VBA · Add-ins).



## Что есть сейчас (lab / thick MVP)



| Capability | Reality (2026-08) |
|------------|-------------------|
| Native format | `.erap` — SSOT; Drive bind Platform; Solo local path |
| Slides | Multi-slide filmstrip; add / duplicate / delete / drag reorder / **hide** |
| Layouts | `title_body` · `title_only` · `section` · `two_column` · size 16:9/4:3 CSS |
| Text | Title/body/(body2) `TextFrame` + bold/**italic**/underline/strike/align/font±/lists/hyperlink |
| Image | One image slot per slide (URL / Drive); present + pptx/odp embed |
| Notes | Speaker notes pane + present strip + pptx notes part |
| Theme / bg | Solid + CSS gradient presets; theme panel; per-slide bg |
| Master lite | Deck-level placeholders + default layout + theme bg |
| Transitions | none / fade / push / wipe / morph **CSS lite** + duration + apply-all |
| Animations | `appear` stagger in Present — timeline = wall |
| Present | Fullscreen; keyboard; notes; **B/W blackout**; kiosk/timed lite |
| Print | 1/page + notes; **handouts N-up** lite |
| I/O | **pptx** multi-slide progressive; **ODP** export thicker; import ODP honesty; free canvas objects → honesty `X-ERA-Export-Warnings` (not DrawingML twin) |
| Object canvas | PAPER-06: text_box / shape_rect / image — drag/resize/z; WS object ops; native `.erap` |
| Co-edit | **Class A lab** (WS fan-out / last-write; ADR-0028) — not PowerPoint OT/CRDT. Solo = Class C single-writer |
| Storage | Platform: ERA Drive only. Solo: local `.erap` (preview year, no slide cap) |
| License | Module `office-presentations`; fail-closed |

**Paths:** `ui/presentations` · `wave_pa.js` / `wave_ladder.js` · `crates/era-pres-core` · Solo `assets/presentations-web`.



## Чего нет (намеренно — closed walls / out of scope)

Plan A: catalog rows stay; **in-scope open = 0**. Not product: timeline · Morph engine · SmartArt · OLE · Designer · coach · VBA · Add-ins.



| Wall | Note |
|------|------|
| **Rich animation timeline / pane** | OSS-Delta NEVER |
| **True Morph / object morph engine** | CSS morph lite ≠ PPT/Google Morph |
| **VBA / macros / ActiveX** | never |
| **Designer / cloud AI layout** | Air-gap |
| **SmartArt / OLE embed** | Out |
| **Presenter coach** | Cloud coach out |
| **Add-ins / COM / Office.js** | Contour has no marketplace |
| **GPL Libre/OnlyOffice runtime** | Rejected (ADR-0026) |



## Где ERA сильнее по сценарию (не по canvas)



- Air-gap / no phone-home  
- Solo offline SKU + Platform Workspace one shell  
- Drive ACL + versions as sole Platform storage  
- Sovereign engine + SBOM path  
- License-gated module fail-closed  
- Honest banners (dropped PPTX masters/shapes/transitions)



## H2H scoring (same as Docs / Tables)



- Competitors: `full=2 · partial=1 · none=0`  
- ERA: `deep=2 · mid=1.5 · lite=1 · ui=0.5 · none=0`  
- Max = features × 2 on the Presentations canvas  
- Waves PA–PF → **280/296 (95%)** · Plan A in-scope open = 0 · 8 walls closed OOS



## Suggested next



1. Optional: ODP import engine · dual Presenter View · WS co-edit epic (explicit program)  
2. **Do not chase as product:** animation timeline, Morph engine, SmartArt, OLE, Designer, coach, VBA, Add-ins, free-form Epic



## Related



- [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) — §4.20–4.21 PA–PF  
- [`Office-OSS-Delta.md`](Office-OSS-Delta.md) §Presentations  
- [`Office-Product-Readiness-Matrix.md`](Office-Product-Readiness-Matrix.md) — Presentations: не PowerPoint; TE sign-off open  
- [`Office-Stage-Solo-Lab-Demo.md`](Office-Stage-Solo-Lab-Demo.md)
