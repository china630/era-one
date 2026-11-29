//! H3 — events binder + FormIR openModal host. ADR-0032.

use std::fs;
use std::path::PathBuf;

use era_om_map::lower_module_eom;
use era_script_sandbox::{fire_workbook_event, register_module, run_module, Sandbox};
use era_tables_core::EratSheet;
use era_vba_ast::parse_module;
use era_vba_form::parse_frm;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn events_binder_sheet_change_registers() {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus/07_event_change.bas")).unwrap();
    let ast = parse_module("07_event_change.bas", &src).unwrap();
    let ir = lower_module_eom(&ast).ir;
    let mut sb = Sandbox::new(EratSheet::empty());
    register_module(&mut sb, &ir).unwrap();
    assert!(
        sb.events.sheet_handler("__active__", "change").is_some(),
        "change handler must bind"
    );
}

#[test]
fn events_binder_workbook_open_runs() {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus/08_event_open.bas")).unwrap();
    let ast = parse_module("08_event_open.bas", &src).unwrap();
    let ir = lower_module_eom(&ast).ir;
    let mut sheet = EratSheet::empty();
    sheet.add_sheet("Data");
    let mut sb = Sandbox::new(sheet);
    let fired = fire_workbook_event(&mut sb, &ir, "open").unwrap();
    assert!(fired.is_some(), "workbook open handler should bind");
    let idx = sb.sheet.sheets.iter().position(|t| t.name == "Data").unwrap();
    sb.sheet.switch_sheet(idx);
    assert_eq!(sb.sheet.cells["A1"].value, "opened");
}

#[test]
fn form_show_open_modal_logs_schema() {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus/14_form_show.bas")).unwrap();
    let frm = fs::read_to_string(repo().join("testdata/vba/corpus/frmExport.frm")).unwrap();
    let form = parse_frm("frmExport", &frm).unwrap();
    let ast = parse_module("14_form_show.bas", &src).unwrap();
    let ir = lower_module_eom(&ast).ir;
    let entry = ir.procs[0].name.clone();
    let mut sb = Sandbox::new(EratSheet::empty()).with_form(form);
    run_module(&mut sb, &ir, &entry).unwrap();
    assert!(
        sb.modal_log.iter().any(|m| m.contains("frmExport")),
        "modal_log={:?}",
        sb.modal_log
    );
}
