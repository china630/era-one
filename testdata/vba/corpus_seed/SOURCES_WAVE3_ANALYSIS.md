# Seed sources wave-3 — analysis (2026-08-07)

Дополнение к [`SOURCES_WAVE2_ANALYSIS.md`](SOURCES_WAVE2_ANALYSIS.md).  
Триаж: **office_shaped** · **formatting** · **host** · **tooling (не макросы)**.

---

## Scorecard

| Source | Volume | License | Fit M2 | Fit backlog | Priority |
|--------|--------|---------|--------|-------------|----------|
| [Chandoo thread #13013](https://chandoo.org/forum/threads/what-are-the-best-ready-made-multiple-use-macros-from-the-web.13013/) | forum + outbound links | forum norms / per-site | **High as index** | High | **P0 index** |
| [OsSyLab/Excel-VBA-Macros](https://github.com/OsSyLab/Excel-VBA-Macros) | **20** packs (`.bas`+`.xlsm`+docs) | attribution; © reserved | Med (~5–7 office) | Med | P1 filtered |
| [TrumpExcel 24 macros](https://trumpexcel.com/excel-macro-examples/) | **24** ready snippets | blog (use rewrite) | **High** | Med | **P0 snippets** |
| [GoSkills VBA library](https://www.goskills.com/excel/resources/vba-code-library) | beginner library | course site | High lite | Med | P1 |
| SlideShare «40 ready-to-use…» | claimed book/PDF | blocked / unclear | ? | ? | **skip auto** |
| [fernandreu/office-ribbonx-editor](https://github.com/fernandreu/office-ribbonx-editor) | WPF **tool** (MIT) | MIT | **None** (not VBA corpus) | Ribbon UI product | **out of Script Mig** |
| [VBA-tools/VBA-JSON](https://github.com/VBA-tools/VBA-JSON) | `JsonConverter.bas` | **MIT** | Low (lib) | PureLang/host Dictionary | P2 library note |

Local clones: `target/vba-seed-ossylab/` · `target/vba-seed-json/`.

---

## 1. Chandoo.org thread — «best ready-made macros»

**What it is:** crowd-sourced «greatest hits for Personal Macro Workbook», not a code dump.  
**Value for ERA:** curated **link map** to high-reuse routines (same class as excelworld TOC).

### Outbound hubs (from thread)

| Link | Why it matters | ERA class |
|------|----------------|-----------|
| [rondebruin.nl/tips](http://www.rondebruin.nl/tips.htm) | classic tips vault (mail/PDF/files heavy) | mostly **host**; skim office tips |
| [snb-vba.eu](http://www.snb-vba.eu/index_en.html) | dense idioms | PureLang / advanced — parse carefully |
| Roberto Mensa (e90e50) | advanced VBA | same |
| [contextures.com/excelfiles](http://www.contextures.com/excelfiles.html) | Debra Dalgleish samples | mixed; good Pivot/filter freq |
| Peltier / DataPig / Daily Dose | chart/pivot format macros | formatting / pivot stubs |
| Name Manager (jkp-ads) / Chart Labeler | **add-ins** | not migrate corpus |
| McGimpsey password removal / pagesetup | PMW utilities | protect/print OM; **password cracker = ethics skip** |
| Chandoo interactive dashboards | product demos | charts/UI — not CRUD M2 |

**PMW filter from OP:** code must paste into Personal Macro Workbook — good proxy for «small reusable office utilities» (unhide, convert formulas→values, sort sheets) vs multi-file host jobs.

**Verdict:** do **not** scrape whole forum; use as **P0 shortlist generator**. Prefer TrumpExcel/GoSkills for pasteable Range CRUD; follow Ron de Bruin/Contextures only for specific named tips.

---

## 2. OsSyLab/Excel-VBA-Macros (20 packs)

Cloned: each folder ≈ `.bas` + `.xlsm` + `.md` + screenshot. License: use/modify/distribute **with attribution** (also «All rights reserved» — keep rewrites + credit).

### Class mix (heuristic on `.bas`)

| Class | Folders |
|-------|---------|
| **office_shaped** | Automatic_Report_Generator · Auto_Insert_Date · Convert_Formulas_to_Values · Protect_Unprotect_Sheet · Quatation_Calculator · Remove_Blank_Duplicates |
| **formatting** | Auto_Format · Conditional_Formatting · Exact_Match_Highlight · Daily_Task_Tracker · Combine_Files_To_Sheets* |
| **export_io** | Export_To_PDF · One_Click_Export_Pro |
| **host** | Automatic_Outlook_Mail_Sender · Export_To_PowerPoint · Excel & Python_Integration · Data_Summary* |
| **forms** | User_Form_Data_Entry · Advanced_Search&Filter |
| **pivot** | Dynamic_Dashboard_Update |

\*Combine_Files often FileDialog/Workbooks.Open → treat as **host** in practice.  
\*Data_Summary may use PivotCaches.

**Best for M2 rewrite:** Remove_Blank_Duplicates · Convert_Formulas_to_Values · Auto_Insert_Date (event) · Protect (stub) · Quotation_Calculator (math UDF-ish).  
**Skip:** Outlook, PowerPoint, Python shell, UserForm `.frx`, PDF export paths.

**Also useful:** `.xlsm` samples → **MS-OVBA extract smoke** (real `vbaProject.bin`), not only ERA lab CFB.

---

## 3. TrumpExcel — [24 Useful Excel Macro Examples](https://trumpexcel.com/excel-macro-examples/)

Excellent **beginner office_shaped** list (already in upload). Overlap with yonkov/excelpedia, but clean pasteable Subs.

| Example | ERA |
|---------|-----|
| Unhide/Hide sheets · Sort sheets · Unhide rows/cols | office (Hidden OM) |
| Protect/Unprotect all sheets | protect stub |
| Unmerge · Convert formulas→values · Insert alternate rows | office / mid |
| Worksheet_Change timestamp | **events** (have similar) |
| Highlight alternate / blanks / comments / misspell | formatting |
| Refresh all pivots | pivot stub |
| Upper case / GetNumeric / GetText UDFs | **PureLang UDF** |
| Save as PDF / SaveAs timestamp path | host / export |
| Sort by column(s) | Sort OM backlog |

**Verdict:** **P0** for anon rewrites next to excelworld — especially formulas→values, sheet hide/unhide loops, GetNumeric/GetText UDFs.

---

## 4. GoSkills — [VBA Code Library](https://www.goskills.com/excel/resources/vba-code-library)

Beginner library (Alan Murray). Sections:

- Common tasks: Autofit, Copy/Paste, ClearHyperlinks, FormatFormulas, ConvertFormulas→Values  
- Worksheets / Workbooks: unhide, protect, open/close  
- Files: PDF export, LoopAllFiles, FileDialog → **host**  
- Features: Sort, AutoFilter, Charts → mid / formatting  
- Events: Workbook_Open, Worksheet_Change  

**Verdict:** same band as TrumpExcel; good for **Filter/Sort** frequency; skip file-loop/email attach.

---

## 5. SlideShare «40 ready-to-use Excel VBA…»

Client challenge / load failure in automated fetch. Treat as **unavailable** until manual PDF download. If obtained: same triage (office vs host); check copyright before any rewrite commit.

---

## 6. office-ribbonx-editor — что это

**Не коллекция макросов.** Это standalone **редактор Custom UI / RibbonX** (XML внутри `.xlsm`/`.docx` zip): вилка старого Microsoft Custom UI Editor, WPF, MIT.

| Для ERA Script Migration | Для ERA Office product |
|--------------------------|------------------------|
| **Не** seed VBA corpus | Возможно позже: tooling для ribbon в Solo/Corporate |
| Не открывает VBA modules | Редактирует `customUI.xml` / icons |

**Verdict:** вынести из VBA seed backlog. Отдельная продуктовая заметка «Ribbon customize tool» если понадобится.

---

## 7. VBA-tools/VBA-JSON

MIT library: `JsonConverter.bas` — parse/stringify JSON for VBA (often + Scripting.Dictionary / VBA-Dictionary).

| Aspect | Note |
|--------|------|
| Class | PureLang-ish library + late Dictionary; file example uses FSO (**host**) |
| M2 | Not Range CRUD; optional **PureLang stress** / ambiguous Call |
| Product | Customers embed this in macros → migrate path should **stub or rewrite to native JSON** in Era Script (`JSON.parse`) — honesty: don't claim full VBA-JSON twin |
| License | MIT — OK to study; don't vendor entire `.bas` into ERA runtime |

**Verdict:** document as **known dependency pattern** in customer macros; golden: `ParseJson` → diagnostic / map to JS JSON.

---

## Cross-wave priority (updated)

```text
P0 ingest (office_shaped .bas rewrites):
  1. TrumpExcel 24 (sheet loops, formulas→values, UDFs)
  2. excelworld P0 (wave-2)
  3. GoSkills Filter/Sort/ConvertFormulas subset

P1:
  OsSyLab: Remove_Blank_Duplicates, Convert_Formulas_to_Values (+ xlsm OVBA smoke)
  diev PureLang (wave-2, Apache NOTICE)

P2 / notes only:
  VBA-JSON pattern → Era Script JSON
  Chandoo outbound hubs (Ron/snb/Contextures) — tip-by-tip
  SlideShare if human downloads PDF

OUT of Script Mig seed:
  office-ribbonx-editor (Ribbon XML tool)
  Outlook / PPT / Python / password-removal crackers
```

---

## Honesty

- Blog + Fiverr packs ≠ NDA customer corpus.  
- OsSyLab `.xlsm` good for **extract** tests; code still needs anon rewrite for M2.  
- RibbonX editor and VBA-JSON are **adjacent tooling/libs**, not «20 macros to copy into corpus_customer».
