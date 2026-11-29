//! Deck OpLog for Presentations co-edit (PAPER-01 / ADR-0028 Class A).
//! Fan-out / last-write lab — not PowerPoint OT / CRDT.

use serde::{Deserialize, Serialize};

use crate::model::{ErapDeck, ErapSlide, SlideObject};
use era_office_richtext::{FrameKey, FrameOp, TextFrame};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DeckOp {
    SetFrameText {
        slide_id: String,
        frame: FrameKey,
        text: String,
    },
    SetFrameOp {
        slide_id: String,
        frame: FrameKey,
        op: FrameOp,
    },
    SetSlideLayout {
        slide_id: String,
        layout: String,
    },
    SetImage {
        slide_id: String,
        #[serde(default)]
        image_url: Option<String>,
    },
    SetNotes {
        slide_id: String,
        notes: String,
    },
    AddSlide {
        #[serde(default)]
        index: Option<usize>,
        #[serde(default)]
        layout: Option<String>,
    },
    DeleteSlide {
        slide_id: String,
    },
    ReorderSlides {
        from: usize,
        to: usize,
    },
    SetHidden {
        slide_id: String,
        hidden: bool,
    },
    SetDeckMeta {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        theme_background: Option<String>,
        #[serde(default)]
        default_layout: Option<String>,
        #[serde(default)]
        master_title_placeholder: Option<String>,
        #[serde(default)]
        master_body_placeholder: Option<String>,
        #[serde(default)]
        author: Option<String>,
        #[serde(default)]
        subject: Option<String>,
        #[serde(default)]
        keywords: Option<String>,
    },
    /// PAPER-06 — add free-placed object.
    AddObject {
        slide_id: String,
        object: SlideObject,
    },
    UpdateObject {
        slide_id: String,
        object: SlideObject,
    },
    DeleteObject {
        slide_id: String,
        object_id: String,
    },
    ReorderObjectZ {
        slide_id: String,
        object_id: String,
        z: i32,
    },
}

#[derive(Debug, Default, Clone)]
pub struct OpLog {
    pub version: u64,
    pub ops: Vec<DeckOp>,
}

impl OpLog {
    pub fn append(&mut self, op: DeckOp) {
        self.ops.push(op);
        self.version = self.version.saturating_add(1);
    }
}

