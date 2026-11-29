# ERA Office — Scenario Depth Wave F Plan (Docs H2H lite+XL/Epic → mid)

**Дата:** 5 августа 2026 г.  
**Статус:** Executed 2026-08-05 — Control §4.6 DF-01…12 `[x]`; evidence: `cargo test -p era-docs-core --lib` — 37 PASS (docx table + ODT import); H2H canvas lite+XL|Epic = 0; ERA 140/242  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅** (Corporate = shared UI через tenant; Solo — через bridge)  
**Канон:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2 · §4.6  
**Зависимость:** Wave [E](Office-Stage-SD-Wave-E-Plan.md) executed (mid+S/M/L → deep)  
**Связано:** Wave [D](Office-Stage-SD-Wave-D-Plan.md) · [Lab-Demo](Office-Stage-Solo-Lab-Demo.md) · Product-Readiness · H2H Docs canvas

## Цель

Закрыть **12** пробелов ERA Documents с глубиной **lite** и Effort **XL / Epic** до целевой глубины **mid**: демо-worthy + честные лимиты; без Hunspell, Word sections, true layout engine, server PDF, full OOXML.

**Канон mid:** работает предсказуемо на демо; ограничения в UI/About/canvas notes; score +0.5×12 ≈ ERA 140/242.

## Dual-target (обязательно)

1. Правки UX только в [`ui/`](../ui/) (+ `era-docs-core` / docs-engine при необходимости).  
2. После изменения SPA — Solo lab pack подхватывает те же ассеты.  
3. В каждом PR: `Targets: Browser | Solo | Corporate`.  
4. Platform-only не маскировать как Solo-готово.

## Порядок задач

| Step | Pack | IDs | Зависимости |
|------|------|-----|-------------|
| F1 | Structure | DF-03…DF-05 | — |
| F2 | Tables | DF-02 | feeds DF-09 |
| F3 | Tools | DF-06…DF-08 | — |
| F4 | Print chrome | DF-01, DF-11, DF-12 | — |
| F5 | I/O | DF-09, DF-10 | F2 tables |

```mermaid
flowchart LR
  F1[F1 Structure] --> F2[F2 Tables]
  F2 --> F5[F5 I/O]
  F3[F3 Tools] --> Evidence[Control DF plus canvas]
  F4[F4 Print chrome] --> F5
  F1 --> Evidence
  F2 --> Evidence
  F5 --> Evidence
```

**Минимум «демо закрыто»:** F1+F2+F4. Полный Exit = F1–F5.

---

## F1 — Structure

### DF-03 — Section break

| | |
|--|--|
| **Deliverable** | Section marker + soft page-break I/O (ODT/docx lite); honesty: not Word per-section page setup |
| **Paths** | `ui/docs/web/era_plus.js`, `app.js`, `odt_export.rs`, `docx_export.rs` / import |
| **Browser AC** | Insert section → marker visible; export keeps break-ish; About honesty |
| **Solo AC** | То же в `.erad` |
| **Evidence** | Lab-Demo F; Control DF-03 |
| **Honesty** | No per-section H/F / columns / page size |

### DF-04 — Footnote / Endnote

| | |
|--|--|
| **Deliverable** | Endnote insert + renumber; footnote polish; ODF/docx note lite as styled para |
| **Paths** | `era_plus.js`, `app.js`, model `Endnote` or Footnote kind, export |
| **Browser AC** | Insert footnote + endnote; renumber on delete; jump works |
| **Solo AC** | То же |
| **Evidence** | Control DF-04 |
| **Honesty** | Not page-bottom / end-of-doc Word placement engine |

### DF-05 — Columns

| | |
|--|--|
| **Deliverable** | Persist columns 1–3; print CSS column-count; optional column break marker |
| **Paths** | `later.js`, `index.html`, `applyPageChrome` |
| **Browser AC** | Set 2/3 columns → screen + print preview; reopen keeps |
| **Solo AC** | То же |
| **Evidence** | Control DF-05 |
| **Honesty** | Whole-doc only; not section-scoped |

---

## F2 — Tables

### DF-02 — Table

| | |
|--|--|
| **Deliverable** | Cell nav UX polish; **docx `w:tbl` import/export**; golden testdata |
| **Paths** | `docx_import.rs`, `docx_export.rs`, `ui/docs/web/app.js`, `testdata/` |
| **Browser AC** | Insert/edit table; export/import docx roundtrips cells |
| **Solo AC** | То же via bridge |
| **Evidence** | `cargo test` docx table golden; Control DF-02 |

