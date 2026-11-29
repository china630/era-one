# ERA Office — Scenario Depth Wave D Plan (Docs H2H lite → mid)

**Дата:** 5 августа 2026 г.  
**Статус:** Executed 2026-08-05 — Control §4.4 DD-01…19 `[x]`; evidence: `export_rtf*` + `era-office-desktop --lib` 38 PASS  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅** (Corporate = shared UI через tenant; Solo — через bridge; DD-19 Presence — Platform first)  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.4  
**Зависимость:** Wave [A](archive/office-stage/Office-Stage-SD-Wave-A-Plan.md) executed (SD-03 PDF path, SD-07 Recent — polish, не rewrite)  
**Связано:** Wave [B](archive/office-stage/Office-Stage-SD-Wave-B-Plan.md) · [C](archive/office-stage/Office-Stage-SD-Wave-C-Plan.md) · [Lab-Demo](Office-Stage-Solo-Lab-Demo.md) · Product-Readiness · H2H Docs canvas

## Цель

Закрыть **19** пробелов ERA Documents с глубиной **lite** и Effort **S / M / L** до целевой глубины **mid**: сценарий без стыда на демо (в т.ч. AZ), без претензии «как Word» и без XL/Epic (Spelling full, table engine, true pagination, native docx fidelity).

**Канон mid:** работает предсказуемо; честные ограничения в UI/AC (block numbers ≠ visual lines; PDF = print → Save as PDF, не server PDF).

## Dual-target (обязательно)

1. Правки UX только в [`ui/`](../ui/) (+ `era-docs-core` / docs-engine при необходимости).  
2. После изменения SPA — Solo lab pack подхватывает те же ассеты (`resolve_asset_roots` / copy в `src-tauri/assets` / `pack-office-solo-lab.ps1`).  
3. В каждом PR: `Targets: Browser | Solo | Corporate`.  
4. Platform-only (Presence peers) не маскировать как Solo multi-peer.

## Порядок задач

| Step | Pack | IDs | Зависимости | Оценка |
|------|------|-----|-------------|--------|
| D1 | Demo chrome | DD-01…DD-08 | Wave A SD-07 Recent существует | ~1.5–2 чел·нед |
| D2 | Document chrome | DD-09…DD-14 | DD-08 желательно до DD-10 | ~2–3 чел·нед |
| D3 | Export / i18n / collab | DD-15…DD-19 | D2 не жёсткий блокер; RTF/styles можно параллелить | ~1.5–2 чел·нед |

**Минимум для «демо закрыто»:** D1 + D2. Полный Exit Wave D = D1–D3.

```mermaid
flowchart LR
  D1[D1 Demo chrome] --> D2[D2 Document chrome]
  D2 --> D3[D3 Export i18n collab]
  D1 --> Evidence[Control DD plus Lab-Demo]
  D2 --> Evidence
  D3 --> Evidence
```

---

## D1 — Demo chrome

### DD-01 — Full screen

| | |
|--|--|
| **Deliverable** | Fullscreen API: вход/выход через View menu + Esc; zoom не сбрасывается |
| **Paths** | `ui/docs/web/app.js` (`view.fullscreen`), `index.html` |
| **Browser AC** | Toggle fullscreen; Esc exits; document scroll/edit works |
| **Solo AC** | То же в Solo WebView |
| **Evidence** | Lab-Demo D-row; Control DD-01 |

### DD-02 — Zoom

| | |
|--|--|
| **Deliverable** | Toolbar zoom + persist в session/localStorage; optional shortcut |
| **Paths** | `ui/docs/web/app.js` (`zoomSelect`), `index.html` |
| **Browser AC** | Reload сохраняет last zoom; print layout не ломается критично |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-02 |

### DD-03 — Open recent

| | |
|--|--|
| **Deliverable** | Меню/dialog Recent вместо `prompt`; Drive objects + Solo local paths |
| **Paths** | `ui/docs/web/app.js` (`openRecentDocs`); `ui/office-shell/web/era-scenario-depth.js` (`listRecent`) |
| **Browser AC** | File→Open recent показывает список; выбор открывает doc |
| **Solo AC** | Recent локальных `.erad` paths; Open last работает |
| **Evidence** | Lab-Demo #16; Control DD-03 |

