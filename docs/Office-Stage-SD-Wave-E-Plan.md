# ERA Office — Scenario Depth Wave E Plan (Docs H2H mid → deep)

**Дата:** 5 августа 2026 г.  
**Статус:** Executed — **полный mid+S/M/L → deep** (E1–E6) 2026-08-05  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅** (Corporate = shared UI через tenant; Solo — через bridge)  
**Evidence:** `cargo test -p era-docs-core --lib` — 34 PASS; `go test ./services/platform/drive/api` PASS; Control §4.5 DE-01…39 `[x]`; H2H canvas mid+S/M/L = 0  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.5  
**Зависимость:** Wave [D](Office-Stage-SD-Wave-D-Plan.md) executed (styles/lists/review/TOC mid — deepen, не rewrite chrome)  
**Связано:** Wave [A](archive/office-stage/Office-Stage-SD-Wave-A-Plan.md) · [B](archive/office-stage/Office-Stage-SD-Wave-B-Plan.md) · [C](archive/office-stage/Office-Stage-SD-Wave-C-Plan.md) · [Lab-Demo](Office-Stage-Solo-Lab-Demo.md) · Product-Readiness · H2H Docs canvas

## Цель

Поднять **весь** H2H-срез ERA Documents с `era=mid` и `effort ∈ {S,M,L}` до **deep** (пакеты E1–E6): формат, тело, find/review, I/O, chrome/versions, AI. Ощущение ближе к Word/MyOffice на демо AZ; без XL/Epic.

**Канон deep:** стабильный selection UX; toolbar ↔ model sync; export/model согласованы; честные границы в UI (H/F без per-section; image wrap ≠ полный Word float; Hybrid Open out; Solo AI Platform-only).

## Dual-target (обязательно)

1. Правки UX только в [`ui/`](../ui/) (+ `era-docs-core` / docs-engine при необходимости).  
2. После изменения SPA — Solo lab pack подхватывает те же ассеты (`resolve_asset_roots` / copy в `src-tauri/assets` / `pack-office-solo-lab.ps1`).  
3. В каждом PR: `Targets: Browser | Solo | Corporate`.  
4. Platform-only не маскировать как Solo-готово.

## Порядок задач

| Step | Pack | IDs | Зависимости | Оценка |
|------|------|-----|-------------|--------|
| E1 | Format deep | DE-01…DE-05 | Wave D styles/lists mid | ~2–3 чел·нед |
| E2 | Document body | DE-06…DE-10 | DE-02 headings желательны до TOC | ~2–3 чел·нед |
| E3 | Find / review / comments | DE-11…DE-15 | Wave D review mid | ~1.5–2 чел·нед |

**Полный Exit Wave E = E1–E3.** Оценка суммарно ~6–8 чел·нед.

```mermaid
flowchart LR
  E1[E1 Format deep] --> E2[E2 Document body]
  E2 --> E3[E3 Find review comments]
  E1 --> Evidence[Control DE plus Lab-Demo]
  E2 --> Evidence
  E3 --> Evidence
```

---

## E1 — Format deep

### DE-01 — Font family / size

| | |
|--|--|
| **Deliverable** | Apply font/size to selection range; toolbar sync from caret; persist marks; RTF/docx keep size |
| **Paths** | `ui/docs/web/app.js` (`setFontFamily` / `setFontSize`); `era-docs-core` `InlineSpan` |
| **Browser AC** | Select span → change font/size → only selection changes; reopen keeps marks |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo #25; Control DE-01 |

### DE-02 — Styles Normal / H1–H6

| | |
|--|--|
| **Deliverable** | Gallery apply updates block type/heading_level; toolbar reflects style; headings feed TOC |
| **Paths** | `ui/docs/web/app.js` (`styleSelect` / `applyStyle`); TOC helpers |
| **Browser AC** | Apply H1–H3 → block is heading; toolbar shows style; TOC refresh lists them |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-02 |

### DE-03 — Manage custom styles

| | |
|--|--|
| **Deliverable** | Create/update from selection; apply; delete; save/reopen gallery Browser + Solo |
| **Paths** | `ui/docs/web/era_plus.js` (`#stylesDlg`); model `NamedStyle` |
| **Browser AC** | Add style → apply → reopen doc → gallery still has it |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo #26; Control DE-03 |

### DE-04 — Bullets / Numbered lists

| | |
|--|--|
| **Deliverable** | Markers stable; ordered numbers visual; export list prefix (RTF/docx) |
| **Paths** | `setListType`; RTF/docx list emit |
| **Browser AC** | Bullet/numbered toggle; numbers display in order; export retains list-ish prefix |
| **Solo AC** | То же |
| **Evidence** | unit/export smoke + Control DE-04 |

### DE-05 — List level ± / marker / restart

| | |
|--|--|
| **Deliverable** | Nest indent; restart flag UX; export respects level |
| **Paths** | `bumpListLevel`; model `list_level` / `list_restart` |
| **Browser AC** | Increase/decrease level; restart marker visible; save/reopen |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-05 |

---

## E2 — Document body

### DE-06 — Image

