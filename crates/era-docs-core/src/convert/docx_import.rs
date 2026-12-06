use std::io::{Cursor, Read};

use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::model::{Block, BlockType, EradDocument, InlineSpan, ListType, TableSpan, TextAlign};

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Import a minimal docx (paragraphs, headings, bold/italic, lists).
pub fn import_docx(data: &[u8]) -> Result<EradDocument> {
    let cursor = Cursor::new(data);
    let mut archive = ZipArchive::new(cursor).context("open docx zip")?;
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .context("word/document.xml missing")?
        .read_to_string(&mut xml)?;
    parse_document_xml(&xml)
}

fn local_name(name: &[u8]) -> Vec<u8> {
    name.rsplit(|b| *b == b':').next().unwrap_or(name).to_vec()
}

/// Resolve `&…;` from quick-xml 0.41 `Event::GeneralRef` (entities no longer
/// arrive inside `Event::Text`).
fn resolve_general_ref(name: &str) -> String {
    if let Some(c) = quick_xml::events::BytesRef::new(name)
        .resolve_char_ref()
        .ok()
        .flatten()
    {
        return c.to_string();
    }
    match name {
        "amp" => "&".into(),
        "lt" => "<".into(),
        "gt" => ">".into(),
        "quot" => "\"".into(),
        "apos" => "'".into(),
        _ => String::new(),
    }
}

fn push_run_text(
    block: &mut Block,
    text: String,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    font_family: Option<String>,
    font_size_pt: Option<u32>,
) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = block.inlines.last_mut() {
        if last.bold == bold
            && last.italic == italic
            && last.underline == underline
            && last.strike == strike
            && last.link_url.is_none()
            && last.font_family == font_family
            && last.font_size_pt == font_size_pt
            && last.color.is_none()
            && last.highlight.is_none()
            && !last.superscript
            && !last.subscript
        {
            last.text.push_str(&text);
            return;
        }
    }
    block.inlines.push(InlineSpan {
        text,
        bold,
        italic,
        underline,
        strike,
        link_url: None,
        font_family,
        font_size_pt,
        color: None,
        highlight: None,
        superscript: false,
        subscript: false,
    });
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

