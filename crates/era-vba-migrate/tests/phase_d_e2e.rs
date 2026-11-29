//! Phase D exit: lab `.xlsm` with UDF + button-like Sub → TS + linked manifest.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use era_migrate_emit::{emit_module_with_prelude, link_udf_hits, ManifestUdf};
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;
use era_vba_extract::extract_xlsm_bytes;
use era_vba_extract::lab_xlsm::build_lab_xlsm;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn e2e_lab_xlsm_udf_and_sub_migrated() {
    let crud = fs::read_to_string(repo().join("testdata/vba/corpus/01_crud_loop.bas")).unwrap();
    let udf = fs::read_to_string(repo().join("testdata/vba/corpus/06_udf_mycost.bas")).unwrap();
    let open = fs::read_to_string(repo().join("testdata/vba/corpus/08_event_open.bas")).unwrap();
    let xlsm = build_lab_xlsm(
        &["Data", "Summary"],
        &[
            ("Module1", &crud),
            ("UdfMod", &udf),
            ("ThisWorkbook", &open),
        ],
    )
    .unwrap();

    let bundle = extract_xlsm_bytes(&xlsm, "lab://phase_d.xlsm").unwrap();
    assert!(
        bundle
            .workbook
            .udf_formula_hits
            .iter()
            .any(|h| h.eq_ignore_ascii_case("MyCost"))
    );

    let mut ts_blob = String::new();
    let mut udfs = Vec::new();
    let mut events = 0usize;
    for m in &bundle.modules {
        let ast = parse_module(&m.name, &m.source).unwrap();
        let out = lower_module_eom(&ast);
        let emit = emit_module_with_prelude(&out.ir);
        ts_blob.push_str(&emit.typescript);
        for u in out.ir.udfs {
            udfs.push(ManifestUdf {
                excel_name: u.excel_name,
                export: u.export,
            });
        }
        events += out.ir.events.len();
    }

    assert!(
        ts_blob.contains("registerUdf(\"MyCost\""),
        "missing UDF register"
    );
    assert!(
        ts_blob.contains("async function FillColumn"),
        "missing button-like Sub"
    );
    assert!(ts_blob.contains("workbook.on(\"open\""), "missing open event");
    assert!(events >= 1);
    assert!(!udfs.is_empty());

    let links = link_udf_hits(&bundle.workbook.udf_formula_hits, &udfs);
    assert!(
        links.iter().any(|l| l.linked),
        "D4 formula hit not linked: {:?}",
        links
    );
}

#[test]
fn cli_migrate_xlsm_smoke() {
    let crud = fs::read_to_string(repo().join("testdata/vba/corpus/01_crud_loop.bas")).unwrap();
    let udf = fs::read_to_string(repo().join("testdata/vba/corpus/06_udf_mycost.bas")).unwrap();
    let xlsm = build_lab_xlsm(&["Data"], &[("Module1", &crud), ("UdfMod", &udf)]).unwrap();
    let dir = tempfile_dir();
    let xlsm_path = dir.join("demo.xlsm");
    let out_dir = dir.join("out");
    fs::write(&xlsm_path, &xlsm).unwrap();
    fs::create_dir_all(&out_dir).unwrap();

    let bin = env!("CARGO_BIN_EXE_era-vba-migrate");
    let status = Command::new(bin)
        .args([
            "migrate-xlsm",
            xlsm_path.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .expect("run migrate-xlsm");
    assert!(status.success());
    let man = fs::read_to_string(out_dir.join("era-migrate-manifest.json")).unwrap();
    assert!(man.contains("MyCost"));
    assert!(man.contains("\"linked\": true") || man.contains("\"linked\":true"));
    assert!(out_dir.join("Module1.ts").exists() || out_dir.join("UdfMod.ts").exists());
}

fn tempfile_dir() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "era-phase-d-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    fs::create_dir_all(&p).unwrap();
    p
}