| | |
|--|--|
| **Deliverable** | Width + wrap mode `inline` \| `square` (CSS); persist; honesty «not Word float» |
| **Paths** | `insertImageBlock`; model image fields; CSS |
| **Browser AC** | Insert image; set wrap; width persist after save |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo #27; Control DE-06 |
| **Honesty** | Deep ≠ full Word float/anchor |

### DE-07 — Page setup

| | |
|--|--|
| **Deliverable** | Size / orientation / margins apply live + `@media print` / print chrome |
| **Paths** | page setup dlg; `applyPageChrome`; print CSS |
| **Browser AC** | Change margins → page chrome updates; print preview reflects |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-07 |

### DE-08 — Header / Footer

| | |
|--|--|
| **Deliverable** | Different-first **or** clear single H/F deep sync (print + strip + model); **не** per-section |
| **Paths** | `#headerStrip`; print chrome; `HeaderFooter` in core |
| **Browser AC** | Edit H/F → print chrome matches; save/reopen; optional different-first if implemented |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo #28; Control DE-08 |
| **Honesty** | Per-section H/F = XL / out of Wave E |

### DE-09 — Table of contents

| | |
|--|--|
| **Deliverable** | Multilevel H1–H3; refresh after heading edits; jump highlight |
| **Paths** | TOC helpers in `ui/docs/web/app.js` |
| **Browser AC** | Insert TOC; change heading → Refresh updates; click jumps + highlight |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-09 |

### DE-10 — Text box

| | |
|--|--|
| **Deliverable** | Border/padding polish; width persist (`box_width_pct`); docx/rtf keep box |
| **Paths** | text box render; `era-docs-core` `box_width_pct` |
| **Browser AC** | Resize width; visual border/padding; save/reopen; export not empty box |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-10 |

---

## E3 — Find / review / comments

### DE-11 — Find

| | |
|--|--|
| **Deliverable** | Match case; Find next/prev; highlight current match |
| **Paths** | `#findInput`; find helpers in `app.js` |
| **Browser AC** | Find with match case; Next/Prev cycles; current highlight visible |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo #29; Control DE-11 |

### DE-12 — Find and replace

| | |
|--|--|
| **Deliverable** | Match case; Replace / Replace all; selection scope optional |
| **Paths** | `#replaceDlg`; `doFindReplace` |
| **Browser AC** | Replace one and all with match case; undo where stack exists |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DE-12 |

### DE-13 — Suggesting / track changes view

| | |
|--|--|
| **Deliverable** | Clear suggesting chrome; filter pending; badge consistency after accept |
| **Paths** | `view.suggest`; `later.js` review; `renderBlocks` badges |
| **Browser AC** | Suggesting on → edits badge; Accept clears badge; filter pending if UI present |
| **Solo AC** | Local-only honesty string |
| **Evidence** | Lab-Demo #30; Control DE-13 |

### DE-14 — Review accept / reject

| | |
|--|--|
| **Deliverable** | Navigate next/prev revision; Accept/Reject current; All |
| **Paths** | `#reviewDlg` in `later.js` / `index.html` |
| **Browser AC** | Next/Prev focuses revision; Accept/Reject current; All works; save OK |
| **Solo AC** | Local-only review hint |
| **Evidence** | Lab-Demo; Control DE-14 |

### DE-15 — Comments resolve thread

| | |
|--|--|
| **Deliverable** | Resolve + filter unresolved; jump to anchor; Solo local-only honesty |
| **Paths** | comments rail; `resolveComment` in `app.js` |
| **Browser AC** | Resolve hides/filters; click jumps to block; unresolved filter |
| **Solo AC** | Banner/hint: comments local to file |
| **Evidence** | Lab-Demo #31; Control DE-15 |

---

## Sync Solo assets (definition of done для UI DE)

После merge в `ui/`:

1. Solo resolve видит repo `ui/` **или** обновлён `apps/era-office-desktop/src-tauri/assets/*`.  
2. `.\scripts\pack-office-solo-lab.ps1 -SkipBuild` (или full) и строки Lab-Demo E-pack.  
3. Обновить Control §4.5.

## Exit Wave E

- DE-01…DE-15: Browser + Solo `[x]` + evidence (unit / Lab-Demo row).  
- Control §4.5 обновлён; этот план → Executed.  
- H2H canvas: эти 15 строк `mid` → `deep` (при закрытии кода).  
- Product-Readiness: ссылка на Wave E evidence.

## Out of scope (осталось после full Wave E)

Hybrid Open FS↔Drive (отдельный epic); Spelling full (Hunspell XL); Table engine; Section break; Footnotes; Columns; Compare; Mail merge; true pagination / native docx Epic; H/F per-section.

## Lab-Demo mapping

| Pack | Lab-Demo rows |
|------|----------------|
| E1 | #25–26 Font/styles/lists |
| E2 | #27–28 Image wrap · Page setup / H/F · TOC/textbox |
| E3 | #29–31 Find/Replace · Suggesting/Review · Comments resolve |

См. [Lab-Demo § Wave E](Office-Stage-Solo-Lab-Demo.md).
