# ERA Office — Paper Wave 08: Gov OOXML corpus + CI fidelity gates

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)  
**Wave ID:** `PAPER-08`  
**Targets: Browser n/a · Solo n/a · CI ✅ · Lab ✅**  
**Effort:** M (process + tests)  
**Depends on:** `testdata/gov/README.md` · convert pipelines docs/tables/pres · GAP-TE-DOC04 ✅  
**Unblocks:** TE credibility · SD-05 ✅ · Paper-03/04/05 goldens  
**Goal contribution:** cheapest high-leverage «полноценность на бумаге»  
**Evidence:** `scripts/gen_gov_corpus.py` → `testdata/gov/{docx,xlsx,pptx}/` · `scripts/run-gov-corpus.ps1` · `cargo test -p era-docs-core --test gov_corpus` PASS (3) · `cargo test -p era-tables-core --test gov_corpus` PASS (3) · `cargo test -p era-pres-core --test gov_corpus` PASS (2)

---

## 1. Цель

Собрать **обезличенный гос-подобный корпус** и повесить **CI gates**:

| Format | Min fixtures | Gate |
|--------|--------------|------|
| DOCX | 3 | import → native → export → structural/golden compare |
| XLSX | 3 | import → `.erat` → export; formulas subset assert |
| PPTX | 2 | import → `.erap` → export; slide count + title text |

Plus: dropped-features banner expectations documented per fixture.

**Не цель:** customer PII in git · bit-exact Office twin · wait forever for «идеальный» тендерный файл.

---

## 2. As-is (post-execute)

```text
testdata/gov/
- docx×3 · xlsx×3 · pptx×2 (synthetic, no PII)
- README matrix fixture → features → known drops
scripts/gen_gov_corpus.py · scripts/run-gov-corpus.ps1
SD-05 [x] · GAP-TE-DOC04 [x]
```

Existing non-gov goldens remain in crates (`az_sum`, `az_deck`, docx tables, etc.).

---

## 3. Corpus acquisition strategy (paper process)

| Step | Action | Owner |
|------|--------|-------|
| 1 | Synthesize AZ-like templates **without PII** (приказ, смета, презентация отчёта) | Eng + product |
| 2 | Optionally sanitize real samples offline → commit only scrubbed | Human |
| 3 | License note: internal testdata, not redistributable office binaries | README |
| 4 | Unblock Control SD-05 / GAP-TE-DOC04 | Docs update |

**Synthetic-first** so wave is not `[blocked]` on customers.

Suggested synthetic set:

1. `gov_order_simple.docx` — heading, paragraphs, numbered list, table 3×3  
2. `gov_order_header.docx` — + header/footer placeholders (feeds Paper-04)  
3. `gov_act_bilingual.docx` — AZ/RU paragraphs  
4. `gov_estimate_basic.xlsx` — SUM/SUMIF/VLOOKUP sheet  
5. `gov_estimate_multisheet.xlsx` — 2 sheets + cross-sheet ref  
6. `gov_budget_charts.xlsx` — numbers for chart (Paper-05)  
7. `gov_status_deck.pptx` — 4 slides title/body  
8. `gov_status_objects.pptx` — reserved for Paper-06 (optional phase-2)

---

## 4. Work packages

### P08-A — Corpus files

| ID | Task | AC |
|----|------|-----|
| P08-A1 | Create synthetic docx×3 under `testdata/gov/docx/` | files exist |
| P08-A2 | Create synthetic xlsx×3 under `testdata/gov/xlsx/` | |
| P08-A3 | Create synthetic pptx×2 under `testdata/gov/pptx/` | |
| P08-A4 | README matrix: fixture → expected features → known drops | |

### P08-B — Automated gates

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P08-B1 | Docs: import/export test per gov docx | `era-docs-core` / docs-engine | PASS |
| P08-B2 | Tables: import/export + formula smoke | `era-tables-core` | PASS |
| P08-B3 | Pres: import/export slide count | `era-pres-core` | PASS |
| P08-B4 | CI job or existing stage gate includes gov suite | scripts / GHA | green |
| P08-B5 | Optional: `scripts/run-gov-corpus.ps1` | scripts | documented |

### P08-C — Product hooks

| ID | Task | AC |
|----|------|-----|
| P08-C1 | GAP-TE-DOC04 → `[x]` or narrowed | Tech-Eval-Gap |
| P08-C2 | Control SD-05 → `[x]` with evidence path | Control |
| P08-C3 | Lab-Demo: «open gov fixture» row | |
| P08-C4 | Dropped-features UI still shows on heavy imports | manual once |

### P08-D — Closeout

| ID | Task | AC |
|----|------|-----|
| P08-D1 | Master Paper-08 executed | |
| P08-D2 | Link corpus from Acceptance-System | |

---

## 5. Exit checklist

- [x] ≥8 fixtures committed (8: docx×3 · xlsx×3 · pptx×2) — 2026-08-06  
- [x] CI/gov script green — `scripts/run-gov-corpus.ps1`; CI job `office-gov-corpus`; `gov_corpus` + `gov_pdf` tests 
- [x] SD-05 / GAP-TE-DOC04 updated with evidence — Control §4.1 · Tech-Eval-Gap-List · Matrix  
- [x] No PII — synthetic-only; policy in `testdata/gov/README.md`  
- [x] Honesty: corpus proves **floor**, not Word twin  

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Waiting on real customer files | Synthetic-first mandatory |
| Flaky OOXML | Assert structure not bytes |
| License of sample content | Author internally |

---

## 7. Handoff

Paper-03/04/05/06 add fixtures into this tree as they land. **Master runs Paper-08 early** (parallel with 01/02).
