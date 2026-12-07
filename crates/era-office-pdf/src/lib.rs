//! ERA Office PDF pipeline — shared `PdfJob` IR and render backends (ADR-0029).
//!
//! v1 default: `rust_basic` (pure Rust via printpdf). Optional `chrome` for headless HTML→PDF later.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Source product for a PDF export job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PdfProduct {
    #[default]
    Docs,
    Tables,
    Pres,
}

/// Page size hint (A4 default).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PdfPageSize {
    pub width_mm: f32,
    pub height_mm: f32,
}

impl Default for PdfPageSize {
    fn default() -> Self {
        Self {
            width_mm: 210.0,
            height_mm: 297.0,
        }
    }
}

/// Margins in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PdfMargins {
    pub top_mm: f32,
    pub right_mm: f32,
    pub bottom_mm: f32,
    pub left_mm: f32,
}

impl Default for PdfMargins {
    fn default() -> Self {
        Self {
            top_mm: 20.0,
            right_mm: 20.0,
            bottom_mm: 20.0,
            left_mm: 20.0,
        }
    }
}

/// One logical page: plain text lines and/or optional HTML fragment (chrome backend).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PdfPage {
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html_fragment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<PdfPageSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<PdfMargins>,
}

/// Full export job consumed by render backends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PdfJob {
    pub product: PdfProduct,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub pages: Vec<PdfPage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    #[serde(default)]
    pub page_numbers: bool,
}

impl PdfJob {
    pub fn single_page(title: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            product: PdfProduct::Docs,
            title: title.into(),
            locale: String::new(),
            pages: vec![PdfPage { lines, ..Default::default() }],
            header: None,
            footer: None,
            page_numbers: false,
        }
    }
}

/// Render a `PdfJob` to PDF bytes using the active backend feature.
pub fn render_pdf(job: &PdfJob) -> Result<Vec<u8>> {
    #[cfg(feature = "rust_basic")]
    {
        return render_rust_basic(job);
    }
    #[cfg(all(not(feature = "rust_basic"), feature = "chrome"))]
    {
        anyhow::bail!("chrome PDF backend not implemented yet; enable `rust_basic`");
    }
    #[cfg(not(any(feature = "rust_basic", feature = "chrome")))]
    {
        anyhow::bail!("no PDF render backend enabled");
    }
}

#[cfg(feature = "rust_basic")]
fn render_rust_basic(job: &PdfJob) -> Result<Vec<u8>> {
    use printpdf::{BuiltinFont, Mm, PdfDocument};
    use std::io::BufWriter;

    let page_size = job
        .pages
        .first()
        .and_then(|p| p.page_size.clone())
        .unwrap_or_default();
    let margins = job
        .pages
        .first()
        .and_then(|p| p.margins.clone())
        .unwrap_or_default();

    let doc_title = if job.title.is_empty() {
        "ERA Document".to_string()
    } else {
        job.title.clone()
    };

    let (doc, mut current_page, mut layer) =
        PdfDocument::new(&doc_title, Mm(page_size.width_mm), Mm(page_size.height_mm), "Layer 1");
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .context("builtin font")?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .context("builtin bold font")?;

    let body_size = 11.0_f32;
    let title_size = 16.0_f32;
    let line_height_mm = 6.0_f32;

    let pages = if job.pages.is_empty() {
        vec![PdfPage::default()]
    } else {
        job.pages.clone()
    };

    for (page_idx, page) in pages.iter().enumerate() {
        if page_idx > 0 {
            let (page_ref, layer_ref) = doc.add_page(Mm(page_size.width_mm), Mm(page_size.height_mm), "Layer 1");
            current_page = page_ref;
            layer = layer_ref;
        }
        let mut y = page_size.height_mm - margins.top_mm;
        let x = margins.left_mm;
        let layer_ref = doc.get_page(current_page).get_layer(layer);

        // Documents уже разбиты по строкам; заголовок файла не съедает тело первой страницы.
        if page_idx == 0 && !job.title.is_empty() && job.product != PdfProduct::Docs {
            write_line(&layer_ref, &font_bold, title_size, x, y, &job.title);
            y -= line_height_mm * 2.0;
        }

        let page_no = page_idx + 1;
        let pages_total = pages.len();
        if let Some(ref hdr) = job.header {
            if !hdr.is_empty() {
                write_line(
                    &layer_ref,
                    &font,
                    body_size,
                    x,
                    y,
                    &resolve_page_tokens(hdr, page_no, pages_total),
                );
                y -= line_height_mm;
            }
        }

        for line in &page.lines {
            if y <= margins.bottom_mm {
                break;
            }
            write_line(&layer_ref, &font, body_size, x, y, line);
            y -= line_height_mm;
        }

        let footer_y = margins.bottom_mm * 0.5;
        if let Some(ref ftr) = job.footer {
            if !ftr.is_empty() {
                write_line(
                    &layer_ref,
                    &font,
                    body_size,
                    x,
                    footer_y,
                    &resolve_page_tokens(ftr, page_no, pages_total),
                );
            } else if job.page_numbers {
                write_line(
                    &layer_ref,
                    &font,
                    body_size,
                    x,
                    footer_y,
                    &format!("{page_no}"),
                );
            }
        } else if job.page_numbers {
            write_line(
                &layer_ref,
                &font,
                body_size,
                x,
                footer_y,
                &format!("{page_no}"),
            );
        }
    }

    let mut buf = Vec::new();
    doc.save(&mut BufWriter::new(&mut buf))
        .context("write PDF bytes")?;
    Ok(buf)
}

/// Resolve `{page}` / `{pages}` tokens (PAPER-04a).
pub fn resolve_page_tokens(s: &str, page: usize, pages: usize) -> String {
    s.replace("{page}", &page.to_string())
        .replace("{pages}", &pages.to_string())
}

#[cfg(feature = "rust_basic")]
fn write_line(
    layer: &printpdf::PdfLayerReference,
    font: &printpdf::IndirectFontRef,
    size: f32,
    x_mm: f32,
    y_mm: f32,
    text: &str,
) {
    use printpdf::Mm;
    let ascii = text
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .collect::<String>();
    layer.use_text(ascii, size, Mm(x_mm), Mm(y_mm), font);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_pdf_starts_with_magic_and_nonempty() {
        let job = PdfJob::single_page(
            "Smoke Test",
            vec!["Line one".into(), "Line two".into()],
        );
        let bytes = render_pdf(&job).expect("render");
        assert!(bytes.len() > 100, "pdf too small: {}", bytes.len());
        assert_eq!(&bytes[..4], b"%PDF", "missing PDF magic");
    }

    #[test]
    fn empty_job_still_valid_pdf() {
        let job = PdfJob {
            product: PdfProduct::Docs,
            title: String::new(),
            locale: String::new(),
            pages: vec![],
            header: None,
            footer: None,
            page_numbers: false,
        };
        let bytes = render_pdf(&job).expect("render empty");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[..4], b"%PDF");
    }

    #[test]
    fn multi_page_job() {
        let job = PdfJob {
            product: PdfProduct::Docs,
            title: "Multi".into(),
            locale: "en".into(),
            pages: vec![
                PdfPage {
                    lines: vec!["Page A".into()],
                    ..Default::default()
                },
                PdfPage {
                    lines: vec!["Page B".into()],
                    ..Default::default()
                },
            ],
            header: None,
            footer: None,
            page_numbers: true,
        };
        let bytes = render_pdf(&job).expect("render multi");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[..4], b"%PDF");
    }
}
