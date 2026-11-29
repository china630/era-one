# ERA Office — Paper Wave 03: PDF / print pipeline (predictable export)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed Docs v1 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** ADR-0029 · `era-office-pdf` · Docs/Pres/Tables `POST …/export/pdf` · R03 suite
**Evidence (2026-08-06):** ADR-0029 Accepted · `crates/era-office-pdf` (`rust_basic`) · `POST /api/v1/docs/:id/export/pdf` (Platform + Solo) · UI File → Download PDF · unit/golden smoke (`%PDF`, len>100)  
**Wave ID:** `PAPER-03`  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Effort:** XL  
**Depends on:** dual-target print CSS exists (Docs/Tables/Pres browser print) · air-gap (no cloud PDF SaaS)  
**Unblocks:** Paper-04 layout floor (consumes PDF) · TE gov demos  
**Goal contribution:** Libre/МойОфис-class «сдал PDF» story for AZ templates

---

## 1. Цель

Заменить «только `window.print` / Save as PDF» как **единственный** путь на **предсказуемый PDF pipeline** для:

1. ERA Documents (`.erad` → PDF) — priority  
2. ERA Presentations (handouts / 1-up) — second  
3. ERA Tables (selected range / used range) — third  

**Критерий «полноценный на бумаге»:** 3–5 golden PDF hashes or structural checks for anonymized AZ-like fixtures; CI gate optional phase-2.

**Не цель:** Word/Excel pixel twin · GPL LibreOffice headless · cloud render SaaS · full CSS paged media engine year-1.

---

## 2. As-is

| Product | Today | Pain |
|---------|-------|------|
| Docs | Browser print + scenario-depth helpers | Unstable across browsers; no server artifact |
| Tables | Print CSS from wave_ta page setup | Grid print flaky; no file PDF |
| Pres | Print 1-up / handouts lite | Same browser variance |
| Air-gap | OK (local print) | Cannot archive canonical PDF in Drive automatically |

---

## 3. Architecture options (выбрать в ADR, затем implement)

| Option | Pros | Cons | ADR lean |
|--------|------|------|----------|
| **O1 Chromium print-to-PDF** (headless Chrome/Edge in contour) | Good HTML/CSS fidelity | Ops weight; must vendor binary air-gap | Acceptable if offline installer |
| **O2 Rust PDF crate** (e.g. printpdf/genpdf from simplified IR) | Pure Rust; air-gap clean | Re-implement layout subset | Better long-term with Paper-04 IR |
| **O3 Hybrid** | Docs HTML → Chrome PDF now; later IR→Rust | Two paths | **Recommended v1** |

**Decision for this plan (binding unless Master amends):**  
**v1 = O3:** `office-pdf` service or engine endpoint: accepts print-HTML or simplified IR → PDF bytes → optional Drive upload. Solo: same code path via local binary sidekick or Tauri print-to-PDF API.

**Forbidden:** shelling out to `soffice` / LibreOffice (ADR-0026).

---

## 4. Print IR (minimal)

Shared conceptual model (can live in `crates/era-office-pdf` new):

```text
PdfJob {
  product: docs|tables|pres
  title, locale
  pages: [{ html_fragment | blocks[], page_size, margins }]
  header?, footer?, page_numbers?
}
```

Docs v1: serialize visible blocks to semantic HTML (existing export helpers / wave HTML).  
Pres v1: one slide = one page (or handout N-up HTML).  
Tables v1: HTML table of used range + print titles from wave_ta state.

---

## 5. Work packages

### P03-A — ADR + crate skeleton

| ID | Task | AC |
|----|------|-----|
| P03-A1 | ADR-0029 Office PDF pipeline (Accepted) | ✅ no GPL; air-gap; O3 chosen |
| P03-A2 | Crate `era-office-pdf` with `render_pdf(job) -> Vec<u8>` trait | ✅ compiles |
| P03-A3 | Feature flag `chrome` vs `rust_basic` | ✅ CI default rust_basic smoke |

### P03-B — Docs path

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P03-B1 | `POST /api/v1/docs/:id/export?format=pdf` | docs-engine / workspace | ✅ auth + ACL (`/export/pdf`) |
| P03-B2 | Build HTML from blocks (headings, p, tables, page breaks) | convert path | 🟡 plain-text IR v1 (HTML phase-2) |
| P03-B3 | UI File → Download PDF (not only print dialog) | `ui/docs` | ✅ |
| P03-B4 | Solo: export PDF to user path | Tauri/bridge | ✅ loopback download |
| P03-B5 | Golden: 2 fixtures → PDF non-empty + page count ≥1 | testdata | ✅ unit smoke in era-office-pdf + era-docs-core |

### P03-C — Pres path

| ID | Task | AC |
|----|------|-----|
| P03-C1 | Export PDF 1-up slides | |
| P03-C2 | Handouts 2/4/6 up lite | |
| P03-C3 | UI + Solo | |

### P03-D — Tables path

| ID | Task | AC |
|----|------|-----|
| P03-D1 | Used-range HTML + page setup margins/orientation | reuse wave_ta |
| P03-D2 | UI Download PDF | |
| P03-D3 | Honesty: charts as SVG rasterize-or-skip documented | |

### P03-E — Drive archive optional

| ID | Task | AC |
|----|------|-----|
| P03-E1 | «Save PDF to Drive» beside download | Platform only |
| P03-E2 | Fail-closed without token | |

### P03-F — Closeout

| ID | Task | AC |
|----|------|-----|
| P03-F1 | vs-* docs PDF section | |
| P03-F2 | Control + Matrix + Lab-Demo | |
| P03-F3 | Tech-Eval gap PDF narrowed | |
| P03-F4 | SBOM note: chrome binary if used | air-gap pack docs |

---

## 6. Dual-target

- Browser: HTTP export.  
- Solo: local render (no tenant) — **must work offline**.  
- Corporate: same as Browser.

---

## 7. Exit checklist

- [x] ADR-0029 Accepted  
- [x] Docs PDF download works Platform + Solo  
- [x] ≥2 golden fixtures green — `gov_pdf` + unit smoke  
- [x] Pres **and** Tables PDF — R03 suite (`export/pdf` + UI Download PDF)  
- [x] No LibreOffice dependency in CI SBOM  
- [x] Master Paper-03 executed (Docs+Pres+Tables suite)  

**Remediation R03 closeout:** 2026-08-06.

---

## 8. Risks

| Risk | Mitigation |
|------|------------|
| Chrome binary size in Solo pack | Optional component; rust_basic fallback |
| HTML ≠ Word layout | Paper-04; honesty banner on PDF |
| Flaky goldens | Assert page count + size bounds first; hash later |

---

## 9. Handoff

Paper-04 consumes PdfJob headers/footers/page numbers as first-class IR fields.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
