//! R03 — gov fixtures → PDF structural smoke.

use era_docs_core::convert::{export_pdf, import_docx};
use std::fs;
use std::path::PathBuf;

fn gov(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/gov/docx")
        .join(name)
}

#[test]
fn gov_order_simple_pdf() {
    let data = fs::read(gov("gov_order_simple.docx")).expect("fixture");
    let doc = import_docx(&data).expect("import");
    let pdf = export_pdf(&doc).expect("pdf");
    assert!(pdf.len() > 100);
    assert_eq!(&pdf[..4], b"%PDF");
}

#[test]
fn gov_order_header_pdf() {
    let data = fs::read(gov("gov_order_header.docx")).expect("fixture");
    let mut doc = import_docx(&data).expect("import");
    doc.header.text = "Hdr {page}/{pages}".into();
    doc.footer.page_numbers = true;
    let pdf = export_pdf(&doc).expect("pdf");
    assert!(pdf.len() > 100);
    assert_eq!(&pdf[..4], b"%PDF");
}