---

## F3 — Tools

### DF-06 — Spelling

| | |
|--|--|
| **Deliverable** | Offline wordlists en/ru/az + suggestions + persist ignore; not Hunspell |
| **Paths** | `app.js` (`runSpellingLite` → mid), optional `spell-wordlists.js` |
| **Browser AC** | Flag unknown; suggest; ignore persists session; lang packs |
| **Solo AC** | То же offline |
| **Evidence** | Control DF-06 |
| **Honesty** | Wordlists ≠ Hunspell / Grammar Editor |

### DF-07 — Compare documents

| | |
|--|--|
| **Deliverable** | Drive compare + Solo `.erad` path; side-by-side panel |
| **Paths** | `later.js` `runCompare` |
| **Browser AC** | Compare vs Drive id shows side-by-side diff |
| **Solo AC** | Compare vs local `.erad` |
| **Evidence** | Control DF-07 |
| **Honesty** | Block/line text diff; no apply-as-revisions |

### DF-08 — Mail merge

| | |
|--|--|
| **Deliverable** | CSV file picker + preview + optional write-back; TXT download labeled |
| **Paths** | `later.js` `runMerge`, `index.html` merge dlg |
| **Browser AC** | Pick CSV → preview → download / apply first row |
| **Solo AC** | То же |
| **Evidence** | Control DF-08 |

---

## F4 — Print chrome

### DF-01 — Print layout

| | |
|--|--|
| **Deliverable** | Toggle print-layout preview; multi-page visual stack; `@page` sync |
| **Paths** | `app.js` `view.printLayout`, `index.html` CSS |
| **Browser AC** | Toggle on/off; pages stack; margins match page setup |
| **Solo AC** | То же |
| **Evidence** | Control DF-01 |
| **Honesty** | CSS pages ≠ layout engine |

### DF-11 — Paginated layout engine (preview mid)

| | |
|--|--|
| **Deliverable** | Multi-page **preview frames** from content height; no new layout crate |
| **Paths** | `app.js`, CSS `.era-page-frame` |
| **Browser AC** | Long doc shows ≥2 page frames in print layout |
| **Solo AC** | То же |
| **Evidence** | Control DF-11 |
| **Honesty** | Preview only — not paginated layout engine |

### DF-12 — Print-true pagination

| | |
|--|--|
| **Deliverable** | Screen breaks closer to print; H/F + page#; `@media print` columns |
| **Paths** | `index.html` print CSS, print chrome |
| **Browser AC** | Print/Save as PDF shows H/F/page#; columns in print |
| **Solo AC** | То же browser print path |
| **Evidence** | Control DF-12 |
| **Honesty** | Browser print ≠ server PDF |

---

## F5 — I/O

### DF-09 — Native .docx fidelity (slice)

| | |
|--|--|
| **Deliverable** | Tables roundtrip reduces `legacy_features_dropped` for `w:tbl`; banner honesty for drawings/controls |
| **Paths** | `docx_import.rs`, `docx_export.rs`, UI banner |
| **Browser AC** | Import docx with table → table block; export keeps table; drawings still flagged |
| **Solo AC** | То же |
| **Evidence** | golden + Control DF-09 |
| **Honesty** | Not Word parity / complex OOXML |

### DF-10 — Native ODT

| | |
|--|--|
| **Deliverable** | `import_odt` lite (paras/headings/tables/lists) + roundtrip smoke golden |
| **Paths** | new `odt_import.rs`, convert mod, engine/Solo routes |
| **Browser AC** | Open `.odt` → editable doc; export roundtrip smoke |
| **Solo AC** | То же via bridge |
| **Evidence** | `cargo test` odt import; Control DF-10 |

---

## Out of scope

- Hunspell / Grammar Editor  
- Per-section page setup / H/F / columns  
- True layout engine crate / server PDF  
- Full OOXML (controls, VML, drawings fidelity)  
- `era: none` XL/Epic (Math, Charts, macros, …)  
- mid+XL Track changes / Real-time co-edit deepen  

## Exit checklist

- [x] Control §4.6 DF-01…12 `[x]` + evidence  
- [x] H2H canvas: 0 remaining `lite`+`XL|Epic`  
- [x] Lab-Demo Wave F rows  
- [x] Solo asset sync DoD (`ui/docs/web` SSOT; desktop resolve_asset_roots)  
- [x] `cargo test -p era-docs-core --lib` PASS (37) 
