# ADR-0029: Office PDF / print pipeline (O3 hybrid)

**Статус:** Accepted  
**Дата:** 6 августа 2026 г.  
**Контекст:** ERA Office требует предсказуемый PDF-артефакт для Docs/Tables/Pres без browser-only
`window.print`, в air-gap контуре и без GPL runtime (см. [`ADR-0026`](0026-sovereign-office-engine.md)).  
**Связано:** [`ADR-0026`](0026-sovereign-office-engine.md) · Paper-03 · Paper-04 (layout IR)

---

## 1. Решение

**O3 Hybrid v1:**

| Слой | v1 (CI default) | v2 (optional) |
|------|-----------------|---------------|
| Render | **`rust_basic`** — `crates/era-office-pdf`, pure Rust (`printpdf`) из упрощённого `PdfJob` IR | **`chrome`** — headless Chromium/Edge print-to-PDF из HTML (offline installer в контуре) |
| Wire | `POST /api/v1/docs/:id/export/pdf` → PDF bytes | same endpoint; feature flag / contour profile |
| Solo | Тот же Rust path через `solo_bridge` loopback | optional sidekick binary |

**Print IR (`PdfJob`):** product (`docs|tables|pres`), title, locale, pages (plain lines or HTML fragment),
optional header/footer/page numbers — shared crate `era-office-pdf`; Paper-04 расширяет поля.

**Docs v1:** blocks → plain text lines (inlines concatenated); page breaks respected; title from `DocMeta`.

---

## 2. Запрещено

| Вариант | Причина |
|---------|---------|
| **LibreOffice / `soffice` headless** | GPL runtime — запрещено ADR-0026 |
| Cloud PDF SaaS (Adobe API, etc.) | air-gap / phone-home |
| Shell-out to OnlyOffice/Collabora | out of scope ADR-0026 |

---

## 3. Air-gap

- CI и Solo default: **только `rust_basic`** — без внешних бинарников.
- `chrome` feature — opt-in компонент контура; SBOM документирует vendored binary.
- Нет сетевых вызовов при render.

---

## 4. Fidelity (honesty)

- v1 PDF ≠ Word layout; disclaimer в UI (`EraScenarioDepth.exportPdfHint` / honesty banner).
- Golden v1: `%PDF` magic + min size + page count ≥1; structural hash — phase-2 CI gate.
- Paper-04 поднимает layout floor; PdfJob headers/footers/page numbers — first-class.

---

## 5. Consequences

- `era-docs-core::convert::export_pdf` — thin wrapper над `era-office-pdf`.
- Platform `docs-engine` + Solo `solo_bridge` — один контракт `/export/pdf`.
- Tables/Pres PDF — Paper-03 follow-on (P03-C/D); crate IR уже product-agnostic.
- Product-Readiness: «Download PDF» ≠ «print CSS pixel twin».
