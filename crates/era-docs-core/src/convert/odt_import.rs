//! Wave F: lite ODT import (paragraphs, headings, tables, lists).

use std::io::{Cursor, Read};

use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::model::{Block, BlockType, EradDocument, InlineSpan, ListType, TextAlign};

/// Import a minimal ODT (content.xml: p/h/list/table).
pub fn import_odt(data: &[u8]) -> Result<EradDocument> {
    let cursor = Cursor::new(data);
    let mut archive = ZipArchive::new(cursor).context("open odt zip")?;
    let mut xml = String::new();
    archive
        .by_name("content.xml")
        .context("content.xml missing")?
        .read_to_string(&mut xml)?;
    parse_content_xml(&xml)
}

/// True when zip contains ODF text mimetype.
pub fn looks_like_odt(data: &[u8]) -> bool {
    let Ok(mut archive) = ZipArchive::new(Cursor::new(data)) else {
        return false;
    };
    let Ok(mut f) = archive.by_name("mimetype") else {
        return false;
    };
    let mut s = String::new();
    if f.read_to_string(&mut s).is_err() {
        return false;
    }
    s.contains("opendocument.text")
}

fn local_name(name: &[u8]) -> Vec<u8> {
    name.rsplit(|b| *b == b':').next().unwrap_or(name).to_vec()
}

fn blank_para() -> Block {
    Block {
        id: uuid::Uuid::new_v4().to_string(),
        block_type: BlockType::Paragraph,
        heading_level: 0,
        list_type: None,
        align: TextAlign::Left,
        line_spacing: None,
        indent_mm: None,
        space_before_pt: None,
        space_after_pt: None,
        list_level: 0,
        list_marker: None,
        list_restart: false,
        style_name: None,
        image_url: None,
        bookmark_name: None,
        lang: None,
        box_width_pct: None,
        image_wrap: None,
        image_width_pct: None,
        table_cells: None,
        border_css: None,
        shading: None,
        letter_spacing: None,
        text_effect: None,
        tab_stops_mm: None,
        table_spans: None,
        table_col_widths: None,
        inlines: Vec::new(),
    }
}

fn push_text(block: &mut Block, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = block.inlines.last_mut() {
        if !last.bold && !last.italic && !last.underline && !last.strike {
            last.text.push_str(text);
            return;
        }
    }
    block.inlines.push(InlineSpan::plain(text));
}

