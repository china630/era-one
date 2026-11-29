# Gov corpus (PAPER-08 / SD-05 / GAP-TE-DOC04)

Synthetic **PII-free** AZ-like OOXML fixtures for CI fidelity gates.  
Regenerate: `python scripts/gen_gov_corpus.py`

| Fixture | Path | Expected | Known drops |
|---------|------|----------|-------------|
| Order simple | `docx/gov_order_simple.docx` | import paragraphs + table | complex styles |
| Order header | `docx/gov_order_header.docx` | import body | real sectPr headers (Paper-04) |
| Act bilingual | `docx/gov_act_bilingual.docx` | import AZ/RU text | |
| Estimate basic | `xlsx/gov_estimate_basic.xlsx` | import values + SUM formula | chart DrawingML |
| Estimate multi | `xlsx/gov_estimate_multisheet.xlsx` | import ≥1 sheet | multi-sheet if not in package |
| Budget charts | `xlsx/gov_budget_charts.xlsx` | numeric grid for charts | native Excel charts |
| Status deck | `pptx/gov_status_deck.pptx` | ≥2 slides, titles | animations |
| Status objects | `pptx/gov_status_objects.pptx` | ≥2 slides | freeform shapes (Paper-06) |

**Do not** commit customer PII. Corpus proves **floor**, not Word/Excel twin.