/// Apply a deck op. Returns `Ok(())` or an error string for unknown/invalid ops.
pub fn apply_op(deck: &mut ErapDeck, op: &DeckOp) -> Result<(), String> {
    match op {
        DeckOp::SetFrameText {
            slide_id,
            frame,
            text,
        } => {
            let slide = find_slide_mut(deck, slide_id)?;
            *slide.frame_mut(*frame) = TextFrame::from_plain(text);
        }
        DeckOp::SetFrameOp {
            slide_id,
            frame,
            op: frame_op,
        } => {
            let slide = find_slide_mut(deck, slide_id)?;
            slide.apply_op(*frame, frame_op);
        }
        DeckOp::SetSlideLayout { slide_id, layout } => {
            let slide = find_slide_mut(deck, slide_id)?;
            slide.layout = layout.clone();
        }
        DeckOp::SetImage {
            slide_id,
            image_url,
        } => {
            let slide = find_slide_mut(deck, slide_id)?;
            slide.image_url = image_url.clone();
        }
        DeckOp::SetNotes { slide_id, notes } => {
            let slide = find_slide_mut(deck, slide_id)?;
            slide.notes = notes.clone();
        }
        DeckOp::AddSlide { index, layout } => {
            let mut slide = deck.new_slide_from_master();
            if let Some(l) = layout {
                if !l.is_empty() {
                    slide.layout = l.clone();
                }
            }
            let at = index.unwrap_or(deck.slides.len()).min(deck.slides.len());
            deck.slides.insert(at, slide);
        }
        DeckOp::DeleteSlide { slide_id } => {
            if deck.slides.len() <= 1 {
                return Err("cannot delete last slide".into());
            }
            let pos = deck
                .slides
                .iter()
                .position(|s| s.id == *slide_id)
                .ok_or_else(|| format!("slide not found: {slide_id}"))?;
            deck.slides.remove(pos);
        }
        DeckOp::ReorderSlides { from, to } => {
            if *from >= deck.slides.len() || *to >= deck.slides.len() {
                return Err("reorder index out of range".into());
            }
            let slide = deck.slides.remove(*from);
            deck.slides.insert(*to, slide);
        }
        DeckOp::SetHidden { slide_id, hidden } => {
            let slide = find_slide_mut(deck, slide_id)?;
            slide.hidden = *hidden;
        }
        DeckOp::SetDeckMeta {
            name,
            theme_background,
            default_layout,
            master_title_placeholder,
            master_body_placeholder,
            author,
            subject,
            keywords,
        } => {
            if let Some(n) = name {
                deck.name = n.clone();
            }
            if let Some(tb) = theme_background {
                deck.theme_background = if tb.is_empty() {
                    None
                } else {
                    Some(tb.clone())
                };
            }
            if let Some(dl) = default_layout {
                deck.default_layout = if dl.is_empty() {
                    None
                } else {
                    Some(dl.clone())
                };
            }
            if let Some(t) = master_title_placeholder {
                deck.master_title_placeholder = if t.is_empty() {
                    None
                } else {
                    Some(t.clone())
                };
            }
            if let Some(b) = master_body_placeholder {
                deck.master_body_placeholder = if b.is_empty() {
                    None
                } else {
                    Some(b.clone())
                };
            }
            if let Some(a) = author {
                deck.author = a.clone();
            }
            if let Some(s) = subject {
                deck.subject = s.clone();
            }
            if let Some(k) = keywords {
                deck.keywords = k.clone();
            }
        }
        DeckOp::AddObject { slide_id, object } => {
            let slide = find_slide_mut(deck, slide_id)?;
            if slide.objects.iter().any(|o| o.id == object.id) {
                return Err(format!("object already exists: {}", object.id));
            }
            slide.objects.push(object.clone());
        }
        DeckOp::UpdateObject { slide_id, object } => {
            let slide = find_slide_mut(deck, slide_id)?;
            let pos = slide
                .objects
                .iter()
                .position(|o| o.id == object.id)
                .ok_or_else(|| format!("object not found: {}", object.id))?;
            slide.objects[pos] = object.clone();
        }
        DeckOp::DeleteObject {
            slide_id,
            object_id,
        } => {
            let slide = find_slide_mut(deck, slide_id)?;
            let before = slide.objects.len();
            slide.objects.retain(|o| o.id != *object_id);
            if slide.objects.len() == before {
                return Err(format!("object not found: {object_id}"));
            }
        }
        DeckOp::ReorderObjectZ {
            slide_id,
            object_id,
            z,
        } => {
            let slide = find_slide_mut(deck, slide_id)?;
            let obj = slide
                .objects
                .iter_mut()
                .find(|o| o.id == *object_id)
                .ok_or_else(|| format!("object not found: {object_id}"))?;
            obj.z = *z;
            slide.objects.sort_by_key(|o| o.z);
        }
    }
    deck.version = deck.version.saturating_add(1);
    Ok(())
}

