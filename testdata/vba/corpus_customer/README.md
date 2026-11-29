# M2 — customer-like / public-seed corpus (H2+)

**Purpose:** release-gate corpus for metric **M2** (≥80% office-shaped resolve).  
**Not** a dump of real customer IP. Mix of **synthetic customer-shaped** + **anonymized public seed** rewrites.

## Origins (this wave)

| Source | What we took | What we skipped |
|--------|--------------|-----------------|
| `macros.rar` → Word HTML cookbook (~347 Sub/Function, 2012) | Patterns: delete empty rows, hidden rows, UsedRange, sheet-exists UDF | Raw HTML (unparseable as-is); Import/SaveAs/disk/Outlook |
| [Yonkov 18 macros](https://yonkov.github.io/ru/post/18-ready-to-use-vba-codes-that-will-save-your-day/) | #2–3,5,7,17 + reduced #1 | #13 Pivot, #14–16 Outlook/PPT/Word, passwords, `C:\Temp` |
| sitestory / exceltable | *not ingested yet* (binaries / Pivot-heavy) | — |

Classify report (local extract): `target/vba-seed-macros/classify_report.md`  
(office_shaped≈203 · host_or_pivot≈17 · formatting≈7)

## Intake (real pilot samples)

1. Obtain `.xlsm` / `.bas` under **NDA** (pilot / TE / pre-sales).  
2. Prefer offline discovery: extract+classify on-site → agree which modules may leave the contour.  
3. Anonymize before commit:
   - strip comments with names/paths/emails/connection strings;
   - rename sheets/companies → `Data` / placeholders;
   - drop encrypted / p-code-only / binary `.frx` without consent.
4. Place files here with prefix `cNN_` and update the table below.  
5. Run: `.\scripts\run-vba-migrate-corpus.ps1 -Customer`  
6. Do **not** mark M2 PASS without gate ≥80%.

## Fixtures

| File | Intent | Origin |
|------|--------|--------|
| `c01_invoice_fill.bas` | CRUD loops + named sheet | synthetic |
| `c02_cost_udf.bas` | Public Function UDF | synthetic |
| `c03_sheet_change.bas` | Worksheet_Change | synthetic |
| `c04_export_msg.bas` | MsgBox | synthetic |
| `c05_nested_grid.bas` | Nested Cells | synthetic |
| `c06_host_createobject.bas` | CreateObject (skip M2 %) | synthetic |
| `c07_show_hidden.bas` | Unhide rows/cols | yonkov #2 |
| `c08_delete_empty_rows.bas` | UsedRange + CountA + Delete | yonkov #3 / rar |
| `c09_fill_blanks_zero.bas` | For Each fill blanks | yonkov #5 |
| `c10_trim_selection.bas` | Trim loop | yonkov #7 |
| `c11_findword_udf.bas` | Split/Trim UDF | yonkov #17 |
| `c12_copy_range_same_book.bas` | Copy/Paste same book | yonkov #1 reduced |
| `c13_flag_high_values.bas` | Threshold flag Cells | yonkov-inspired |
| `c14_kill_hidden_rows.bas` | Hidden + Delete | macros.rar |
| `c15_sheet_exists_udf.bas` | For Each Worksheets | macros.rar |
| `c16_sum_used_block.bas` | UsedRange sum UDF | macros.rar-inspired |
| `c17_notify_done.bas` | MsgBox | yonkov-style |
| `c18_host_outlook_send.bas` | Outlook CreateObject (skip M2 %) | yonkov #14 |

## Honesty

RFQ: “≥80% on anonymized office-shaped corpus (lab + public seed + pilot anon)” — not “any macro / any blog zip”.  
Host fixtures (`c06`, `c18`) are **excluded** from M2 %. Lab corpus remains M1.
