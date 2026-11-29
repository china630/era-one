//! PDF export — build `PdfJob` from `.erad` blocks and render (ADR-0029).

use anyhow::Result;
use era_office_pdf::{PdfJob, PdfMargins, PdfPage, PdfPageSize, PdfProduct, render_pdf};

use crate::model::{Block, BlockType, EradDocument};

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn block_plain_text(block: &Block) -> String {
    block.inlines.iter().map(|s| s.text.as_str()).collect()
}

fn table_lines(block: &Block) -> Vec<String> {
    if let Some(ref cells) = block.table_cells {
        if !cells.is_empty() {
            return cells
                .iter()
                .map(|row| row.join("\t"))
                .collect();
        }
    }
    let text = block_plain_text(block);
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string())
        .collect()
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

    let mut pages: Vec<PdfPage> = vec![PdfPage::default()];
    let mut current = 0usize;

    for block in &doc.blocks {
        match block.block_type {
            BlockType::PageBreak | BlockType::SectionBreak | BlockType::ColumnBreak => {
                pages.push(PdfPage::default());
                current = pages.len() - 1;
            }
            BlockType::Heading => {
                let level = block.heading_level.max(1).min(6);
                let text = block_plain_text(block);
                if !text.is_empty() {
                    pages[current].lines.push(format!("{} {}", "#".repeat(level as usize), text));
                }
            }
            BlockType::ListItem => {
                let text = block_plain_text(block);
                if !text.is_empty() {
                    let prefix = match block.list_type {
                        Some(crate::model::ListType::Ordered) => "1. ",
                        _ => "• ",
                    };
                    pages[current].lines.push(format!("{prefix}{text}"));
                }
            }
            BlockType::Table => {
                pages[current].lines.extend(table_lines(block));
            }
            BlockType::Image => {
                pages[current].lines.push("[image]".into());
            }
            BlockType::Toc => {
                pages[current].lines.push("[table of contents]".into());
            }
            BlockType::Bookmark | BlockType::Footnote | BlockType::Endnote => {
                let text = block_plain_text(block);
                if !text.is_empty() {
                    pages[current].lines.push(text);
                }
            }
            BlockType::TextBox => {
                let text = block_plain_text(block);
                if !text.is_empty() {
                    pages[current].lines.push(format!("[box] {text}"));
                }
            }
            BlockType::Paragraph => {
                let text = block_plain_text(block);
                if !text.is_empty() {
                    pages[current].lines.push(text);
                }
            }
        }
    }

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
    use crate::model::{Block, InlineSpan};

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
}
