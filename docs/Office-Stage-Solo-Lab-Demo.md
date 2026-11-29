# Office Stage — Solo Lab Demo (portable pack)

**Targets: Browser ❌ · Solo ✅ · Corporate ❌**  
**Status:** [x] 2026-08-13 — pack + headless Lab-Demo 1–15 (`scripts/run-office-solo-lab-demo.ps1`).  
**Not:** Tech Eval sign-off · Store listing · EV publish · Pilot field.

## Purpose

One person without IDE can demo Docs / Tables / Presentations / Projects from a portable folder.

## Pack

```powershell
.\scripts\pack-office-solo-lab.ps1          # build release + dist/office-solo-lab/
.\scripts\pack-office-solo-lab.ps1 -Zip     # also dist/office-solo-lab.zip
.\scripts\pack-office-solo-lab.ps1 -SkipBuild -Zip  # reuse existing release exe
```

| Artifact | Role |
|----------|------|
| `dist/office-solo-lab/era-office-desktop.exe` | Shared binary |
| `dist/office-solo-lab/assets/` | Solo SPAs (must sit next to exe) |
| `era-office-{docs,tables,presentations,projects,suite}.cmd` | SKU launchers |
| `README-LAB.txt` | Short operator note |

Requires **WebView2** on the demo machine.

## Headless smoke (CI / pre-demo)

```powershell
.\scripts\smoke-office-solo-lab.ps1
.\scripts\run-office-solo-lab-demo.ps1
# → reports/office-solo-lab-demo-*.log  (rows 1–15 headless)
```

| ID | Criterion | Evidence |
|----|-----------|----------|
| AC-LAB-1 | Pack dir has exe + assets + 5 `.cmd` | `pack-office-solo-lab.ps1` |
| AC-LAB-2 | Unit smoke PASS | `smoke-office-solo-lab.ps1` log |
| AC-LAB-3 | Lab-Demo rows 1–15 headless PASS | `run-office-solo-lab-demo.ps1` → `reports/office-solo-lab-demo-*.log` |

## GUI checklist (1–15)

Headless evidence 2026-08-13: `scripts/run-office-solo-lab-demo.ps1` → `reports/office-solo-lab-demo-*.log` (`cargo test -p era-office-desktop --lib lab_demo` — 14 PASS). Live WebView still useful for TE photos; rows 1–15 are **not** a dump of manual GUI on the operator.

| # | Step | Pass? |
|---|------|-------|
| 1 | `era-office-suite.cmd` → hub with 4 product links | [x] 2026-08-13 `lab_demo_01` |
| 2 | `era-office-docs.cmd` → Docs (no hub); File Open/Save `.erad` | [x] `lab_demo_02` |
| 3 | `era-office-tables.cmd` → Tables; Open/Save `.erat` | [x] `lab_demo_03` |
| 4 | `era-office-presentations.cmd` → Pres; edit slide; Export pptx | [x] `lab_demo_04` |
| 5 | `era-office-projects.cmd` → Projects; add task; Save `.eraj` | [x] `lab_demo_05_06` |
| 6 | Restart Projects SKU → tasks still on disk after Open | [x] `lab_demo_05_06` |
| 7 | Suite running → second launch with `deck.erap` path focuses / opens Pres | [x] `lab_demo_07_08` ext→Pres |
| 8 | Argv `era-office://open?path=/tables/solo` routes to Tables | [x] `lab_demo_07_08` |
| 9 | Mail / Office AI nav blocked or no-op in Solo | [x] `lab_demo_09` |
| 10 | Hub → License: preview year / paste ERA1 / Clear token | [x] `lab_demo_10` |
| 11 | Docs File → New from template (Приказ/Акт) | [x] `lab_demo_11` |
| 12 | Mid-edit reload → Restore draft banner | [x] `lab_demo_12` JS present |
| 13 | File → Print / Save as PDF | [x] `lab_demo_13` menu |
| 14 | Tables Find/Replace; Open recent | [x] `lab_demo_14` |
| 15 | Import docx/xlsx → compatibility banner | [x] `lab_demo_15` |

### Wave D — Docs lite→mid (manual, after code)

