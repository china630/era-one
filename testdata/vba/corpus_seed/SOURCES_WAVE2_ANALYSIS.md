# Seed sources wave-2 — analysis (2026-08-07)

Триаж под ERA Script Migration (ADR-0032): **office_shaped** vs **host_interop** vs **formatting/pivot/forms**.  
Не коммитим сырые бинарники/чужой код целиком — только выводы + будущие anon-rewrite.

---

## Scorecard

| Source | Volume | License / redistrib | Fit for M2 | Fit for OM backlog | Priority |
|--------|--------|---------------------|------------|--------------------|----------|
| [excelworld.ru/board/vba/2](https://www.excelworld.ru/board/vba/2) (4 pages, **67** articles) | high | site: attribution required | **High** | High | **P0 next ingest** |
| `VBA Library Codes folder.zip` | **~70** scripts in **27** xlsx (i18n copies of same lib) | unclear commercial pack | Low–Med | Med (delete rows/sheets) | P1 (filter sheets 57–69) |
| [diev/Excel-VBA-Collection](https://github.com/diev/Excel-VBA-Collection) | **84** `.bas`/`.cls` + forms | **Apache-2.0** | Low (file/DBF) | High PureLang RU | **P0 PureLang / gov** |
| [excelpedia сборник](https://excelpedia.ru/sbornik-gotovih-macrosov-vba) | **200+** TOC topics | blog; unclear | Med (Range/data TOC) | High (Pivot/mail map) | P1 catalog only |
| [excelpedia category](https://excelpedia.ru/category/makrosi-v-excel) | **15** listing pages | same | Med | Med | P2 article-by-article |
| [planetaexcel.ru/techniques/3](https://www.planetaexcel.ru/techniques/3/) | claimed large | Anubis bot-wall | ? | ? | **Blocked** — human browser later |

Local extracts (gitignored `target/`):  
`target/vba-seed-lib70/` · `target/vba-seed-diev/` · prior `target/vba-seed-macros/`.

---

## 1. excelworld.ru — «Готовые решения / VBA»

**Structure:** 67 materials · pages 1–4 · buckets: Процедуры (13) · UDF (9) · Полезные приёмы (45).

### Office-shaped / high value for ERA (ingest candidates)

| Topic (from listing) | Class | Why |
|----------------------|-------|-----|
| Пустая ячейка / CountBlank UDF | office / UDF | Pure + Range |
| Считывание диапазона в массив | office | getValues pattern |
| Сортировка диапазона на листе | office mid | Sort OM backlog |
| Автофильтр → разбивка по листам | office mid | AutoFilter |
| Удаление строк по критерию | office | Cells loop / Delete |
| Сравнить два листа | office | CRUD compare |
| Уникальные значения / concat UDF | PureLang+UDF | |
| Clean&Trim диапазона | office | Trim loop (have c10) |
| Существует ли лист | office | have c15 |
| Копирование уникальных | office | |
| Разделение таблицы по листам | office | |
| Сумма прописью UDF | PureLang RU | gov-shaped |
| Application.ScreenUpdating / Calculation off | Application.* stub | v1.1 |
| MsgBox / IsEmpty helpers | office lite | |

### Out-of-SLA / skip for M2 %

FileDialog · text import/export · IE/Mail.ru · PDF→Excel · IP address · nanoCAD · Access/Power Query · UserForm calendar/ListView · clipboard · protect paths.

**Verdict:** лучший **публичный каталог** для следующего ingest (по 1 статье → anon `.bas`). Обязательна ссылка на excelworld.ru.

---

## 2. VBA Library Codes folder.zip

**Reality check:** не 70 отдельных `.bas`, а **27 языковых копий** одной библиотеки; English workbook ≈ **70 sheets** with code in cells (**no** `vbaProject.bin`).

### Category mix (from sheet1 + sheet samples)

| Bucket | Approx | ERA class |
|--------|--------|-----------|
| Word / PDF convert, merge, split, extract images | ~15+ | **host** (Word/Acrobat COM) |
| Outlook mail / GAL / move / drafts / mail-merge | ~25+ | **host** |
| File rename / folder compare / FS | ~8 | **host** (FileSystemObject) |
| Excel sheet ops: delete rows/cols, blank rows, rename/create sheets, list names | **~sheets 57–69** | **office_shaped** |
| Multi-workbook extract / PDF email drafts | rest | host |

**Office-shaped gems (English sheet names):**  
`DeleteRowsByValue` · `DeleteColumnsByHeaderValue` · `DeleteBlankRows/Columns` · `DeleteEven/OddNumberedRows` · `OutputSheetNames` · `RenameSheets` · `CreateNewSheets`.

**Verdict:** для M2 брать **только Excel-sheet cluster (~10)**; остальное — частота CreateObject/Outlook/Word для honesty backlog. Не коммитить весь xlsx.

---

## 3. diev/Excel-VBA-Collection (Apache-2.0)

Real RU **bank / Финмониторинг / DBF / СКУД** stack — ближе к «заказчику-госу», чем блог-сниппеты.

| Area | Modules | ERA fit |
|------|---------|---------|
| `VBA/` core | DBF3x, ChkData, RuSumStr, CWinDos, KeyValue, StrUtils, MenuBar, UserForm1… | PureLang UDF **high**; file/DBF **host**; FormIR sample |
| `BClient/` | large legacy Bank-Client | mostly host/file/menu |
| `Turniket/` | HR time report | niche host + sheet |

Keyword hits (84 modules): `Range(` 22 · `Cells(` 16 · `MsgBox` 20 · `Open`/Freefile 10+ · `CreateObject` 1.

**Best for ERA (with Apache NOTICE):**

- `RuSumStr.bas` — сумма прописью / parse amounts (RU)
- `StrUtils.bas`, `Printf.bas`, `Base36.bas`, `KeyValue.bas` (ИНН/счёт)
- `ChkData.bas` — validation rules pattern (logic, not COM)
- `SheetUtils.bas` — print layout sketch
- `UserForm1.frm` — FormIR frequency only

**Avoid as M2 Range CRUD:** DBF3x, TextFile, MiscFiles, Export, Menu*, Jpg2Xlsx.

**Verdict:** P0 for **PureLang / gov UDF corpus** (separate from Range M2 or tagged). License OK with attribution.

---

## 4. excelpedia.ru

### [Сборник](https://excelpedia.ru/sbornik-gotovih-macrosov-vba) — TOC map → EOM backlog

| Section | ERA mapping |
|---------|-------------|
| Workbook / Worksheets / Range / Data | office_shaped candidates |
| Pivot (~15 topics) | `excel_v1_1` pivot stubs |
| Charts | out / later |
| Mail / Access / Word / PowerPoint | host_interop |
| Protect / Print / AutoFilter | mid OM |

### [Category makrosi](https://excelpedia.ru/category/makrosi-v-excel) — 15 pages

Article themes: last row/col, AutoFilter (text/number/date/color), chart titles, intro OM — good **tutorial** depth, ingest one article at a time when needed.

**Verdict:** use as **checklist**, not bulk dump. Prefer excelworld for concrete snippets + diev for RU UDFs.

---

## 5. planetaexcel.ru/techniques/3

Fetch blocked by **Anubis** anti-bot PoW. No automated triage this wave. Open in browser → export interesting codes manually if needed.

---

## Cross-source OM frequency (what to grow next)

| OM / pattern | Seen in | Action |
|--------------|---------|--------|
| Delete rows by criteria / blank | excelworld, lib70, yonkov | already partly in c08/c14; deepen |
| Trim / Clean range | excelworld, yonkov | c10 |
| Sheet exists / rename / create / list | excelworld, lib70, diev | c15 + new |
| Array load from Range | excelworld | sandbox getValues |
| AutoFilter / split by unique | excelworld, excelpedia | EOM v1.1 |
| Sort range / sheets | excelworld | v1.1 |
| UsedRange / End(xlUp) | everywhere | v1.1 UsedRange |
| Application.ScreenUpdating | excelworld | stub no-op |
| Ru sum-in-words / Base36 / INN | diev, excelworld | PureLang corpus |
| Outlook / Word / PDF / DBF / FSO | lib70, diev, excelpedia | keep as host skip fixtures |
| UserForm / ListBox / calendar | excelworld, diev | FormIR only |

---

## Recommended next ingest order (when you say «поехали»)

1. **excelworld P0 set (~8–12 anon `.bas`)** — empty cell, array read, delete-by-criteria, unique copy, sheet-exists (if not dup), Clean&Trim, sum-proписью lite.  
2. **diev PureLang** — `RuSumStr` / `StrUtils` / `Base36` slices under Apache NOTICE → `corpus_customer` or `corpus_purelang/`.  
3. **lib70 English sheets 57–69** — rewrite DeleteBlank*/RenameSheets (no FSO paths).  
4. excelpedia — only if gap remains after 1–3.  
5. planetaexcel — manual after Anubis.

**Do not** raise M2 bar using host-heavy lib70/diev DBF without class split (same as `c06`/`c18` skip).

---

## Honesty

Public seeds ≠ customer corpus. RFQ still: anonymized office-shaped (+ pilot).  
diev is the closest to **real RU gov automation**, but mostly **file/DBF**, not Spreadsheet CRUD SLA.
