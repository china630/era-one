# VBA lab corpus (Phase A)

Synthetic `.bas` modules for ERA Script Migration (ADR-0032). No customer PII.

| File | Intent |
|------|--------|
| 01–05 | CRUD / control flow / MsgBox |
| 06 | UDF |
| 07–08 | Events |
| 09–10 | host_interop (Win32 / CreateObject) |
| 11–16 | ActiveSheet, strings, loops, form, ambiguous, ThisWorkbook |

Classifier: `era_vba_extract::classify`. Extract: `era-vba-migrate extract`.  
PureLang transpile (Phase B): `era-vba-migrate transpile <file.bas>` · goldens `testdata/vba/emit/` (`ERA_UPDATE_GOLDEN=1`).
