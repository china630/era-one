//! PAPER-08 — gov docx corpus smoke.

use era_docs_core::convert::import_docx;
use std::fs;
use std::path::PathBuf;

fn gov_docx(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/gov/docx")
        .join(name)
}

#[test]
fn gov_order_simple_imports() {
    let data = fs::read(gov_docx("gov_order_simple.docx")).expect("fixture");
    let doc = import_docx(&data).expect("import");
    assert!(
        !doc.blocks.is_empty(),
        "expected blocks from gov_order_simple"
    );
}

#[test]
fn gov_order_header_imports() {
    let data = fs::read(gov_docx("gov_order_header.docx")).expect("fixture");
    let doc = import_docx(&data).expect("import");
    assert!(!doc.blocks.is_empty());
}

#[test]
fn gov_act_bilingual_imports() {
    let data = fs::read(gov_docx("gov_act_bilingual.docx")).expect("fixture");
    let doc = import_docx(&data).expect("import");
    assert!(!doc.blocks.is_empty());
}