fn parse_content_xml(xml: &str) -> Result<EradDocument> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut doc = EradDocument::empty();
    doc.blocks.clear();

    let mut buf = Vec::new();
    let mut in_body = false;
    let mut in_p = false;
    let mut in_h = false;
    let mut in_span = false;
    let mut span_bold = false;
    let mut current: Option<Block> = None;
    let mut in_list = false;
    let mut list_ordered = false;
    let mut in_table = false;
    let mut tbl_rows: Vec<Vec<String>> = Vec::new();
    let mut tbl_row: Vec<String> = Vec::new();
    let mut tc_text = String::new();
    let mut in_tc = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = local_name(e.name().as_ref());
                if name == b"body" || name == b"text" {
                    // office:text often nested under office:body
                    if name == b"text" || name == b"body" {
                        in_body = true;
                    }
                }
                if !in_body {
                    continue;
                }
                if name == b"table" {
                    in_table = true;
                    tbl_rows.clear();
                } else if in_table && name == b"table-row" {
                    tbl_row.clear();
                } else if in_table && name == b"table-cell" {
                    in_tc = true;
                    tc_text.clear();
                } else if name == b"list" {
                    in_list = true;
                    list_ordered = false;
                    for attr in e.attributes().flatten() {
                        let key = local_name(attr.key.as_ref());
                        if key == b"style-name" {
                            let v = String::from_utf8_lossy(&attr.value);
                            if v.to_ascii_lowercase().contains("number")
                                || v.to_ascii_lowercase().contains("ordered")
                            {
                                list_ordered = true;
                            }
                        }
                    }
                } else if name == b"h" {
                    in_h = true;
                    let mut heading_level: u32 = 1;
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"outline-level" {
                            heading_level = String::from_utf8_lossy(&attr.value)
                                .parse()
                                .unwrap_or(1)
                                .clamp(1, 6);
                        }
                    }
                    let mut b = blank_para();
                    b.block_type = BlockType::Heading;
                    b.heading_level = heading_level;
                    current = Some(b);
                } else if name == b"p" && !in_table {
                    in_p = true;
                    let mut b = blank_para();
                    if in_list {
                        b.block_type = BlockType::ListItem;
                        b.list_type = Some(if list_ordered {
                            ListType::Ordered
                        } else {
                            ListType::Bullet
                        });
                    }
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"style-name" {
                            let v = String::from_utf8_lossy(&attr.value);
                            if v.contains("Footnote") {
                                b.block_type = BlockType::Footnote;
                            } else if v.contains("Endnote") {
                                b.block_type = BlockType::Endnote;
                            } else if v.contains("Section") {
                                // leave as para with marker text
                            }
                            b.style_name = Some(v.into_owned());
                        }
                    }
                    current = Some(b);
                } else if name == b"span" {
                    in_span = true;
                    span_bold = false;
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"style-name" {
                            let v = String::from_utf8_lossy(&attr.value);
                            if v.contains("Strong") || v.contains("bold") || v.contains("Emphasis")
                            {
                                span_bold = true;
                            }
                        }
                    }
                } else if name == b"s" {
                    // odt space
                    if in_tc {
                        tc_text.push(' ');
                    } else if let Some(block) = current.as_mut() {
                        push_text(block, " ");
                    }
                } else if name == b"line-break" || name == b"soft-page-break" {
                    if name == b"soft-page-break" && !in_table {
                        let mut b = blank_para();
                        b.block_type = BlockType::PageBreak;
                        doc.blocks.push(b);
                    } else if in_tc {
                        tc_text.push('\n');
                    } else if let Some(block) = current.as_mut() {
                        push_text(block, "\n");
                    }
                }
            }
            Ok(Event::Text(t)) => {
                let text = t.decode().unwrap_or_default().into_owned();
                if in_tc {
                    tc_text.push_str(&text);
                } else if let Some(block) = current.as_mut() {
                    if in_span && span_bold {
                        block.inlines.push(InlineSpan {
                            text,
                            bold: true,
                            italic: false,
                            underline: false,
                            strike: false,
                            link_url: None,
                            font_family: None,
                            font_size_pt: None,
                            color: None,
                            highlight: None,
                            superscript: false,
                            subscript: false,
                        });
                    } else {
                        push_text(block, &text);
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = local_name(e.name().as_ref());
                if name == b"span" {
                    in_span = false;
                    span_bold = false;
                } else if name == b"table-cell" && in_tc {
                    tbl_row.push(tc_text.clone());
                    tc_text.clear();
                    in_tc = false;
                } else if name == b"table-row" && in_table {
                    if !tbl_row.is_empty() {
                        tbl_rows.push(std::mem::take(&mut tbl_row));
                    }
                } else if name == b"table" && in_table {
                    let mut block = blank_para();
                    block.block_type = BlockType::Table;
                    let tsv = tbl_rows
                        .iter()
                        .map(|r| r.join("\t"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    block.table_cells = Some(tbl_rows.clone());
                    block.inlines = vec![InlineSpan::plain(tsv)];
                    doc.blocks.push(block);
                    tbl_rows.clear();
                    in_table = false;
                } else if name == b"list" {
                    in_list = false;
                } else if (name == b"p" && in_p) || (name == b"h" && in_h) {
                    if let Some(mut block) = current.take() {
                        if block.inlines.is_empty() {
                            block.inlines.push(InlineSpan::plain(""));
                        }
                        // Detect section/column markers from export
                        let plain: String = block.inlines.iter().map(|s| s.text.as_str()).collect();
                        if plain.contains("Section break") {
                            block.block_type = BlockType::SectionBreak;
                            block.inlines.clear();
                        } else if plain.contains("Column break") {
                            block.block_type = BlockType::ColumnBreak;
                            block.inlines.clear();
                        }
                        doc.blocks.push(block);
                    }
                    in_p = false;
                    in_h = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.into()),
            _ => {}
        }
        buf.clear();
    }

    if doc.blocks.is_empty() {
        let mut b = blank_para();
        b.inlines = vec![InlineSpan::plain("")];
        doc.blocks.push(b);
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert::odt_export::export_odt;

    #[test]
    fn import_odt_roundtrip_smoke() {
        let mut doc = EradDocument::empty();
        doc.blocks = vec![
            {
                let mut h = blank_para();
                h.block_type = BlockType::Heading;
                h.heading_level = 1;
                h.inlines = vec![InlineSpan::plain("Title")];
                h
            },
            {
                let mut p = blank_para();
                p.inlines = vec![InlineSpan::plain("Hello ODT")];
                p
            },
            {
                let mut t = blank_para();
                t.block_type = BlockType::Table;
                t.table_cells = Some(vec![vec!["A".into(), "B".into()]]);
                t.inlines = vec![InlineSpan::plain("A\tB")];
                t
            },
        ];
        let bytes = export_odt(&doc).expect("export");
        assert!(looks_like_odt(&bytes));
        let back = import_odt(&bytes).expect("import");
        assert!(back.plain_text().contains("Title"));
        assert!(back.plain_text().contains("Hello ODT"));
        assert!(back.blocks.iter().any(|b| b.block_type == BlockType::Table));
    }
}
