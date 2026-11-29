# Seed sources wave-4 — analysis (2026-08-07)

Дополнение к [`SOURCES_WAVE3_ANALYSIS.md`](SOURCES_WAVE3_ANALYSIS.md).  
Триаж: **office_shaped** · **formatting** · **host** · **lang/PureLang** · **skip**.

Источники из запроса пользователя; спойлеры ExcelChamps раскрыты в полном дампе страницы (upload).

---

## Scorecard

| Source | Volume | License | Fit M2 | Fit backlog | Priority |
|--------|--------|---------|--------|-------------|----------|
| [ExcelChamps 100+ macros](https://excelchamps.com/blog/useful-macro-codes-for-vba-newcomers/) | **~135 Sub** + 5 Func (13 категорий) | blog © — **rewrite** | **Very High** | High (OM width) | **P0 snippets** |
| [Marius-Dragan/VBA-CODE](https://github.com/Marius-Dragan/VBA-CODE) | **88** files · **368 Sub / 156 Func** · MIT | **MIT** | Med (filter) | Med–High | **P1 filtered** |
| [TheDataLabs 35 essentials](https://thedatalabs.org/35-essential-vba-code-for-everyday-excel-tasks/) | **35** listed · ~32 Sub + helpers | blog © — rewrite | **High** | Med | **P0 lite** |
| [Excel Macro Mastery — Collections](https://excelmacromastery.com/excel-vba-collections/) | tutorial + downloadable patterns | site © | Low (not M2 %) | **PureLang / engine** | P2 lang note |
| [Chandoo VBA examples index](https://chandoo.org/wp/excel-vba/examples/) | A–Z link hub (~40 topics) | site norms | Med as index | Med | P1 index |

Local clone: `target/vba-seed-marius/` (gitignored).

---

## 1. ExcelChamps — «100 Excel VBA Codes» (spoilers open)

**What it is:** curated beginner/office macro library; page ships full pasteable `Sub` bodies (not just titles).  
**Dump:** upload `useful-macro-codes-for-vba-newcomers-0.md` (~2800 lines) — spoilers already expanded.

### Category → ERA class

| Category | ~codes | Class | Notes for ERA |
|----------|--------|-------|---------------|
| Cells & Ranges | 10 | **office_shaped** | serial #, insert rows/cols, autofit, unmerge, unhide — core OM |
| Formatting & Highlighting | 20 | **formatting** (+ some office) | duplicates/top-10/errors; events `Worksheet_BeforeDoubleClick`; spellcheck host-ish |
| Text & String | 10 | **office / PureLang** | Upper/Lower/Proper; UDF `RemoveFirstC`, `Rvrse`, `NumberToWords` |
| Numbers & Dates | 19 | **office_shaped** | multiply/add selection, strip decimals, date parts, R1C1 toggle |
| Worksheet Management | 16 | **office_shaped** | insert/hide/delete/protect/sort sheets, TOC sheet |
| Workbook & File | 11 | mixed | backup/combine/export sheets = office; `CreateDirectory` / inactivity = **host/FSO** |
| Printing & PDF | 5 | **export_io / host** | `ExportAsFixedFormat`, PrintOut — skip M2 % |
| Charts & Pivot | 9 | **formatting / stub OM** | RefreshAllPivots good for backlog stubs |
| Automation & Utilities | 16 | mixed | **3× Outlook email** = host; GoalSeek/Speak/Calculator/Google = host |
| Error Handling | 5 | **patterns** | `LogError` → sheet log — good migrate idiom, not CRUD |
| Power Query via VBA | 5 | **host / product gap** | `ThisWorkbook.Queries` — no Era PQ host; skip M2 |
| AI + VBA (ChatGPT) | 4 | **skip** | external LLM — air-gap antithetical |
| OneDrive & SharePoint | 4 | **host / cloud** | path quirks — skip product path |

### P0 rewrite shortlist (office, parser-friendly)

Copy intent only into `corpus_customer/` as clean `.bas` (no blog HTML):

1. `AddSerialNumbers` · `InsertMultipleRows/Columns` · `UnmergeCells` · `UnhideRowsColumns`
2. Case: `ConvertToUpper/Lower/ProperCase` · `RemoveSpaces`
3. Values: `MultiplyAllValues` · `ConvertToValues` · `ReplaceBlankWithZero`
4. Sheets: `InsertMultipleSheets` · `HideAllButActiveSheet` · `UnhideAllWorksheets` · `DeleteBlankWorksheets` · `SortWorksheets` · `ProtectAllSheets`
5. WB: `CopySheetToNewWorkbook` · `CombineWorkbooks` · `ExportSheetsToWorkbooks` (sanitize paths)
6. Filter-adjacent from Formatting only if Selection/UsedRange loops stay simple

### Explicit skip (do not inflate M2)

- Outlook / `SendWorkbookByEmail` / `SendCustomEmail`
- Power Query refresh block
- ChatGPT / Copilot section
- OneDrive/SharePoint path helpers
- Shell calculator, Google hyperlink, `Application.Speech`
- PDF/Print folder batch

**Verdict:** strongest **public pasteable office corpus** in wave-4 — same tier as TrumpExcel, larger. Prefer rewrite over scraping live page again.

---

## 2. Marius-Dragan/VBA-CODE (MIT)

**What it is:** project-style Excel VBA (modules + forms), retail/ops flavored; [MIT](https://github.com/Marius-Dragan/VBA-CODE/blob/master/LICENSE).  
**Clone:** `target/vba-seed-marius/` — **77 `.bas` + 9 `.frm` + 2 `.cls`**, ~368 Sub / 156 Function.

### Folder triage

| Folder | Verdict | Why |
|--------|---------|-----|
| `CaseChange` | **office_shaped** | Upper/Lower/Proper + cell menu |
| `CompareLists` / `CompareTwoLists` / `CompareFunction` | **office / PureLang** | list compare; CompareFunction may be pure |
| `CopyAllDataToOneSheet` | **office_shaped** | consolidate sheets → one |
| `CopyEachSheetToNewWorkbook` · `SortActiveSheets` | **office_shaped** | WB/WS ops |
| `WB & WS` | **office_shaped** | Combine columns/WS/WB, CopyEachWSToNewWB |
| `MergeMultipleCellsIntoOne` · `SplitStringInMultipleCells` | **office_shaped** | text↔cells |
| `RemoveNonPrintableCharacters` | **office_shaped** | trim/clean |
| `SuperMidFunction` | **PureLang** | string UDF |
| `Utilities` (subset) | mixed | AutoFit, Trim, Sort sheets, CopySheets — keep; Ribbon/RegKey/LoopThroughFiles — host |
| `Forms` · `ProgressBar` · `BestSeller` · `FlaggingReport` · `ManipulateData` | **forms / domain** | UserForm + retail reports — H3 FormIR later, not M2 CRUD |
| `SendEmailFromExcel` | **host** | Outlook |
| `EditPrintOutProperties` · `Export` | **export_io** | print/PDF |
| `Infor M3 API - Data upload` (~30 files) | **host / HTTP** | ERP API — skip entirely for Script Mig seed |
| `ConsReport` · `RTVReport` · `AdvanceMultipleCriteriaFilter` | domain + filter | optional later rewrite if Range-heavy |

### MIT ingest rules

- Attribution + LICENSE notice when copying/adapting.
- Prefer **anon rewrite** of 8–12 small Subs from `WB & WS`, `CaseChange`, `CopyAllDataToOneSheet`, `CompareLists`, `RemoveNonPrintableCharacters` — drop retail column hardcodes (`AF`, style/fabric).
- Do **not** pull Infor M3 or Outlook into `corpus_customer`.

**Verdict:** good **MIT** complement to OsSyLab; filter hard — half the repo is forms/ERP/print.

---

## 3. TheDataLabs — 35 essential VBA codes

**What it is:** TOC of everyday Excel tasks with full code blocks (upload `35-essential-vba-code-for-everyday-excel-tasks-2.md`).

### Inventory (35 titles)

| # | Theme | Class |
|---|-------|-------|
| 1–2 | New file SaveAs ± password | office (file OM) |
| 3–9 | Insert/rename/duplicate/delete/move sheet; copy/move to new WB | **office_shaped** |
| 10–14 | Protect/unprotect sheet/range/workbook ± password | **office_shaped** (protect OM) |
| 15–18 | Headers, gridlines, border, bold/italic | **formatting** |
| 19–20 | Copy / Cut range sheet→sheet | **office_shaped** |
| 21–28 | Filter check/remove/apply; date/number filter; copy/delete/cut filtered | **office_shaped** (AutoFilter) |
| 29 | Last non-blank row | **office_shaped** |
| 30–31 | Filtered first/last row; delete/cut filtered rows | **office_shaped** |
| 32–34 | Send file/sheet/range via **Outlook** (+ `RangetoHTML`) | **host** |
| 35 | Save and close | office lite |

**P0:** items 3–9, 19–20, 21–29 (and protect 10–14 as protect stubs).  
**Skip M2:** 32–34 Outlook.  
**Overlap:** heavy overlap with ExcelChamps / TrumpExcel — ingest **once** as shared anon IDs (`cNN`), cite both sources in comment header.

**Verdict:** compact **P0 lite** checklist; use to fill gaps (AutoFilter + protect) rather than duplicate case-conversion again.

---

## 4. Excel Macro Mastery — Collections guide

**What it is:** deep tutorial on VBA `Collection` (vs arrays, keys, For Each, sort, pass/return). Not an office macro cookbook.

**ERA mapping:**

| VBA concept | Era Script / engine |
|-------------|---------------------|
| `New Collection` / `.Add` / `.Item` / `.Remove` / `.Count` | JS Array / Map or host Collection polyfill |
| Keyed Collection | `Map` / object dictionary (cf. VBA-JSON / Scripting.Dictionary) |
| OM collections (`Workbooks`, `Worksheets`, `Range`) | EOM IR — already product path |

**Verdict:** **P2 language note** for PureLang / parser tests (`testdata` Collection idioms), **not** an M2 customer-corpus source. Optional: 2–3 tiny `.bas` fixtures that only exercise Collection + loop (no Excel OM) under `corpus_seed/` or PureLang suite — do not count toward M2 office %.

---

## 5. Chandoo.org — Excel VBA Examples index

**URL:** [chandoo.org/wp/excel-vba/examples](https://chandoo.org/wp/excel-vba/examples/) — A–Z hub (last updated note: 2013; links still useful).

### Interesting office-shaped topics (follow selectively)

| Topic | Class | Comment |
|-------|-------|---------|
| Converting Formulas using VBA | office | same as OsSyLab Convert_Formulas |
| Merge Cells without Losing Data | office | string join pattern |
| Move data one sheet → many | office | split/distribute |
| Split Excel File / Split Text | office | |
| Refresh Pivot Tables | stub OM | |
| Highlight row & column of selected cell | events + format | |
| Countdown Timer / Clock | UI timer | low priority |
| Create PowerPoint from Excel | **host** | |
| Printing via Word / Tweets / Stock quotes | **host** | |
| Sudoku / Games / Tag cloud | demo | skip M2 |
| Database Using Excel / Shop demo | app-shaped | forms later |

**Verdict:** same role as wave-3 Chandoo forum thread — **P1 index**, not bulk scrape. Prefer ExcelChamps/TheDataLabs for pasteable CRUD; open Chandoo article only when topic missing (e.g. merge-without-lose, sheet split).

---

## Recommended ingest order (wave-4)

1. **ExcelChamps P0 shortlist** → anon `.bas` in `corpus_customer/` (largest office yield).  
2. **TheDataLabs** AutoFilter + sheet CRUD gaps only (dedupe vs Champ/Trump).  
3. **Marius** MIT: `WB & WS` + CaseChange + CopyAllDataToOneSheet + CompareLists (+ LICENSE notice).  
4. **Collections:** optional PureLang fixtures — separate from M2 gate.  
5. **Chandoo examples:** pull 1–2 missing topics on demand.  
6. Keep host/PQ/AI/OneDrive/Outlook/Infor **out** of M2 %.

## Honesty

Public blog/MIT seed still ≠ NDA customer corpus. M2 % after ingest remains **public-seed M2**, not pilot SLA.
