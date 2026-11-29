//! Tables → PDF (ADR-0029 / R03). Used-range grid as text lines; charts honesty skip.

use anyhow::Result;
use era_office_pdf::{PdfJob, PdfMargins, PdfPage, PdfPageSize, PdfProduct, render_pdf};

use crate::model::EratSheet;

/// Export active sheet used cells as TSV-like lines.
pub fn sheet_to_pdf_job(sheet: &EratSheet) -> PdfJob {
    let mut addrs: Vec<&String> = sheet.cells.keys().collect();
    addrs.sort();
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Sheet: {}", sheet.name));
    if !sheet.sheets.is_empty() {
        let tab = &sheet.sheets[sheet.active_sheet.min(sheet.sheets.len() - 1)];
        if !tab.charts.is_empty() {
            lines.push(format!(
                "[charts: {} skipped in PDF — SVG/embed honesty; see on-screen charts]",
                tab.charts.len()
            ));
        }
    }
    for addr in addrs {
        if let Some(c) = sheet.cells.get(addr) {
            let v = if !c.formula.is_empty() {
                format!("{} (={})", c.value, c.formula.trim_start_matches('='))
            } else {
                c.value.clone()
            };
            if !v.is_empty() {
                lines.push(format!("{addr}\t{v}"));
            }
        }
    }
    if lines.len() <= 1 {
        lines.push("(empty range)".into());
    }
    let landscape = false;
    let page_size = if landscape {
        PdfPageSize {
            width_mm: 297.0,
            height_mm: 210.0,
        }
    } else {
        PdfPageSize::default()
    };
    PdfJob {
        product: PdfProduct::Tables,
        title: sheet.name.clone(),
        locale: String::new(),
        pages: vec![PdfPage {
            lines,
            page_size: Some(page_size),
            margins: Some(PdfMargins::default()),
            ..Default::default()
        }],
        header: None,
        footer: Some("{page} / {pages}".into()),
        page_numbers: true,
    }
}

pub fn export_pdf(sheet: &EratSheet) -> Result<Vec<u8>> {
    render_pdf(&sheet_to_pdf_job(sheet))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Cell, EratSheet};

    #[test]
    fn export_pdf_magic() {
        let mut sheet = EratSheet::empty();
        sheet.name = "Budget".into();
        sheet.cells.insert(
            "A1".into(),
            Cell {
                value: "100".into(),
                formula: String::new(),
                format: String::new(),
                bold: false,
                align: String::new(),
                wrap: false,
                border: false,
                border_sides: String::new(),
                note: String::new(),
            },
        );
        let bytes = export_pdf(&sheet).unwrap();
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[..4], b"%PDF");
    }
}