План: [`Office-Stage-SD-Wave-D-Plan.md`](Office-Stage-SD-Wave-D-Plan.md) · трекинг Control §4.4.  
Код ещё не обязателен для прохождения строк 1–15. После «делай D» отмечать:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 16 | D1 | Docs File→Open recent — dialog/list (не `prompt`) | [ ] |
| 17 | D1 | Insert Symbol palette; Go to bookmark/block; Show marks; Format Painter | [ ] |
| 18 | D1 | Page numbers visible in H/F strip and Print | [ ] |
| 19 | D2 | Save as PDF = print pipeline; H/F edit persists after Save `.erad` | [ ] |
| 20 | D2 | Ruler indent; TOC insert/refresh/jump; block numbers honesty label | [ ] |
| 21 | D2 | Review: accept/reject one change + All; Save OK | [ ] |
| 22 | D3 | Export RTF with styles; Text box width; Manage styles create/apply | [ ] |
| 23 | D3 | Format→Language az/ru/en on block persists | [ ] |
| 24 | D3 | Solo: presence/local banner honesty (не fake multi-peer) | [ ] |

### Wave E — Docs mid→deep (manual smoke)

План: [`Office-Stage-SD-Wave-E-Plan.md`](Office-Stage-SD-Wave-E-Plan.md) · Control §4.5 `[x]` (code 2026-08-05).  
Unit: `cargo test -p era-docs-core --lib` PASS (ordered list RTF Wave E). Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 25 | E1 | Font/size on selection; Styles H1–H3; Manage styles create/apply/reopen | [~] code ready |
| 26 | E1 | Bullets/numbered + list level ± / restart | [~] code ready |
| 27 | E2 | Image width + wrap inline/square; honesty not Word float | [~] code ready |
| 28 | E2 | Page setup margins live; H/F print chrome; TOC multilevel refresh/jump; text box width | [~] code ready |
| 29 | E3 | Find match case + Next/Prev highlight | [~] code ready |
| 30 | E3 | Replace match case; Suggesting badges; Review next/prev accept | [~] code ready |
| 31 | E3 | Comments resolve + filter unresolved; Solo local honesty | [~] code ready |
| 32 | E4 | Template chooseOption; Import docx keeps font size; Export docx named; ODT/RTF lists | [~] code ready |
| 33 | E5 | Version Restore (Browser); Symbol at caret; Format Painter selection; Solo versions honesty | [~] code ready |
| 34 | E6 | AI Summarize insert / Rewrite selection (Browser); Solo Platform-only toast | [~] code ready |

### Wave F — Docs lite+XL/Epic→mid (manual smoke)

План: [`Office-Stage-SD-Wave-F-Plan.md`](Office-Stage-SD-Wave-F-Plan.md) · Control §4.6 `[x]` (code 2026-08-05).  
Unit: `cargo test -p era-docs-core --lib` — 37 PASS (docx `w:tbl` + `import_odt`). Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 35 | F1 | Section break marker; Endnote insert + jump; Columns 2/3 + print | [~] code ready |
| 36 | F2 | Table Tab/cell nav; Export/Import docx keeps table cells | [~] code ready |
| 37 | F3 | Spelling wordlists + suggest/ignore; Compare side-by-side / Solo .erad; Mail merge CSV preview/apply/TXT | [~] code ready |
| 38 | F4 | Print layout toggle + page-frame hint; Print/Save as PDF H/F/page# | [~] code ready |
| 39 | F5 | Import .odt; Import docx table without legacy_dropped for tbl | [~] code ready |

### Wave G — Docs mid→deep all Effort (manual smoke)

План: [`Office-Stage-SD-Wave-G-Plan.md`](Office-Stage-SD-Wave-G-Plan.md) · Control §4.7 `[x]` (code 2026-08-05).  
Unit: `cargo test -p era-docs-core --lib` — 37 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 40 | G1 | New blank A4 seed; Share dlg; Print chrome sync; dirty/saved + Save As; undo coalesce; rich/plain paste; word count sel/doc | [~] code ready |
| 41 | G2 | Bookmark Go-to list; page break I/O; hyperlink dlg+Ctrl+click; HR; super/sub exclusive; colors; clear→Normal; indent/spacing sync | [~] code ready |
| 42 | G3 | Drive 403 fail-closed; Solo crash-draft restore; Intent expired/bad-sig toast | [~] code ready |
| 43 | G4 | Table header/borders; compare apply hunk; mail merge apply-all; print/preview frames; ODT widen; honesty walls in About | [~] code ready |

### Wave H — Docs none→lite S/M/L (manual smoke)

План: [`Office-Stage-SD-Wave-H-Plan.md`](Office-Stage-SD-Wave-H-Plan.md) · Control §4.8 `[x]` (code 2026-08-05).  
Unit: `cargo test -p era-docs-core --lib` — 37 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 44 | H1 | Change case; Dark mode; Properties; Export TXT/HTML (+ EPUB honesty); Cover; Drop cap; Reveal formatting | [~] code ready |
| 45 | H2 | Borders/shading; Tabs; Char spacing; Text effects | [~] code ready |
| 46 | H3 | Paste special; Clipboard history; Smart paste; Nav pane; Options; Protect soft-lock | [~] code ready |
| 47 | H4 | Signature; Quick parts; Video/audio placeholder; Restrict editing; Thesaurus/Translate air-gap | [~] code ready |

