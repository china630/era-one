//! Phase D — events + UDF emit goldens + M1 event resolve.

use std::fs;
use std::path::PathBuf;

use era_migrate_emit::{emit_module_with_prelude, link_udf_hits, manifest_from_ir, ManifestUdf};
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn transpile(name: &str) -> (String, era_om_map::LowerOutput) {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(name)).unwrap();
    let ast = parse_module(name, &src).unwrap_or_else(|e| panic!("{name}: {e}"));
    let out = lower_module_eom(&ast);
    let emit = emit_module_with_prelude(&out.ir);
    (emit.typescript, out)
}

fn assert_golden(bas: &str, golden: &str) {
    let (got, _) = transpile(bas);
    let path = repo().join("testdata/vba/emit").join(golden);
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &got).unwrap();
    }
    let want = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
    assert_eq!(got, want, "golden {golden}");
}

#[test]
fn golden_udf_mycost() {
    assert_golden("06_udf_mycost.bas", "06_udf_mycost.eom.golden.ts");
}

#[test]
fn golden_event_change() {
    assert_golden("07_event_change.bas", "07_event_change.eom.golden.ts");
}

#[test]
fn golden_event_open() {
    assert_golden("08_event_open.bas", "08_event_open.eom.golden.ts");
}

#[test]
fn udf_emits_register() {
    let (ts, out) = transpile("06_udf_mycost.bas");
    assert_eq!(out.ir.udfs.len(), 1);
    assert!(ts.contains("registerUdf(\"MyCost\""));
    assert!(ts.contains("function MyCost"));
    assert!(out.coverage.pct() >= 90.0);
}

#[test]
fn event_change_binds_sheet_on() {
    let (ts, out) = transpile("07_event_change.bas");
    assert_eq!(out.ir.events.len(), 1);
    assert_eq!(out.ir.events[0].event, "change");
    assert!(ts.contains(".on(\"change\""));
    assert!(ts.contains("e.range.column"));
    assert!(ts.contains("e.range.offset"));
    assert!(ts.contains("new Date()"));
    assert!(
        out.coverage.pct() >= 90.0,
        "event change coverage {}",
        out.coverage.pct()
    );
}

#[test]
fn event_open_binds_workbook_on() {
    let (ts, out) = transpile("08_event_open.bas");
    assert_eq!(out.ir.events.len(), 1);
    assert_eq!(out.ir.events[0].source, "workbook");
    assert!(ts.contains("workbook.on(\"open\""));
    assert!(out.coverage.pct() >= 90.0);
}

#[test]
fn d4_formula_hit_links_udf() {
    let (_, out) = transpile("06_udf_mycost.bas");
    let man = manifest_from_ir(
        "UdfMod",
        &out.ir,
        out.coverage.pct(),
        out.coverage.loc_total,
        out.coverage.loc_resolved,
        &["MyCost".into()],
    );
    assert!(man.udf_formula_links.iter().any(|l| l.linked));
    let links = link_udf_hits(
        &["mycost".into(), "UnknownFn".into()],
        &[ManifestUdf {
            excel_name: "MyCost".into(),
            export: "MyCost".into(),
        }],
    );
    assert!(links[0].linked);
    assert!(!links[1].linked);
}