fn parse_document_xml(xml: &str) -> Result<EradDocument> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut doc = EradDocument::empty();
    doc.blocks.clear();
    doc.legacy_features_dropped = false;

    let mut buf = Vec::new();
    let mut in_body = false;
    let mut in_p = false;
    let mut in_r = false;
    let mut in_t = false;
    let mut bold = false;
    let mut italic = false;
    let mut underline = false;
    let mut strike = false;
    let mut font_family: Option<String> = None;
    let mut font_size_pt: Option<u32> = None;
    let mut current_block: Option<Block> = None;
    let mut p_style: Option<String> = None;
    let mut list_type: Option<ListType> = None;
    let mut list_level: u32 = 0;

    // Wave F: table import
    let mut in_tbl = false;
    let mut in_tc = false;
    let mut tbl_rows: Vec<Vec<String>> = Vec::new();
    let mut tbl_row: Vec<String> = Vec::new();
    let mut tc_text = String::new();
    let mut tbl_spans: Vec<TableSpan> = Vec::new();
    let mut pending_colspan: u32 = 1;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = local_name(e.name().as_ref());
                if name == b"body" {
                    in_body = true;
                } else if in_body && name == b"tbl" {
                    in_tbl = true;
                    tbl_rows.clear();
                    tbl_spans.clear();
                    // Do not set legacy_features_dropped for tables (Wave F mid).
                } else if in_tbl && name == b"tr" {
                    tbl_row.clear();
                } else if in_tbl && name == b"tc" {
                    in_tc = true;
                    tc_text.clear();
                    pending_colspan = 1;
                } else if in_tbl && in_tc && name == b"gridSpan" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"val" {
                            pending_colspan = String::from_utf8_lossy(&attr.value)
                                .parse::<u32>()
                                .unwrap_or(1)
                                .max(1);
                        }
                    }
                } else if in_body && !in_tbl && name == b"p" {
                    in_p = true;
                    p_style = None;
                    list_type = None;
                    list_level = 0;
                    current_block = Some(blank_para());
                } else if in_p && name == b"pStyle" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"val" {
                            p_style = Some(String::from_utf8_lossy(&attr.value).into_owned());
                        }
                    }
                } else if in_p && name == b"numPr" {
                    list_type = Some(ListType::Bullet);
                } else if in_p && name == b"ilvl" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"val" {
                            list_level = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0);
                        }
                    }
                } else if in_p && name == b"numId" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"val" && attr.value.as_ref() == b"1" {
                            list_type = Some(ListType::Ordered);
                        }
                    }
                } else if (in_p || in_tc) && name == b"r" {
                    in_r = true;
                    bold = false;
                    italic = false;
                    underline = false;
                    strike = false;
                    font_family = None;
                    font_size_pt = None;
                } else if in_r && name == b"b" {
                    bold = true;
                } else if in_r && name == b"i" {
                    italic = true;
                } else if in_r && name == b"u" {
                    underline = true;
                } else if in_r && name == b"strike" {
                    strike = true;
                } else if in_r && name == b"rFonts" {
                    for attr in e.attributes().flatten() {
                        let key = local_name(attr.key.as_ref());
                        if key == b"ascii" || key == b"hAnsi" || key == b"cs" {
                            let v = String::from_utf8_lossy(&attr.value).into_owned();
                            if !v.is_empty() {
                                font_family = Some(v);
                                break;
                            }
                        }
                    }
                } else if in_r && name == b"sz" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"val" {
                            if let Ok(half) = String::from_utf8_lossy(&attr.value).parse::<u32>() {
                                font_size_pt = Some((half / 2).max(1));
                            }
                        }
                    }
                } else if in_r && name == b"br" {
                    for attr in e.attributes().flatten() {
                        if local_name(attr.key.as_ref()) == b"type" {
                            let v = attr.value.as_ref();
                            if v == b"page" {
                                if let Some(mut block) = current_block.take() {
                                    block.block_type = BlockType::PageBreak;
                                    block.inlines.clear();
                                    if !in_tbl {
                                        doc.blocks.push(block);
                                    }
                                }
                                if !in_tbl {
                                    current_block = Some(blank_para());
                                }
                            } else if v == b"column" && !in_tbl {
                                let mut block = blank_para();
                                block.block_type = BlockType::ColumnBreak;
                                doc.blocks.push(block);
                            }
                        }
                    }
                } else if in_r && name == b"t" {
                    in_t = true;
                } else if name == b"drawing" {
                    doc.legacy_features_dropped = true;
                }
            }
            Ok(Event::Text(t)) if in_t => {
                let text = t.decode().unwrap_or_default().into_owned();
                if in_tc {
                    tc_text.push_str(&text);
                } else if let Some(block) = current_block.as_mut() {
                    push_run_text(
                        block,
                        text,
                        bold,
                        italic,
                        underline,
                        strike,
                        font_family.clone(),
                        font_size_pt,
                    );
                }
            }
            Ok(Event::GeneralRef(r)) if in_t => {
                let name = r.decode().unwrap_or_default();
                let text = resolve_general_ref(&name);
                if in_tc {
                    tc_text.push_str(&text);
                } else if let Some(block) = current_block.as_mut() {
                    push_run_text(
                        block,
                        text,
                        bold,
                        italic,
                        underline,
                        strike,
                        font_family.clone(),
                        font_size_pt,
                    );
                }
            }
            Ok(Event::End(e)) => {
                let name = local_name(e.name().as_ref());
                if name == b"t" {
                    in_t = false;
                } else if name == b"r" {
                    in_r = false;
                } else if name == b"tc" && in_tc {
                    let col = tbl_row.len() as u32;
                    let row = tbl_rows.len() as u32;
                    tbl_row.push(tc_text.clone());
                    if pending_colspan > 1 {
                        tbl_spans.push(TableSpan {
                            row,
                            col,
                            rowspan: 1,
                            colspan: pending_colspan,
                        });
                        for _ in 1..pending_colspan {
                            tbl_row.push(String::new());
                        }
                    }
                    pending_colspan = 1;
                    tc_text.clear();
                    in_tc = false;
                } else if name == b"tr" && in_tbl {
                    if !tbl_row.is_empty() {
                        tbl_rows.push(std::mem::take(&mut tbl_row));
                    }
                } else if name == b"tbl" && in_tbl {
                    let mut block = blank_para();
                    block.block_type = BlockType::Table;
                    let tsv = tbl_rows
                        .iter()
                        .map(|r| r.join("\t"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    block.table_cells = Some(tbl_rows.clone());
                    if !tbl_spans.is_empty() {
                        block.table_spans = Some(tbl_spans.clone());
                    }
                    block.inlines = vec![InlineSpan::plain(tsv)];
                    doc.blocks.push(block);
                    tbl_rows.clear();
                    tbl_spans.clear();
                    in_tbl = false;
                } else if name == b"p" && in_p {
                    if let Some(mut block) = current_block.take() {
                        if let Some(style) = p_style.as_deref() {
                            if style.eq_ignore_ascii_case("Title") {
                                block.block_type = BlockType::Heading;
                                block.heading_level = 1;
                                block.style_name = Some("title".into());
                            } else if style.starts_with("Heading") {
                                block.block_type = BlockType::Heading;
                                block.heading_level = style
                                    .chars()
                                    .filter(|c| c.is_ascii_digit())
                                    .collect::<String>()
                                    .parse()
                                    .unwrap_or(1);
                            }
                        }
                        block.list_type = list_type;
                        if list_type.is_some() {
                            block.block_type = BlockType::ListItem;
                            block.list_level = list_level;
                            block.list_marker = Some(match list_type {
                                Some(ListType::Ordered) => crate::model::ListMarker::Decimal,
                                _ => crate::model::ListMarker::Disc,
                            });
                        }
                        if block.inlines.is_empty() {
                            block.inlines.push(InlineSpan::plain(""));
                        }
                        if !in_tbl {
                            doc.blocks.push(block);
                        }
                    }
                    in_p = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.into()),
            _ => {}
        }
        buf.clear();
    }

    if doc.blocks.is_empty() {
        let mut block = blank_para();
        block.inlines = vec![InlineSpan::plain("")];
        doc.blocks.push(block);
    }
    Ok(doc)
}

