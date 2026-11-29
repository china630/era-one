# ERA Office — Paper Wave 04: Documents layout floor (sections / headers / PDF)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 04a+04b lite 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** header/footer model + PDF `{page}`/`{pages}` · `sections[]` SectionProps · ≠ Word twin  
**Wave ID:** `PAPER-04`  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Effort:** Epic (split 04a / 04b)  
**Depends on:** Paper-03 PDF pipeline (soft — can stub HTML print first) · Docs H2H Wave M deep honesty for headers  
**Unblocks:** gov doc acceptance narrative vs Writer/Word  
**Goal contribution:** largest Docs engine gap vs Libre/МойОфис on paper

---

## 1. Цель

Поднять Documents с «block editor + deep UI honesty» до **layout floor**:

### 04a — Headers / footers / page numbers (must)

- Model fields on document: header/footer rich or plain + page number tokens (`{page}`, `{pages}`, date).  
- Visible in print preview + Paper-03 PDF.  
- Different first page optional lite.

### 04b — Sections lite (should)

- Section breaks already partially in UI waves → **live** section properties: margins, orientation per section lite.  
- Page restart numbering per section optional.

**Не цель:** full Word pagination twin · footnote engine parity · text boxes / floating frames · OMML · columns newspaper engine (columns lite only if cheap).

---

## 2. As-is

| Item | Reality |
|------|---------|
| Blocks | ProseMirror-pattern block list in `era-docs-core` |
| Page break / section break | UI/deep from Waves H–M; may be markers without full layout engine |
| Headers/footers | Deep honesty / print CSS meta — not full model-driven PDF |
| vs-Word | Explicit ≠ Word layout crate |

---

## 3. Architecture

```mermaid
flowchart LR
  Blocks[Doc blocks] --> LayoutIR[LayoutIR pages]
  Meta[header footer section props] --> LayoutIR
  LayoutIR --> Preview[Print preview UI]
  LayoutIR --> PdfJob[Paper-03 PdfJob]
```

**LayoutIR v1:** list of pages `{ blocks_slice | continued, header_html, footer_html, page_no }`.  
Pagination heuristic v1: approximate by block height constants (not browser layout measurement) **or** measure in headless chrome (ties to Paper-03 O1). Prefer measure-in-chrome for 04a if O3 hybrid exists; else heuristic + honesty.

---

## 4. Work packages

### P04a-A — Model

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P04a-A1 | `DocMeta.headers` / `footers` / `page_numbers` schema | `era-docs-core` | serde roundtrip |
| P04a-A2 | Ops to set header/footer | docs-engine sync | WS op or REST patch |
| P04a-A3 | Tokens `{page}` `{pages}` resolved at render | pdf/html | |

### P04a-B — UI

| ID | Task | AC |
|----|------|-----|
| P04a-B1 | Insert → Header/Footer editors (deepen Wave M) | persist |
| P04a-B2 | Print preview pane shows header/footer | |
| P04a-B3 | Solo mirror | |

### P04a-C — PDF / print

| ID | Task | AC |
|----|------|-----|
| P04a-C1 | PdfJob includes header/footer | Paper-03 |
| P04a-C2 | Golden PDF/HTML with page numbers | |

### P04b-A — Sections

| ID | Task | AC |
|----|------|-----|
| P04b-A1 | Section properties struct on breaks | |
| P04b-A2 | UI section dialog (margins/orient) | |
| P04b-A3 | PDF respects section orient if cheap; else honesty | |

### P04-D — Closeout

| ID | Task | AC |
|----|------|-----|
| P04-D1 | vs-Word layout section updated | |
| P04-D2 | Control § Paper-04a/04b | |
| P04-D3 | Inventory DOC-HEADER / DOC-SECTION Full | |
| P04-D4 | Lab-Demo header/footer smoke | |
| P04-D5 | Master split status: 04a then 04b | |

---

## 5. Exit checklist

### 04a exit (required before calling Paper-04 «usable»)

- [x] Header/footer in model + UI + PDF — DocOp `SetHeaderFooter` + `wave_paper04.js` + PDF tokens  
- [x] Page numbers visible in PDF for 1 fixture — `gov_pdf` / `gov_order_header`  
- [x] Dual-target synced — Solo `docs-web`  
- [x] Honesty: ≠ Word layout engine still stated  

### 04b exit

- [x] Section props persist — `SetSections` + UI  
- [x] At least orientation or margins affect PDF/print — `pdf_export` section page size  
- [x] Docs updated — Remediation Master R04  

**Remediation closeout:** 2026-08-06 — see [`Office-Stage-Paper-Remediation-Master-Plan.md`](Office-Stage-Paper-Remediation-Master-Plan.md).

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Infinite pagination rabbit hole | Cap: headers/footers + page# + section margins only |
| Conflict with block editor UX | Preview mode separate from edit |
| Depends Paper-03 slip | Ship HTML print preview first; PDF when ready |

---

## 7. Handoff

Paper-08 gov corpus should include 1 doc with header/footer. Paper-07 Sign may anchor in header.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
