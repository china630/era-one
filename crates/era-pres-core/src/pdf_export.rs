//! Presentations → PDF (ADR-0029 / R03). One slide = one page (1-up); handouts N-up lite.

use anyhow::Result;
use era_office_pdf::{PdfJob, PdfPage, PdfProduct, render_pdf};

use crate::model::ErapDeck;

/// Build PdfJob: one page per visible (non-hidden) slide.
pub fn deck_to_pdf_job(deck: &ErapDeck, handout_n: u32) -> PdfJob {
    let n = handout_n.max(1).min(6);
    let slides: Vec<_> = deck.slides.iter().filter(|s| !s.hidden).collect();
    let mut pages = Vec::new();
    if n <= 1 {
        for s in &slides {
            let mut lines = vec![format!("# {}", s.title())];
            let body = s.body();
            if !body.is_empty() {
                lines.push(body);
            }
            let body2 = s.body2();
            if !body2.is_empty() {
                lines.push(body2);
            }
            if !s.notes.is_empty() {
                lines.push(format!("Notes: {}", s.notes));
            }
            pages.push(PdfPage {
                lines,
                html_fragment: Some(format!(
                    "<h1>{}</h1><p>{}</p>",
                    escape(&s.title()),
                    escape(&s.body())
                )),
                ..Default::default()
            });
        }
    } else {
        for chunk in slides.chunks(n as usize) {
            let mut lines = Vec::new();
            for s in chunk {
                lines.push(format!("• {} — {}", s.title(), s.body()));
            }
            pages.push(PdfPage {
                lines,
                ..Default::default()
            });
        }
    }
    if pages.is_empty() {
        pages.push(PdfPage {
            lines: vec!["(empty deck)".into()],
            ..Default::default()
        });
    }
    PdfJob {
        product: PdfProduct::Pres,
        title: if deck.name.is_empty() {
            "ERA Presentation".into()
        } else {
            deck.name.clone()
        },
        locale: String::new(),
        pages,
        header: None,
        footer: None,
        page_numbers: true,
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn export_pdf(deck: &ErapDeck, handout_n: u32) -> Result<Vec<u8>> {
    render_pdf(&deck_to_pdf_job(deck, handout_n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ErapDeck;

    #[test]
    fn export_pdf_magic() {
        let mut deck = ErapDeck::empty();
        deck.slides[0].set_title_plain("Hello");
        deck.slides[0].set_body_plain("World");
        let bytes = export_pdf(&deck, 1).unwrap();
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[..4], b"%PDF");
    }

    #[test]
    fn handout_2up_fewer_pages() {
        let mut deck = ErapDeck::empty();
        deck.slides[0].set_title_plain("A");
        deck.slides.push(crate::model::ErapSlide::new_blank());
        deck.slides[1].set_title_plain("B");
        let job1 = deck_to_pdf_job(&deck, 1);
        let job2 = deck_to_pdf_job(&deck, 2);
        assert_eq!(job1.pages.len(), 2);
        assert_eq!(job2.pages.len(), 1);
    }
}
