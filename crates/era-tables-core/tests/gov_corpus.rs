//! PAPER-08 — gov xlsx corpus smoke.

use era_tables_core::convert::import_xlsx;
use std::fs;
use std::path::PathBuf;

fn gov_xlsx(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/gov/xlsx")
        .join(name)
}

#[test]
fn gov_estimate_basic_imports() {
    let data = fs::read(gov_xlsx("gov_estimate_basic.xlsx")).expect("fixture");
    let sheet = import_xlsx(&data).expect("import");
    assert!(!sheet.cells.is_empty() || !sheet.sheets.is_empty());
}

#[test]
fn gov_estimate_multisheet_imports() {
    let data = fs::read(gov_xlsx("gov_estimate_multisheet.xlsx")).expect("fixture");
    let sheet = import_xlsx(&data).expect("import");
    assert!(!sheet.sheets.is_empty());
}

#[test]
fn gov_budget_charts_imports() {
    let data = fs::read(gov_xlsx("gov_budget_charts.xlsx")).expect("fixture");
    let sheet = import_xlsx(&data).expect("import");
    assert!(!sheet.sheets.is_empty());
}
