//! PAPER-08 — gov pptx corpus smoke.

use era_pres_core::convert::import_pptx;
use std::fs;
use std::path::PathBuf;

fn gov_pptx(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/gov/pptx")
        .join(name)
}

#[test]
fn gov_status_deck_imports() {
    let data = fs::read(gov_pptx("gov_status_deck.pptx")).expect("fixture");
    let deck = import_pptx(&data).expect("import");
    assert!(deck.slides.len() >= 2, "expected >=2 slides");
}

#[test]
fn gov_status_objects_imports() {
    let data = fs::read(gov_pptx("gov_status_objects.pptx")).expect("fixture");
    let deck = import_pptx(&data).expect("import");
    assert!(deck.slides.len() >= 2);
}