/// Build minimal docx bytes for tests.
pub fn minimal_docx(paragraphs: &[&str]) -> Result<Vec<u8>> {
    let body: String = paragraphs
        .iter()
        .map(|p| format!(r#"<w:p xmlns:w="{W_NS}"><w:r><w:t>{p}</w:t></w:r></w:p>"#))
        .collect();
    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{W_NS}"><w:body>{body}</w:body></w:document>"#
    );
    let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("[Content_Types].xml", opts)?;
        std::io::Write::write_all(&mut zip, content_types.as_bytes())?;
        zip.start_file("_rels/.rels", opts)?;
        std::io::Write::write_all(&mut zip, rels.as_bytes())?;
        zip.start_file("word/document.xml", opts)?;
        std::io::Write::write_all(&mut zip, document_xml.as_bytes())?;
        zip.finish()?;
    }
    Ok(buf.into_inner())
}

/// Build docx with headings, mixed inline styles, and nested lists (test fixtures).
pub fn fixture_docx(body_xml: &str) -> Result<Vec<u8>> {
    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="{W_NS}"><w:body>{body_xml}</w:body></w:document>"#
    );
    let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("[Content_Types].xml", opts)?;
        std::io::Write::write_all(&mut zip, content_types.as_bytes())?;
        zip.start_file("_rels/.rels", opts)?;
        std::io::Write::write_all(&mut zip, rels.as_bytes())?;
        zip.start_file("word/document.xml", opts)?;
        std::io::Write::write_all(&mut zip, document_xml.as_bytes())?;
        zip.finish()?;
    }
    Ok(buf.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_minimal_docx() {
        let docx = minimal_docx(&["Hello memo"]).unwrap();
        let doc = import_docx(&docx).unwrap();
        assert!(doc.plain_text().contains("Hello memo"));
    }

    #[test]
    fn import_mixed_bold_italic_spans() {
        let body = format!(
            r#"<w:p xmlns:w="{W_NS}"><w:r><w:rPr><w:b/></w:rPr><w:t>Bold</w:t></w:r>
<w:r><w:t> and </w:t></w:r>
<w:r><w:rPr><w:i/></w:rPr><w:t>italic</w:t></w:r></w:p>"#
        );
        let docx = fixture_docx(&body).unwrap();
        let doc = import_docx(&docx).unwrap();
        assert_eq!(doc.plain_text(), "Bold and italic");
        assert!(doc.blocks[0]
            .inlines
            .iter()
            .any(|s| s.bold && s.text == "Bold"));
        assert!(doc.blocks[0]
            .inlines
            .iter()
            .any(|s| s.italic && s.text == "italic"));
    }

    #[test]
    fn import_wave_e_font_family_and_size() {
        let body = format!(
            r#"<w:p xmlns:w="{W_NS}"><w:r><w:rPr>
<w:rFonts w:ascii="Georgia" w:hAnsi="Georgia"/>
<w:sz w:val="36"/>
</w:rPr><w:t>Sized</w:t></w:r></w:p>"#
        );
        let docx = fixture_docx(&body).unwrap();
        let doc = import_docx(&docx).unwrap();
        let span = &doc.blocks[0].inlines[0];
        assert_eq!(span.text, "Sized");
        assert_eq!(span.font_family.as_deref(), Some("Georgia"));
        assert_eq!(span.font_size_pt, Some(18));
    }

    #[test]
    fn import_wave_f_table_cells() {
        let body = format!(
            r#"<w:tbl xmlns:w="{W_NS}">
<w:tr><w:tc><w:p><w:r><w:t>A1</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B1</w:t></w:r></w:p></w:tc></w:tr>
<w:tr><w:tc><w:p><w:r><w:t>A2</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B2</w:t></w:r></w:p></w:tc></w:tr>
</w:tbl>"#
        );
        let docx = fixture_docx(&body).unwrap();
        let doc = import_docx(&docx).unwrap();
        assert!(!doc.legacy_features_dropped);
        assert_eq!(doc.blocks.len(), 1);
        assert_eq!(doc.blocks[0].block_type, BlockType::Table);
        let cells = doc.blocks[0].table_cells.as_ref().expect("cells");
        assert_eq!(
            cells,
            &vec![
                vec!["A1".to_string(), "B1".to_string()],
                vec!["A2".to_string(), "B2".to_string()]
            ]
        );
    }

    #[test]
    fn fuzz_docx_smoke_random_bytes() {
        for i in 0..64 {
            let data: Vec<u8> = (0..i).map(|b| (b * 17) as u8).collect();
            let _ = import_docx(&data);
        }
    }

    #[test]
    fn fuzz_docx_smoke_zip_local_header() {
        // PK\x03\x04 local file header — common fuzz seed for zip/docx parsers.
        let mut data = vec![0x50, 0x4b, 0x03, 0x04];
        data.extend((0..128).map(|b| (b * 13) as u8));
        let _ = import_docx(&data);
    }
}