### DD-04 — Symbol

| | |
|--|--|
| **Deliverable** | Symbol palette (частотные символы); free-text fallback OK |
| **Paths** | `ui/docs/web/app.js` (`insertSymbol`) |
| **Browser AC** | Insert → Symbol открывает palette; вставка в caret |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-04 |

### DD-05 — Go to (page / bookmark)

| | |
|--|--|
| **Deliverable** | Меню Go to bookmark + go to block/page index; bookmark jump уже в коде |
| **Paths** | `ui/docs/web/app.js` (`goToBookmark` / `edit.gotoBookmark`) |
| **Browser AC** | Edit→Go to открывает UI; jump к bookmark и к block index |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-05 |

### DD-06 — Show formatting marks

| | |
|--|--|
| **Deliverable** | Стабильный toggle ¶/↵; подпись «marks lite» (не полный Word) |
| **Paths** | `ui/docs/web/app.js` (`toggleShowMarks`); CSS `era-show-marks` |
| **Browser AC** | Toggle показывает/скрывает marks; persist session optional |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-06 |

### DD-07 — Format Painter

| | |
|--|--|
| **Deliverable** | One-shot apply + double-click continuous (или явный mode); selection apply |
| **Paths** | `ui/docs/web/app.js` (`armFormatPainter` / `applyFormatPainterTo`) |
| **Browser AC** | Copy format с блока → apply на другой; Esc cancels |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-07 |

### DD-08 — Page numbers

| | |
|--|--|
| **Deliverable** | Флаг page numbers виден в H/F strip и в print CSS; export model согласован |
| **Paths** | `ui/docs/web/app.js` (`pageNumbersChk`); `era-docs-core` model/export |
| **Browser AC** | Enable page numbers → видны в strip / print preview |
| **Solo AC** | То же; Save `.erad` сохраняет флаг |
| **Evidence** | Lab-Demo; Control DD-08 |

---

## D2 — Document chrome

### DD-09 — Export / Save PDF

| | |
|--|--|
| **Deliverable** | File→Save as PDF = print pipeline + `@media print`; **не** server-side PDF |
| **Paths** | `ui/docs/web/app.js` (`file.pdf`); `ui/office-shell/web/era-scenario-depth.js` |
| **Browser AC** | Save as PDF открывает print dialog / hint; layout читаем |
| **Solo AC** | То же из Solo File menu |
| **Evidence** | Lab-Demo #13 polish; Control DD-09 |
| **Honesty** | Mid ≠ downloadable blob PDF без print |

### DD-10 — Header / Footer

| | |
|--|--|
| **Deliverable** | Header/Footer strip ↔ model sync; согласовано с DD-08 page numbers |
| **Paths** | `ui/docs/web/app.js` (`#headerStrip`); `era-docs-core` |
| **Browser AC** | Edit H/F → persist → reopen; print показывает H/F |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo #17; Control DD-10 |

### DD-11 — Ruler

| | |
|--|--|
| **Deliverable** | H-ruler ↔ indent mm sync; V-ruler декоративен OK |
| **Paths** | `ui/docs/web/app.js` (`initDocRuler` / `setIndentMm`); `ui/office-shell/web/office.css` |
| **Browser AC** | Drag indent меняет блок; значение видно в UI |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-11 |

### DD-12 — Table of contents

| | |
|--|--|
| **Deliverable** | Insert TOC + refresh + jump по H1–H3 |
| **Paths** | `ui/docs/web/app.js` (`insertTocBlock` / `refreshTocBlock` / `renderTocLinks`) |
| **Browser AC** | Insert TOC; Refresh обновляет; click прыгает к heading |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-12 |

### DD-13 — Line / block numbers

| | |
|--|--|
| **Deliverable** | **Block indices** + явная подпись в UI (не visual wrapped lines) |
| **Paths** | `ui/docs/web/later.js` (`view.lineNumbers`); CSS |
| **Browser AC** | Toggle показывает номера блоков; honesty string в UI |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-13 |
| **Honesty** | Mid ≠ Word line numbers |

### DD-14 — Review accept / reject

