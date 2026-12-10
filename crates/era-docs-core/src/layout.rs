//! Построчная пагинация: перенос по ширине строки и widow/orphan.
//!
//! Те же формулы ширины знака и шага 6 мм, что у PDF (`era-office-pdf`) и у
//! `ui/docs/web/page-flow.js`. Смещение строки — в скалярах Unicode (BMP
//! совпадает с индексами JS).

use crate::model::{Block, BlockType, EradDocument};

/// Шаг строки в PDF-рендере (`era-office-pdf`, Helvetica 11 pt).
pub const PDF_LINE_MM: f64 = 6.0;
/// Средняя ширина знака: половина кегля 11 pt в миллиметрах.
pub const CHAR_MM: f64 = 11.0 * 0.352777 * 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutSpec {
    pub chars_per_line: usize,
    pub lines_per_page: usize,
    pub widow: usize,
    pub orphan: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLine {
    pub block_id: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaidPage {
    pub lines: Vec<TextLine>,
}

/// A4/Letter, поля в мм. `header` уменьшает тело на одну строку, как колонтитул в PDF.
pub fn spec_for_page(size: &str, orientation: &str, margins_mm: u32, header: bool) -> LayoutSpec {
    let a4 = size.is_empty() || size.eq_ignore_ascii_case("a4");
    let (mut w, mut h) = if a4 { (210.0, 297.0) } else { (215.9, 279.4) };
    if orientation.eq_ignore_ascii_case("landscape") {
        std::mem::swap(&mut w, &mut h);
    }
    let m = margins_mm as f64;
    let mut usable = h - m - m;
    if header {
        usable -= PDF_LINE_MM;
    }
    let lines = ((usable / PDF_LINE_MM).floor() as usize).max(1);
    let chars = (((w - m - m) / CHAR_MM).floor() as usize).max(8);
    LayoutSpec {
        chars_per_line: chars,
        lines_per_page: lines,
        widow: 2,
        orphan: 2,
    }
}

/// Перенос plain-текста. Жёсткий `\n` начинает строку. `start`/`end` — скаляры, `\n` между строками не входит в `text`.
pub fn wrap_plain(text: &str, cols: usize) -> Vec<(usize, usize, String)> {
    let cols = cols.max(1);
    let mut out = Vec::new();
    let mut offset = 0usize;
    let parts: Vec<&str> = text.split('\n').collect();
    for (pi, part) in parts.iter().enumerate() {
        let chars: Vec<char> = part.chars().collect();
        if chars.is_empty() {
            out.push((offset, offset, String::new()));
        } else {
            let mut c = 0usize;
            while c < chars.len() {
                let end_c = (c + cols).min(chars.len());
                let slice: String = chars[c..end_c].iter().collect();
                out.push((offset + c, offset + end_c, slice));
                c = end_c;
            }
        }
        offset += chars.len();
        if pi + 1 < parts.len() {
            offset += 1;
        }
    }
    if out.is_empty() {
        out.push((0, 0, String::new()));
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Flow {
    Break,
    /// Неразрывный кусок (картинка, строка таблицы) высотой в строках.
    Atomic(TextLine),
    Para { lines: Vec<TextLine> },
}

/// Сколько строк абзаца забрать. 0 — весь хвост на следующую страницу.
pub fn take_line_count(
    rest: usize,
    room: usize,
    page_size: usize,
    widow: usize,
    orphan: usize,
    at_top: bool,
) -> usize {
    if rest == 0 {
        return 0;
    }
    let space = if at_top { page_size.max(1) } else { room };
    if rest <= space {
        return rest;
    }
    if rest < widow.saturating_add(orphan) {
        if at_top {
            return rest.min(page_size.max(1));
        }
        return 0;
    }
    let mut fit = space.min(rest);
    if !at_top && fit < orphan {
        return 0;
    }
    if rest - fit < widow {
        fit = rest - widow;
    }
    if fit < orphan {
        if at_top {
            return rest.min(page_size.max(1));
        }
        return 0;
    }
    fit
}

fn plain_text(block: &Block) -> String {
    block.inlines.iter().map(|s| s.text.as_str()).collect()
}

fn line(block_id: &str, start: usize, end: usize, text: impl Into<String>) -> TextLine {
    TextLine {
        block_id: block_id.to_string(),
        start,
        end,
        text: text.into(),
    }
}

fn flows_of(doc: &EradDocument, spec: &LayoutSpec) -> Vec<Flow> {
    let mut flows = Vec::new();
    for block in &doc.blocks {
        match block.block_type {
            BlockType::PageBreak | BlockType::SectionBreak | BlockType::ColumnBreak => {
                flows.push(Flow::Break);
            }
            BlockType::Image => {
                flows.push(Flow::Atomic(line(&block.id, 0, 0, "[image]")));
            }
            BlockType::Table => {
                let rows = block
                    .table_cells
                    .as_ref()
                    .filter(|c| !c.is_empty())
                    .cloned()
                    .unwrap_or_else(|| {
                        plain_text(block)
                            .lines()
                            .filter(|l| !l.is_empty())
                            .map(|l| vec![l.to_string()])
                            .collect()
                    });
                if rows.is_empty() {
                    flows.push(Flow::Atomic(line(&block.id, 0, 0, "")));
                } else {
                    for (ri, row) in rows.iter().enumerate() {
                        flows.push(Flow::Atomic(line(
                            &block.id,
                            ri,
                            ri + 1,
                            row.join("\t"),
                        )));
                    }
                }
            }
            _ => {
                let text = plain_text(block);
                let wrapped = if text.is_empty() {
                    vec![(0, 0, String::new())]
                } else {
                    wrap_plain(&text, spec.chars_per_line)
                };
                flows.push(Flow::Para {
                    lines: wrapped
                        .into_iter()
                        .map(|(s, e, t)| line(&block.id, s, e, t))
                        .collect(),
                });
            }
        }
    }
    flows
}

pub fn paginate_document(doc: &EradDocument, spec: &LayoutSpec) -> Vec<LaidPage> {
    let flows = flows_of(doc, spec);
    let page_size = spec.lines_per_page.max(1);
    let mut pages: Vec<Vec<TextLine>> = Vec::new();
    let mut cur: Vec<TextLine> = Vec::new();
    let mut used = 0usize;

    fn flush(pages: &mut Vec<Vec<TextLine>>, cur: &mut Vec<TextLine>, used: &mut usize) {
        pages.push(std::mem::take(cur));
        *used = 0;
    }

    for flow in flows {
        match flow {
            Flow::Break => {
                if !cur.is_empty() {
                    flush(&mut pages, &mut cur, &mut used);
                } else if pages.is_empty() {
                    pages.push(Vec::new());
                }
            }
            Flow::Atomic(item) => {
                if used > 0 && used + 1 > page_size {
                    flush(&mut pages, &mut cur, &mut used);
                }
                cur.push(item);
                used += 1;
                if used >= page_size {
                    flush(&mut pages, &mut cur, &mut used);
                }
            }
            Flow::Para { lines } => {
                let mut rest = lines;
                while !rest.is_empty() {
                    let room = page_size.saturating_sub(used);
                    let at_top = used == 0;
                    let n = take_line_count(
                        rest.len(),
                        room,
                        page_size,
                        spec.widow.max(1),
                        spec.orphan.max(1),
                        at_top,
                    );
                    if n == 0 {
                        flush(&mut pages, &mut cur, &mut used);
                        continue;
                    }
                    let (head, tail) = rest.split_at(n);
                    cur.extend(head.iter().cloned());
                    used += n;
                    rest = tail.to_vec();
                    if !rest.is_empty() || used >= page_size {
                        flush(&mut pages, &mut cur, &mut used);
                    }
                }
            }
        }
    }
    if !cur.is_empty() || pages.is_empty() {
        pages.push(cur);
    }
    pages
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(|lines| LaidPage { lines })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Block;

    fn spec(chars: usize, lines: usize) -> LayoutSpec {
        LayoutSpec {
            chars_per_line: chars,
            lines_per_page: lines,
            widow: 2,
            orphan: 2,
        }
    }

    #[test]
    fn a4_20mm_matches_pdf_grid() {
        let s = spec_for_page("a4", "portrait", 20, false);
        assert_eq!(s.chars_per_line, 87);
        assert_eq!(s.lines_per_page, 42);
        assert_eq!(s.widow, 2);
        assert_eq!(s.orphan, 2);
        let with_header = spec_for_page("a4", "portrait", 20, true);
        assert_eq!(with_header.lines_per_page, 41);
    }

    #[test]
    fn wrap_respects_newline_and_columns() {
        let lines = wrap_plain("abcdefghijXY", 5);
        assert_eq!(
            lines
                .iter()
                .map(|(_, _, t)| t.as_str())
                .collect::<Vec<_>>(),
            vec!["abcde", "fghij", "XY"]
        );
        let hard = wrap_plain("ab\ncd", 10);
        assert_eq!(hard[0].2, "ab");
        assert_eq!(hard[1].2, "cd");
        assert_eq!(hard[1].0, 3);
    }

    #[test]
    fn widow_orphan_pulls_split_back() {
        // 5 строк, страница 4: нельзя оставить 1 вдову, забираем 3 и 2.
        assert_eq!(take_line_count(5, 4, 4, 2, 2, true), 3);
        // Мало места снизу для сироты — весь абзац на следующую страницу.
        assert_eq!(take_line_count(6, 1, 4, 2, 2, false), 0);
        // Короткий абзац не режется.
        assert_eq!(take_line_count(3, 2, 4, 2, 2, false), 0);
        assert_eq!(take_line_count(3, 4, 4, 2, 2, true), 3);
    }

    #[test]
    fn long_paragraph_splits_across_pages() {
        let mut doc = EradDocument::empty();
        doc.blocks = vec![Block::paragraph("p", "abcdefghij")];
        let pages = paginate_document(&doc, &spec(4, 2));
        assert!(pages.len() >= 2, "pages: {pages:?}");
        assert_eq!(pages[0].lines.len(), 2);
        assert_eq!(pages[0].lines[0].text, "abcd");
        assert_eq!(pages[0].lines[1].text, "efgh");
        let joined: String = pages
            .iter()
            .flat_map(|p| p.lines.iter().map(|l| l.text.as_str()))
            .collect();
        assert_eq!(joined, "abcdefghij");
    }

    #[test]
    fn five_lines_keep_widow() {
        let mut doc = EradDocument::empty();
        // 5 символов при cols=1 → 5 строк. Страница 4. Ожидаем 3+2.
        doc.blocks = vec![Block::paragraph("p", "abcde")];
        let pages = paginate_document(&doc, &spec(1, 4));
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].lines.len(), 3);
        assert_eq!(pages[1].lines.len(), 2);
    }
}