fn find_slide_mut<'a>(deck: &'a mut ErapDeck, slide_id: &str) -> Result<&'a mut ErapSlide, String> {
    deck.slides
        .iter_mut()
        .find(|s| s.id == slide_id)
        .ok_or_else(|| format!("slide not found: {slide_id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn add_delete_reorder_set_frame() {
        let mut deck = ErapDeck::empty();
        let first = deck.slides[0].id.clone();
        apply_op(
            &mut deck,
            &DeckOp::SetFrameText {
                slide_id: first.clone(),
                frame: FrameKey::Title,
                text: "Hello".into(),
            },
        )
        .unwrap();
        assert_eq!(deck.slides[0].title(), "Hello");

        apply_op(
            &mut deck,
            &DeckOp::AddSlide {
                index: Some(1),
                layout: Some("title_only".into()),
            },
        )
        .unwrap();
        assert_eq!(deck.slides.len(), 2);
        assert_eq!(deck.slides[1].layout, "title_only");

        let second = deck.slides[1].id.clone();
        apply_op(
            &mut deck,
            &DeckOp::ReorderSlides { from: 1, to: 0 },
        )
        .unwrap();
        assert_eq!(deck.slides[0].id, second);

        apply_op(
            &mut deck,
            &DeckOp::DeleteSlide {
                slide_id: first,
            },
        )
        .unwrap();
        assert_eq!(deck.slides.len(), 1);
    }

    #[test]
    fn cannot_delete_last_slide() {
        let mut deck = ErapDeck::empty();
        let id = deck.slides[0].id.clone();
        let err = apply_op(&mut deck, &DeckOp::DeleteSlide { slide_id: id }).unwrap_err();
        assert!(err.contains("last slide"));
    }

    #[test]
    fn object_canvas_ops() {
        let mut deck = ErapDeck::empty();
        let sid = deck.slides[0].id.clone();
        let mut obj = SlideObject::new_rect();
        obj.id = "o1".into();
        apply_op(
            &mut deck,
            &DeckOp::AddObject {
                slide_id: sid.clone(),
                object: obj.clone(),
            },
        )
        .unwrap();
        assert_eq!(deck.slides[0].objects.len(), 1);
        obj.x = 0.5;
        apply_op(
            &mut deck,
            &DeckOp::UpdateObject {
                slide_id: sid.clone(),
                object: obj,
            },
        )
        .unwrap();
        assert!((deck.slides[0].objects[0].x - 0.5).abs() < 1e-9);
        apply_op(
            &mut deck,
            &DeckOp::ReorderObjectZ {
                slide_id: sid.clone(),
                object_id: "o1".into(),
                z: 3,
            },
        )
        .unwrap();
        assert_eq!(deck.slides[0].objects[0].z, 3);
        apply_op(
            &mut deck,
            &DeckOp::DeleteObject {
                slide_id: sid,
                object_id: "o1".into(),
            },
        )
        .unwrap();
        assert!(deck.slides[0].objects.is_empty());
    }

    #[test]
    fn golden_two_objects_reload() {
        let mut deck = ErapDeck::empty();
        let sid = deck.slides[0].id.clone();
        let mut a = SlideObject::new_rect();
        a.id = "obj-a".into();
        a.x = 0.1;
        let mut b = SlideObject::new_text_box("hello");
        b.id = "obj-b".into();
        b.x = 0.5;
        b.z = 2;
        apply_op(
            &mut deck,
            &DeckOp::AddObject {
                slide_id: sid.clone(),
                object: a,
            },
        )
        .unwrap();
        apply_op(
            &mut deck,
            &DeckOp::AddObject {
                slide_id: sid,
                object: b,
            },
        )
        .unwrap();
        assert_eq!(deck.slides[0].objects.len(), 2);
        let json = serde_json::to_string(&deck).unwrap();
        let reloaded: ErapDeck = serde_json::from_str(&json).unwrap();
        assert_eq!(reloaded.slides[0].objects.len(), 2);
        assert_eq!(reloaded.slides[0].objects[0].id, "obj-a");
        assert_eq!(reloaded.slides[0].objects[1].id, "obj-b");
        assert_eq!(reloaded.slides[0].objects[1].kind, "text_box");
        let warns = crate::convert::pptx_object_export_warnings(&reloaded);
        assert_eq!(warns.len(), 1);
        assert!(warns[0].contains("2 free canvas object"));
    }

    #[test]
    fn golden_op_sequence() {
        let mut deck = ErapDeck::empty();
        deck.slides[0].id = "s1".into();
        let ops = vec![
            DeckOp::SetFrameText {
                slide_id: "s1".into(),
                frame: FrameKey::Title,
                text: "Agenda".into(),
            },
            DeckOp::SetFrameText {
                slide_id: "s1".into(),
                frame: FrameKey::Body,
                text: "Item 1".into(),
            },
            DeckOp::AddSlide {
                index: None,
                layout: None,
            },
            DeckOp::SetNotes {
                slide_id: "s1".into(),
                notes: "speak slow".into(),
            },
        ];
        for op in &ops {
            apply_op(&mut deck, op).unwrap();
        }
        // Stabilize second slide id for golden
        deck.slides[1].id = "s2".into();
        let got = serde_json::json!({
            "titles": deck.slides.iter().map(|s| s.title()).collect::<Vec<_>>(),
            "bodies": deck.slides.iter().map(|s| s.body()).collect::<Vec<_>>(),
            "notes0": deck.slides[0].notes,
            "n_slides": deck.slides.len(),
        });
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/deck_ops.golden.json");
        let update = std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1");
        if update || !path.exists() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, serde_json::to_vec_pretty(&got).unwrap()).unwrap();
        }
        let want: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).expect("golden")).unwrap();
        assert_eq!(got, want);
    }
}