### Wave I — Docs none→lite XL/Epic (manual smoke)

План: [`Office-Stage-SD-Wave-I-Plan.md`](Office-Stage-SD-Wave-I-Plan.md) · Control §4.9 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-docs-core --lib` — 37 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 48 | I1 | Digital seal stub; Read/Outline modes; Split window | [~] code ready |
| 49 | I2 | Chart table ph; Cross-ref; Caption; Citation/Sources | [~] code ready |
| 50 | I3 | Themes; Multilevel list designer; Combine revisions | [~] code ready |
| 51 | I4 | Math/Shapes/Fields/Content control stubs; Master docs; Grammar/Macros/OLE/OOXML honesty | [~] code ready |

### Wave J — Docs lite→mid S/M/L (manual smoke)

План: [`Office-Stage-SD-Wave-J-Plan.md`](Office-Stage-SD-Wave-J-Plan.md) · Control §4.10 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-docs-core --lib` — 38 PASS (meta roundtrip). Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 52 | J1 | Change case range/sentence; Dark+print; Properties meta; HTML marks export; Cover options; Drop cap; Reveal live+copy | [~] code ready |
| 53 | J2 | Borders/tabs/spacing/effects mid status | [~] code ready |
| 54 | J3 | Paste special modes; Clipboard panel; Nav highlight; Options wire; Protect dirty guard | [~] code ready |
| 55 | J4 | Signature at caret; Media link; Thesaurus offline replace; Translate air-gap | [~] code ready |

### Wave K — Docs lite→mid XL/Epic (manual smoke)

План: [`Office-Stage-SD-Wave-K-Plan.md`](Office-Stage-SD-Wave-K-Plan.md) · Control §4.11 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-docs-core --lib` — 38 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 56 | K1 | Seal/re-verify; View persist+Outline nav; Split scroll sync | [~] code ready |
| 57 | K2 | Chart CSS bars; Cross-ref jump; Caption renumber; Citation panel | [~] code ready |
| 58 | K3 | Themes→H1–H3; List multi-apply; Combine hunk accept/reject | [~] code ready |
| 59 | K4 | Math/shapes/fields/controls mid; Master UI; Grammar stubs; OLE/Macros/OOXML honesty | [~] code ready |

### Wave L — Docs mid→deep S/M/L (manual smoke)

План: [`Office-Stage-SD-Wave-L-Plan.md`](Office-Stage-SD-Wave-L-Plan.md) · Control §4.12 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-docs-core --lib` — 38 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 60 | L1 | Case multi-block; Dark panes; Props/custom; HTML+TXT; Cover meta; Drop-cap lines; Reveal clear/apply | [~] code ready |
| 61 | L2 | Borders presets; Tab ruler; Char spacing range; Text effect gallery | [~] code ready |
| 62 | L3 | Paste HTML-strip; Clipboard pin; Smart paste; Nav filter; Options live; Soft PIN protect | [~] code ready |
| 63 | L4 | QP gallery; Media link/path; Thesaurus expand; Glossary translate | [~] code ready |

### Wave M — Docs mid→deep XL/Epic (manual smoke)

