use std::fs;
use std::path::{Path, PathBuf};

use era_vba_extract::lab_xlsm::build_lab_xlsm;
use era_vba_extract::{extract_bas_file, extract_bas_paths, extract_xlsm_bytes};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn corpus_dir() -> PathBuf {
    repo_root().join("testdata/vba/corpus")
}

#[test]
fn corpus_has_at_least_15_bas() {
    let mut n = 0;
    for e in fs::read_dir(corpus_dir()).unwrap() {
        let e = e.unwrap();
        if e.path().extension().and_then(|s| s.to_str()) == Some("bas") {
            n += 1;
        }
    }
    assert!(n >= 15, "expected ≥15 .bas fixtures, got {n}");
}

#[test]
fn extract_corpus_class_report() {
    let mut paths: Vec<PathBuf> = fs::read_dir(corpus_dir())
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("bas"))
        .collect();
    paths.sort();
    let bundle = extract_bas_paths(&paths).unwrap();
    assert_eq!(bundle.modules.len(), paths.len());
    let c = bundle.class_counts.expect("class_counts");
    assert!(c.loc_code > 0);
    assert!(c.host_interop >= 2, "win32 + createobject fixtures");
    assert!(c.office_api >= 5);
    assert!(c.event >= 2);
    // Print for A6 evidence (cargo test -- --nocapture)
    eprintln!(
        "Phase A corpus class_counts: loc_code={} pure={} office={} event={} host={} form={} ambig={} | host_interop_pct={:.1}% office_shaped_pct={:.1}%",
        c.loc_code,
        c.pure_lang,
        c.office_api,
        c.event,
        c.host_interop,
        c.form_ui,
        c.ambiguous,
        c.host_interop_pct(),
        c.office_shaped_pct()
    );
}

#[test]
fn extract_single_bas() {
    let p = corpus_dir().join("01_crud_loop.bas");
    let b = extract_bas_file(&p).unwrap();
    assert_eq!(b.modules.len(), 1);
    assert!(b.modules[0].source.contains("FillColumn"));
    assert!(b.class_counts.unwrap().office_api > 0);
}

#[test]
fn lab_xlsm_roundtrip_extract() {
    let crud = fs::read_to_string(corpus_dir().join("01_crud_loop.bas")).unwrap();
    let win32 = fs::read_to_string(corpus_dir().join("09_win32_declare.bas")).unwrap();
    let udf = fs::read_to_string(corpus_dir().join("06_udf_mycost.bas")).unwrap();
    let xlsm = build_lab_xlsm(
        &["Data", "Summary"],
        &[
            ("Module1", &crud),
            ("Win32Mod", &win32),
            ("UdfMod", &udf),
        ],
    )
    .unwrap();
    assert!(xlsm.len() > 100);

    let bundle = extract_xlsm_bytes(&xlsm, "lab://crud.xlsm").unwrap();
    assert!(bundle.workbook.has_vba_project);
    assert_eq!(bundle.workbook.vba_format, "era_lab");
    assert_eq!(bundle.workbook.sheets, vec!["Data", "Summary"]);
    assert!(
        bundle
            .workbook
            .udf_formula_hits
            .iter()
            .any(|h| h.eq_ignore_ascii_case("MyCost")),
        "udf hits: {:?}",
        bundle.workbook.udf_formula_hits
    );
    assert_eq!(bundle.modules.len(), 3);
    assert!(bundle.shadow_vba_blob_b64.is_some());
    let c = bundle.class_counts.unwrap();
    assert!(c.host_interop >= 1);

    // Golden: stable module names + format (not full source dump — sha varies with pack)
    let golden_path = repo_root().join("testdata/vba/extract/lab_crud.golden.json");
    let summary = serde_json::json!({
        "kind": bundle.source.kind,
        "vba_format": bundle.workbook.vba_format,
        "sheets": bundle.workbook.sheets,
        "module_names": bundle.modules.iter().map(|m| &m.name).collect::<Vec<_>>(),
        "udf_formula_hits": bundle.workbook.udf_formula_hits,
        "has_shadow": bundle.shadow_vba_blob_b64.is_some(),
        "host_interop": c.host_interop,
        "office_api": c.office_api,
    });
    let got = serde_json::to_string_pretty(&summary).unwrap() + "\n";
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::create_dir_all(golden_path.parent().unwrap()).unwrap();
        fs::write(&golden_path, &got).unwrap();
    }
    let want = fs::read_to_string(&golden_path).unwrap_or_else(|_| {
        panic!(
            "missing golden {}; set ERA_UPDATE_GOLDEN=1 to create",
            golden_path.display()
        )
    });
    assert_eq!(got, want, "golden mismatch; ERA_UPDATE_GOLDEN=1 to refresh");
}

#[test]
fn xlsm_without_vba_still_lists_sheets() {
    // Minimal zip without vbaProject.bin
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default();
        zip.start_file("xl/workbook.xml", opts).unwrap();
        zip.write_all(
            br#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Only" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    let b = extract_xlsm_bytes(&buf.into_inner(), "novba.xlsm").unwrap();
    assert!(!b.workbook.has_vba_project);
    assert_eq!(b.workbook.sheets, vec!["Only"]);
    assert!(b.modules.is_empty());
}

#[test]
fn golden_update_flag_documented() {
    // Ensures testdata path exists for humans
    assert!(Path::new(&corpus_dir()).join("README.md").is_file());
}
