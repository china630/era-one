//! ERA Office PDF pipeline — shared `PdfJob` IR and render backends (ADR-0029).
//!
//! v1 default: `rust_basic` (pure Rust via pdf-writer). Optional `chrome` for headless HTML→PDF later.

use anyhow::Result;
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
            pages: vec![PdfPage {
                lines,
                ..Default::default()
            }],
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
    // printpdf 0.7 тянет lopdf 0.31 (RUSTSEC-2026-0187, парсер с неограниченной
    // рекурсией). Экспорт только пишет PDF, поэтому берём pdf-writer и шрифты
    // Type1 без парсера.
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};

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

    let body_size = 11.0_f32;
    let title_size = 16.0_f32;
    let line_height_mm = 6.0_f32;
    let width_pt = mm_to_pt(page_size.width_mm);
    let height_pt = mm_to_pt(page_size.height_mm);

    let pages = if job.pages.is_empty() {
        vec![PdfPage::default()]
    } else {
        job.pages.clone()
    };

    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let font_id = Ref::new(3);
    let font_bold_id = Ref::new(4);
    let mut next_id = 5i32;
    let mut page_ids = Vec::with_capacity(pages.len());
    let mut contents = Vec::with_capacity(pages.len());

    for (page_idx, page) in pages.iter().enumerate() {
        let page_id = Ref::new(next_id);
        next_id += 1;
        let content_id = Ref::new(next_id);
        next_id += 1;
        page_ids.push(page_id);

        let mut y = page_size.height_mm - margins.top_mm;
        let x = margins.left_mm;
        let mut content = Content::new();
        content.begin_text();

        // Documents уже разбиты по строкам; заголовок файла не съедает тело первой страницы.
        if page_idx == 0 && !job.title.is_empty() && job.product != PdfProduct::Docs {
            show_line(&mut content, Name(b"F2"), title_size, x, y, &job.title);
            y -= line_height_mm * 2.0;
        }

        let page_no = page_idx + 1;
        let pages_total = pages.len();
        if let Some(ref hdr) = job.header {
            if !hdr.is_empty() {
                show_line(
                    &mut content,
                    Name(b"F1"),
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
            show_line(&mut content, Name(b"F1"), body_size, x, y, line);
            y -= line_height_mm;
        }

        let footer_y = margins.bottom_mm * 0.5;
        if let Some(ref ftr) = job.footer {
            if !ftr.is_empty() {
                show_line(
                    &mut content,
                    Name(b"F1"),
                    body_size,
                    x,
                    footer_y,
                    &resolve_page_tokens(ftr, page_no, pages_total),
                );
            } else if job.page_numbers {
                show_line(
                    &mut content,
                    Name(b"F1"),
                    body_size,
                    x,
                    footer_y,
                    &format!("{page_no}"),
                );
            }
        } else if job.page_numbers {
            show_line(
                &mut content,
                Name(b"F1"),
                body_size,
                x,
                footer_y,
                &format!("{page_no}"),
            );
        }
        content.end_text();
        contents.push((content_id, content.finish()));

        let mut page_writer = pdf.page(page_id);
        page_writer.media_box(Rect::new(0.0, 0.0, width_pt, height_pt));
        page_writer.parent(page_tree_id);
        page_writer.contents(content_id);
        let mut resources = page_writer.resources();
        let mut fonts = resources.fonts();
        fonts.pair(Name(b"F1"), font_id);
        fonts.pair(Name(b"F2"), font_bold_id);
        fonts.finish();
        resources.finish();
        page_writer.finish();
    }

    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id)
        .kids(page_ids)
        .count(pages.len() as i32);
    pdf.type1_font(font_id).base_font(Name(b"Helvetica"));
    pdf.type1_font(font_bold_id)
        .base_font(Name(b"Helvetica-Bold"));
    for (content_id, bytes) in contents {
        pdf.stream(content_id, &bytes);
    }
    Ok(pdf.finish())
}

fn mm_to_pt(mm: f32) -> f32 {
    mm * 72.0 / 25.4
}

/// Resolve `{page}` / `{pages}` tokens (PAPER-04a).
pub fn resolve_page_tokens(s: &str, page: usize, pages: usize) -> String {
    s.replace("{page}", &page.to_string())
        .replace("{pages}", &pages.to_string())
}

#[cfg(feature = "rust_basic")]
fn show_line(
    content: &mut pdf_writer::Content,
    font: pdf_writer::Name,
    size: f32,
    x_mm: f32,
    y_mm: f32,
    text: &str,
) {
    let ascii = text
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .collect::<String>();
    content.set_font(font, size);
    content.set_text_matrix([1.0, 0.0, 0.0, 1.0, mm_to_pt(x_mm), mm_to_pt(y_mm)]);
    content.show(pdf_writer::Str(ascii.as_bytes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_pdf_starts_with_magic_and_nonempty() {
        let job = PdfJob::single_page("Smoke Test", vec!["Line one".into(), "Line two".into()]);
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