План: [`Office-Stage-SD-Wave-M-Plan.md`](Office-Stage-SD-Wave-M-Plan.md) · Control §4.13 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-docs-core --lib` — 38 PASS. Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 64 | M1 | Seal deep; View/nav; Split sync+refresh | [~] code ready |
| 65 | M2 | Multi-series chart; xref; caption/bib; citation CRUD | [~] code ready |
| 66 | M3 | Themes live; List restart; Combine hunks | [~] code ready |
| 67 | M4 | Math palette; Shape resize; Fields TIME; CC placeholder; Grammar; honesty | [~] code ready |

### Waves TB–TF — Tables H2H ladder to deep (manual smoke)

План: [`Office-Stage-SD-Wave-TB-TF-Plan.md`](Office-Stage-SD-Wave-TB-TF-Plan.md) · Control §4.15–4.19 `[x]` · canvas **268/282**.

| # | Pack | Check | Status |
|---|------|-------|--------|
| 73 | TB | Insert→Table / Crosstab / XLOOKUP / CF scale; Help→walls VBA/PQ/LAMBDA | [~] code ready |
| 74 | TC–TF | About depth ladder; conflict banner deep; Solo asset `wave_ladder.js` | [~] code ready |

### Wave TA — Tables none→lite S/M/L + ui→lite (manual smoke)

План: [`Office-Stage-SD-Wave-TA-Plan.md`](Office-Stage-SD-Wave-TA-Plan.md) · Control §4.14 `[x]` (code 2026-08-06).  
Unit: `cargo test -p era-tables-core` — 35 PASS (+ wave_ta golden). Manual Solo/Browser:

| # | Pack | Step | Pass? |
|---|------|------|-------|
| 68 | TA1 | Insert→Functions: ISBLANK / COUNTA / IFS / IFERROR / LEFT / TODAY / POWER | [~] code ready |
| 69 | TA2 | VLOOKUP exact; INDEX/MATCH; SUMIFS; named range in SUM; circular → `#CIRC!` | [~] code ready |
| 70 | TA3 | Page setup + print titles/header; Fill series; Show formulas; Split window | [~] code ready |
| 71 | TA4 | Image; CF highlight; styles; validation; dedupe; text-to-columns; combo chart; structure protect | [~] code ready |
| 72 | TA-UI | Paste formulas/formats; Go To; zoom/gridlines; multi-sort; format painter; conflict banner | [~] code ready |

Demo license caps (save blocked over limit without token): Docs ≤5 blocks · Tables ≤25 cells · Pres ≤5 slides · Projects ≤15 tasks.  
Activate via hub License UI (`/api/v1/solo/license`) or `ERA_SOLO_LICENSE` env (env wins).

## Honesty

- Lab / PR demo only — **not** TE-DOC/TE-T/TE-P sign-off.
- **Not** Microsoft Store / Partner Center listing.
- Wave D mid ≠ Word parity; Wave E deep ≠ XL/Epic; Wave F mid on XL/Epic ≠ Hunspell / layout engine / full OOXML; Wave G deep ≠ Hunspell / Word sections / layout crate / server PDF / CRDT; Wave H lite ≠ crypto protect / EPUB3 / cloud translate; Wave I lite ≠ OMML / drawing canvas / VBA / CryptoPro / CSL; Wave J mid ≠ IRM / EPUB3 / cloud MT; Wave K mid ≠ OMML / drawing / VBA / CryptoPro / CSL / Editor AI; Wave L deep ≠ IRM / EPUB3 / cloud MT / WordArt; Wave M deep ≠ OMML / drawing / VBA / CryptoPro / CSL / Editor AI; Wave TA lite ≠ Excel calc/Pivot/VBA/PQ; Waves TB–TF deep ≠ Excel twin / Pivot cache / VBA / PQ / LAMBDA.
- Corporate profile: see [Office-Stage-Corp-Lab-Demo.md](Office-Stage-Corp-Lab-Demo.md).

## Related

- [Office-Scenario-Depth-Control.md](Office-Scenario-Depth-Control.md) §4.4–4.14
- [Office-Stage-SD-Wave-TA-Plan.md](Office-Stage-SD-Wave-TA-Plan.md)
- [ERA-Tables-vs-Excel.md](ERA-Tables-vs-Excel.md)
- [Office-Stage-SD-Wave-M-Plan.md](Office-Stage-SD-Wave-M-Plan.md)
- [Office-Stage-SD-Wave-L-Plan.md](Office-Stage-SD-Wave-L-Plan.md)
- [Office-Stage-SD-Wave-K-Plan.md](Office-Stage-SD-Wave-K-Plan.md)
- [Office-Stage-SD-Wave-J-Plan.md](Office-Stage-SD-Wave-J-Plan.md)
- [Office-Stage-SD-Wave-I-Plan.md](Office-Stage-SD-Wave-I-Plan.md)
- [Office-Stage-SD-Wave-H-Plan.md](Office-Stage-SD-Wave-H-Plan.md)
- [Office-Stage-SD-Wave-G-Plan.md](Office-Stage-SD-Wave-G-Plan.md)
- [Office-Stage-SD-Wave-F-Plan.md](Office-Stage-SD-Wave-F-Plan.md)
- [Office-Stage-SD-Wave-E-Plan.md](Office-Stage-SD-Wave-E-Plan.md)
- [Office-Stage-SD-Wave-D-Plan.md](Office-Stage-SD-Wave-D-Plan.md)
- [Office-Stage-Solo-SKU-Distro.md](Office-Stage-Solo-SKU-Distro.md)
- [Office-Product-Readiness-Matrix.md](Office-Product-Readiness-Matrix.md) § Desktop
- [apps/era-office-desktop/README.md](../apps/era-office-desktop/README.md)
