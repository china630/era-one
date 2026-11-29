//! H1 — sandbox runnable CRUD (M3r) + UDF MyCost → calc. ADR-0032.

use std::fs;
use std::path::PathBuf;

use era_om_map::lower_module_eom;
use era_script_sandbox::{register_module, run_module, Sandbox};
use era_tables_core::calc::recalc_with_udfs;
use era_tables_core::EratSheet;
use era_vba_ast::parse_module;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lower_bas(name: &str) -> era_vba_ast::EraIrModule {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(name)).unwrap();
    let ast = parse_module(name, &src).unwrap_or_else(|e| panic!("{name}: {e}"));
    lower_module_eom(&ast).ir
}

#[test]
fn m3r_crud_loop_fills_a1_a10() {
    let ir = lower_bas("01_crud_loop.bas");
    let mut sheet = EratSheet::empty();
    sheet.add_sheet("Data");
    let mut sb = Sandbox::new(sheet);
    run_module(&mut sb, &ir, "FillColumn").unwrap();
    let data_idx = sb
        .sheet
        .sheets
        .iter()
        .position(|t| t.name == "Data")
        .unwrap();
    sb.sheet.switch_sheet(data_idx);
    for i in 1..=10 {
        let addr = format!("A{i}");
        assert_eq!(sb.sheet.cells[&addr].value, i.to_string(), "cell {addr}");
    }
}

#[test]
fn m3r_nested_matrix() {
    let ir = lower_bas("13_nested_loops.bas");
    let mut sheet = EratSheet::empty();
    sheet.add_sheet("Data");
    let mut sb = Sandbox::new(sheet);
    run_module(&mut sb, &ir, "MatrixFill").unwrap();
    let idx = sb.sheet.sheets.iter().position(|t| t.name == "Data").unwrap();
    sb.sheet.switch_sheet(idx);
    assert_eq!(sb.sheet.cells["A1"].value, "1");
    assert_eq!(sb.sheet.cells["B2"].value, "4");
    assert_eq!(sb.sheet.cells["E5"].value, "25");
}

#[test]
fn m3r_activesheet_clear() {
    let ir = lower_bas("11_activesheet.bas");
    let mut sheet = EratSheet::empty();
    sheet.set_cell("A1", "x", "");
    sheet.set_cell("B5", "y", "");
    let mut sb = Sandbox::new(sheet);
    run_module(&mut sb, &ir, "ClearActive").unwrap();
    assert_eq!(
        sb.sheet.cells.get("A1").map(|c| c.value.as_str()).unwrap_or(""),
        ""
    );
    assert_eq!(
        sb.sheet.cells.get("B5").map(|c| c.value.as_str()).unwrap_or(""),
        ""
    );
}

#[test]
fn m3r_crud_fixture_pass_rate() {
    let fixtures = [
        ("01_crud_loop.bas", "FillColumn"),
        ("11_activesheet.bas", "ClearActive"),
        ("13_nested_loops.bas", "MatrixFill"),
        ("05_msgbox.bas", "NotifyDone"),
    ];
    let mut ok = 0;
    for (bas, entry) in fixtures {
        let ir = lower_bas(bas);
        let mut sheet = EratSheet::empty();
        sheet.add_sheet("Data");
        let mut sb = Sandbox::new(sheet);
        match run_module(&mut sb, &ir, entry) {
            Ok(_) => {
                ok += 1;
                eprintln!("M3r PASS {bas}");
            }
            Err(e) => eprintln!("M3r FAIL {bas}: {e}"),
        }
    }
    assert!(
        ok * 100 / fixtures.len() >= 90,
        "M3r: ≥90% runnable, got {ok}/{}",
        fixtures.len()
    );
}

#[test]
fn h1_udf_mycost_calc_e2e() {
    let ir = lower_bas("06_udf_mycost.bas");
    let mut sb = Sandbox::new(EratSheet::empty());
    register_module(&mut sb, &ir).unwrap();
    assert!(sb.udfs.contains("MyCost"), "MyCost registered");
    let mut sheet = EratSheet::empty();
    sheet.set_cell("A1", "10", "");
    sheet.set_cell("B1", "", "=MyCost(A1)");
    recalc_with_udfs(&mut sheet, &sb.udfs);
    assert_eq!(sheet.cells["B1"].value, "12");
}
