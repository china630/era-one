//! Phase F — Form.Show → openModal + FormIR fixture.

use std::fs;
use std::path::PathBuf;

use era_migrate_emit::emit_module_with_prelude;
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;
use era_vba_form::parse_frm_file;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn form_show_emits_open_modal_golden() {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus/14_form_show.bas")).unwrap();
    let ast = parse_module("14_form_show", &src).unwrap();
    let out = lower_module_eom(&ast);
    let got = emit_module_with_prelude(&out.ir).typescript;
    let path = repo().join("testdata/vba/emit/14_form_show.eom.golden.ts");
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::write(&path, &got).unwrap();
    }
    let want = fs::read_to_string(&path).unwrap();
    assert_eq!(got, want);
    assert!(got.contains("openModal(\"frmExport\")"));
    assert!(out.coverage.pct() >= 90.0);
}

#[test]
fn formir_frm_fixture() {
    let ir = parse_frm_file(&repo().join("testdata/vba/corpus/frmExport.frm")).unwrap();
    assert_eq!(ir.name, "frmExport");
    assert_eq!(ir.title, "Export Options");
    assert!(ir.controls.iter().any(|c| c.id == "cmdOk"));
    let path = repo().join("testdata/vba/emit/frmExport.formir.golden.json");
    let entry = era_vba_form::bundle_entry(ir, Some("frmExport.frm".into()));
    let got = serde_json::to_string_pretty(&entry).unwrap() + "\n";
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::write(&path, &got).unwrap();
    }
    let want = fs::read_to_string(&path).unwrap();
    assert_eq!(got, want);
}
