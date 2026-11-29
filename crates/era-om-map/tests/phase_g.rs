//! Phase G — Word Docs EOM + FormIR map + goldens.

use std::fs;
use std::path::PathBuf;

use era_migrate_emit::emit_module_with_prelude;
use era_om_map::{load_word_v1, lower_module_eom};
use era_vba_ast::parse_module;
use era_vba_extract::extract_docm_bytes;
use era_vba_extract::lab_docm::build_lab_docm;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn transpile(name: &str) -> String {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(name)).unwrap();
    let ast = parse_module(name, &src).unwrap_or_else(|e| panic!("{name}: {e}"));
    let out = lower_module_eom(&ast);
    emit_module_with_prelude(&out.ir).typescript
}

fn assert_golden(bas: &str, golden: &str) {
    let got = transpile(bas);
    let path = repo().join("testdata/vba/emit").join(golden);
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::write(&path, &got).unwrap();
    }
    let want = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
    assert_eq!(got, want, "golden {golden}");
}

#[test]
fn word_map_loads() {
    let m = load_word_v1();
    assert_eq!(m.product, "word");
}

#[test]
fn golden_word_insert() {
    assert_golden("20_word_insert.bas", "20_word_insert.eom.golden.ts");
}

#[test]
fn golden_word_selection() {
    assert_golden("21_word_selection.bas", "21_word_selection.eom.golden.ts");
}

#[test]
fn golden_word_doc_open() {
    assert_golden("22_word_doc_open.bas", "22_word_doc_open.eom.golden.ts");
}

#[test]
fn word_insert_emit_surface() {
    let ts = transpile("20_word_insert.bas");
    assert!(ts.contains("import { doc }"));
    assert!(ts.contains("doc.content.insertAfter"));
}

#[test]
fn word_selection_set_text() {
    let ts = transpile("21_word_selection.bas");
    assert!(ts.contains("doc.selection.setText"));
}

#[test]
fn word_document_open_binds() {
    let ts = transpile("22_word_doc_open.bas");
    assert!(ts.contains("doc.on(\"open\""));
    assert!(ts.contains("doc.range(0, 0).insertAfter"));
}

#[test]
fn lab_docm_extract_and_migrate() {
    let insert = fs::read_to_string(repo().join("testdata/vba/corpus/20_word_insert.bas")).unwrap();
    let open = fs::read_to_string(repo().join("testdata/vba/corpus/22_word_doc_open.bas")).unwrap();
    let docm = build_lab_docm(&[("Module1", &insert), ("ThisDocument", &open)]).unwrap();
    let bundle = extract_docm_bytes(&docm, "lab://phase_g.docm").unwrap();
    assert_eq!(bundle.source.kind, "docm");
    assert!(bundle.shadow_vba_blob_b64.is_some());
    assert_eq!(bundle.workbook.vba_format, "era_lab");
    assert!(bundle.modules.iter().any(|m| m.name == "Module1"));

    let mut any_doc = false;
    for m in &bundle.modules {
        let ast = parse_module(&m.name, &m.source).unwrap();
        let out = lower_module_eom(&ast);
        let ts = emit_module_with_prelude(&out.ir).typescript;
        if ts.contains("doc.") {
            any_doc = true;
        }
    }
    assert!(any_doc, "expected Word EOM emit from lab docm");
}
