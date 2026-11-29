# Field / TE — Script Migration demo pack (H3)

**Honesty card (say this out loud):**

> ERA **migrates** Excel/Word macros to **Era Script**. We do **not** run VBA.  
> Demo shows: open lab `.xlsm` → migrate → review TypeScript → **Run** CRUD in sandbox → optional shadow restore on export.

## Package

| Artifact | Path |
|----------|------|
| Lab workbook builder | `era_vba_extract::lab_xlsm::build_lab_xlsm` |
| CRUD sample | `../corpus/01_crud_loop.bas` |
| UDF sample | `../corpus/06_udf_mycost.bas` |
| FormIR | `../corpus/frmExport.frm` + `14_form_show.bas` |
| Studio SSOT | `ui/office-migration/web/` (Solo mirror: desktop `office-migration-web`) |
| CLI | `cargo run -p era-vba-migrate -- migrate-xlsm <file> -o out/` |
| Sandbox evidence | `cargo test -p era-script-sandbox --test phase_h1` |

## 10-minute script

1. Show honesty card.  
2. `migrate-xlsm` on lab file → open `studio-report.json` / `.ts`.  
3. Run sandbox test / FillColumn → cells A1:A10.  
4. MyCost UDF in calc (`script-udf`).  
5. Optional: export_xlsm with shadow blob — “macros preserved for Excel coexistence, not executed”.

## Checklist

- [ ] TE saw migrate output (not VBA run)
- [ ] CRUD sandbox PASS log attached
- [ ] RFQ language matches ADR-0032 table (Master Plan §9)
