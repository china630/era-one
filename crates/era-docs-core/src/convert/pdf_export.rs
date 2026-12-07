//! PDF export — build `PdfJob` from `.erad` blocks and render (ADR-0029).

use anyhow::Result;
use era_office_pdf::{PdfJob, PdfMargins, PdfPage, PdfPageSize, PdfProduct, render_pdf};

use crate::layout::{paginate_document, spec_for_page};
use crate::model::EradDocument;

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Map document blocks to simplified print pages (plain text lines).
pub fn doc_to_pdf_job(doc: &EradDocument) -> PdfJob {
    let title = doc
        .meta
        .as_ref()
        .map(|m| m.title.clone())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            if doc.drive_object_id.is_empty() {
                "ERA Document".into()
            } else {
                doc.drive_object_id.clone()
            }
        });

    let header_on = !doc.header.text.is_empty();
    let spec = spec_for_page(
        &doc.page.size,
        &doc.page.orientation,
        doc.page.margins_mm,
        header_on,
    );
    let mut pages: Vec<PdfPage> = paginate_document(doc, &spec)
        .into_iter()
        .map(|page| PdfPage {
            lines: page.lines.into_iter().map(|line| line.text).collect(),
            ..PdfPage::default()
        })
        .collect();

    // Attach semantic HTML fragment per page for chrome backend / future fidelity (R03).
    for page in &mut pages {
        if page.html_fragment.is_none() && !page.lines.is_empty() {
            let body = page
                .lines
                .iter()
                .map(|l| {
                    if l.starts_with('#') {
                        format!("<h2>{}</h2>", html_esc(l.trim_start_matches('#').trim()))
                    } else {
                        format!("<p>{}</p>", html_esc(l))
                    }
                })
                .collect::<String>();
            page.html_fragment = Some(format!("<article>{body}</article>"));
        }
    }

    pages.retain(|p| !p.lines.is_empty());
    if pages.is_empty() {
        pages.push(PdfPage {
            lines: vec!["".into()],
            ..Default::default()
        });
    }

    // R04b: apply section orientation/margins to pages (1:1 with section index when present).
    let base_mm = doc.page.margins_mm as f32;
    for (i, page) in pages.iter_mut().enumerate() {
        let sec = doc.sections.get(i);
        let orient = sec
            .and_then(|s| s.orientation.as_deref())
            .unwrap_or(doc.page.orientation.as_str());
        let margins = sec
            .and_then(|s| s.margins_mm)
            .unwrap_or(doc.page.margins_mm) as f32;
        let landscape = orient.eq_ignore_ascii_case("landscape");
        page.page_size = Some(if landscape {
            PdfPageSize {
                width_mm: 297.0,
                height_mm: 210.0,
            }
        } else {
            PdfPageSize::default()
        });
        page.margins = Some(PdfMargins {
            top_mm: margins.max(base_mm * 0.5),
            right_mm: margins,
            bottom_mm: margins,
            left_mm: margins,
        });
    }

    let header = if doc.header.text.is_empty() {
        None
    } else {
        Some(doc.header.text.clone())
    };
    let footer = if doc.footer.text.is_empty() {
        None
    } else {
        Some(doc.footer.text.clone())
    };

    PdfJob {
        product: PdfProduct::Docs,
        title,
        locale: doc
            .blocks
            .iter()
            .find_map(|b| b.lang.clone())
            .unwrap_or_default(),
        pages,
        header,
        footer,
        page_numbers: doc.footer.page_numbers,
    }
}

/// Export `.erad` document to PDF bytes (rust_basic backend).
pub fn export_pdf(doc: &EradDocument) -> Result<Vec<u8>> {
    let job = doc_to_pdf_job(doc);
    render_pdf(&job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, BlockType, InlineSpan};

    #[test]
    fn export_pdf_magic_and_size() {
        let mut doc = EradDocument::empty();
        doc.blocks = vec![
            Block::paragraph("p1", "Hello PDF"),
            Block::paragraph("p2", "Second line"),
        ];
        let bytes = export_pdf(&doc).expect("export");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[..4], b"%PDF");
    }

    #[test]
    fn page_break_splits_pages() {
        let mut doc = EradDocument::empty();
        doc.blocks = vec![
            Block::paragraph("p1", "Page one"),
            Block {
                id: "pb".into(),
                block_type: BlockType::PageBreak,
                inlines: vec![],
                ..Block::paragraph("", "")
            },
            Block::paragraph("p2", "Page two"),
        ];
        let job = doc_to_pdf_job(&doc);
        assert_eq!(job.pages.len(), 2);
        let bytes = export_pdf(&doc).expect("export");
        assert_eq!(&bytes[..4], b"%PDF");
    }

    #[test]
    fn heading_and_list_in_job() {
        let mut doc = EradDocument::empty();
        doc.blocks = vec![
            Block {
                id: "h1".into(),
                block_type: BlockType::Heading,
                heading_level: 1,
                inlines: vec![InlineSpan::plain("Title")],
                ..Block::paragraph("", "")
            },
            Block {
                id: "li".into(),
                block_type: BlockType::ListItem,
                list_type: Some(crate::model::ListType::Bullet),
                inlines: vec![InlineSpan::plain("Item")],
                ..Block::paragraph("", "")
            },
        ];
        let job = doc_to_pdf_job(&doc);
        assert!(job.pages[0].lines.iter().any(|l| l.contains("Title")));
        assert!(job.pages[0].lines.iter().any(|l| l.contains("Item")));
    }

    #[test]
    fn long_paragraph_follows_pdf_line_grid() {
        let mut doc = EradDocument::empty();
        doc.page.size = "a4".into();
        doc.page.orientation = "portrait".into();
        doc.page.margins_mm = 20;
        doc.header.text.clear();
        doc.blocks = vec![Block::paragraph("p", "a".repeat(87 * 50))];
        let job = doc_to_pdf_job(&doc);
        assert!(job.pages.len() >= 2, "pages {}", job.pages.len());
        assert_eq!(job.pages[0].lines.len(), 42);
        assert_eq!(job.pages[0].lines[0].len(), 87);
    }
}
