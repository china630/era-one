# Public VBA seed staging (not M2 gate)

Raw / hard OM samples from public cookbooks. **Do not** point M2 gate here.

| Path | Notes |
|------|--------|
| `../corpus_customer/` | Anonymized, parser-friendly rewrites → **M2** |
| [`SOURCES_WAVE2_ANALYSIS.md`](SOURCES_WAVE2_ANALYSIS.md) | Triage: excelworld · lib70 zip · diev · excelpedia · planetaexcel |
| [`SOURCES_WAVE3_ANALYSIS.md`](SOURCES_WAVE3_ANALYSIS.md) | Triage: Chandoo · OsSyLab · TrumpExcel · GoSkills · RibbonX · VBA-JSON |
| [`SOURCES_WAVE4_ANALYSIS.md`](SOURCES_WAVE4_ANALYSIS.md) | Triage: ExcelChamps 100+ · Marius VBA-CODE · TheDataLabs 35 · Collections · Chandoo examples |
| [`macros_rar_classify_report.md`](macros_rar_classify_report.md) | Wave-1 `macros.rar` histogram |
| `target/vba-seed-*/` | Local clones/extracts (gitignored) |

## Why rewrite?

Blog/HTML/xlsx dumps often break parsers or are host-heavy (Outlook/Word/DBF). Keep **intent** as clean `.bas` under `corpus_customer/`.

## Next ingest (priority)

1. **ExcelChamps P0** (wave-4) + TheDataLabs filter/sheet gaps → anon `.bas`  
2. excelworld.ru P0 articles → anon `.bas`  
3. Marius MIT: `WB & WS` / CaseChange / consolidate (LICENSE notice)  
4. diev Apache-2.0 PureLang (`RuSumStr`, `StrUtils`, …) + NOTICE  
5. lib70 English sheets 57–69 (sheet delete/rename only)  
6. Real NDA pilots → true customer anon