| | |
|--|--|
| **Deliverable** | Поштучный accept/reject в `#reviewDlg` + Accept/Reject all; save не ломается |
| **Paths** | `ui/docs/web/later.js` (`tools.review`); `index.html` `#reviewDlg` |
| **Browser AC** | Suggesting/track → accept one → change applied; reject discards |
| **Solo AC** | Local-only review OK; honesty если нет multi-user |
| **Evidence** | Lab-Demo #18; Control DD-14 |

---

## D3 — Export / i18n / collab

### DD-15 — Export RTF

| | |
|--|--|
| **Deliverable** | RTF export со стилями/списками (не «пустой» plain); smoke roundtrip |
| **Paths** | `ui/docs/web/later.js` (`file.rtf`); `crates/era-docs-core/src/convert/rtf_export.rs`; docs-engine; `solo_bridge.rs` |
| **Browser AC** | Export RTF скачивает файл с заметными стилями |
| **Solo AC** | Export через bridge |
| **Evidence** | unit/golden smoke + Lab-Demo; Control DD-15 |

### DD-16 — Text box

| | |
|--|--|
| **Deliverable** | Bordered text-box block: width resize + persist; **не** floating Word text box |
| **Paths** | `ui/docs/web/later.js` (`insertTextBox`); `era-docs-core` `TextBox` |
| **Browser AC** | Insert text box; resize width; save/reopen |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo; Control DD-16 |

### DD-17 — Manage custom styles

| | |
|--|--|
| **Deliverable** | Create / apply / delete named styles без поломки save/sync |
| **Paths** | `ui/docs/web/era_plus.js` (`format.styles`); `#stylesDlg`; `NamedStyle` in core |
| **Browser AC** | Styles dialog: create → apply to block → reopen gallery |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo; Control DD-17 |

### DD-18 — Language (proofing)

| | |
|--|--|
| **Deliverable** | UI az / ru / en на блок + BCP-47 attr; **без** full Hunspell |
| **Paths** | `ui/docs/web/app.js` (`setBlockLanguage`) |
| **Browser AC** | Format→Language ставит az/ru/en; attr сохраняется |
| **Solo AC** | То же |
| **Evidence** | Lab-Demo #19; Control DD-18 |
| **Honesty** | Mid = language attr + hook; Spelling full = out of scope (XL) |

### DD-19 — Presence

| | |
|--|--|
| **Deliverable** | Platform: список peers + caret; Solo: честный local-only banner (не fake multi-peer) |
| **Paths** | `ui/docs/web/app.js` (peers / `presence_caret`); docs-engine `PresenceHub`; Solo boot honesty |
| **Browser AC** | 2 clients → видны peers / caret |
| **Solo AC** | Banner «local only» / single editor; **не** `[x]` как Corp presence |
| **Evidence** | Corp/Browser checklist; Control DD-19 (Solo = honesty column) |

---

## Sync Solo assets (definition of done для UI DD)

После merge в `ui/`:

1. Solo resolve видит repo `ui/` **или** обновлён `apps/era-office-desktop/src-tauri/assets/*`.  
2. `.\scripts\pack-office-solo-lab.ps1 -SkipBuild` (или full) и строки Lab-Demo D-pack.  
3. Обновить Control §4.4.

## Exit Wave D

- DD-01…DD-14: Browser + Solo `[x]` + evidence (unit / Lab-Demo row).  
- DD-15…DD-18: Browser + Solo `[x]`.  
- DD-19: Browser/Corp `[x]`; Solo `[x]` только как honesty.  
- Control §4.4 обновлён; H2H-каталог: эти 19 строк `lite` → `mid`.  
- Product-Readiness: ссылка на Wave D evidence (без переписывания всей Matrix).

## Out of scope

Spelling full (XL), Table engine, Section break, Footnotes, Columns, Compare, Mail merge, native pagination / docx Epic, Hybrid Drive, новый редактор, server-side PDF blob.

## Lab-Demo mapping

| Pack | Lab-Demo rows |
|------|----------------|
| D1 | #16–18 Open recent · Symbol/Go to/Marks/Painter · Page numbers |
| D2 | #19–21 PDF/H/F · Ruler/TOC/block# · Review accept |
| D3 | #22–24 RTF/Text box/Styles · Language · Solo presence honesty |

См. [Lab-Demo § Wave D](Office-Stage-Solo-Lab-Demo.md).