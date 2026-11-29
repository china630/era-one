//! Phase D — Worksheet_/Workbook_ event + UDF classification.

use era_vba_ast::{EventBind, ProcKind, UdfDecl, VbaProc};

/// `(source, event)` for known VBA document events.
pub fn classify_event(name: &str) -> Option<(&'static str, &'static str)> {
    match name.to_ascii_lowercase().as_str() {
        "worksheet_change" => Some(("sheet", "change")),
        "worksheet_selectionchange" => Some(("sheet", "selectionChange")),
        "workbook_open" => Some(("workbook", "open")),
        "workbook_beforeclose" => Some(("workbook", "beforeClose")),
        // Phase G — Word
        "document_open" => Some(("document", "open")),
        "document_close" | "document_beforeclose" => Some(("document", "close")),
        _ => None,
    }
}

pub fn event_handler_name(vba_name: &str) -> String {
    let mut out = String::from("on");
    let mut cap = true;
    for c in vba_name.chars() {
        if c == '_' {
            cap = true;
            continue;
        }
        if cap {
            out.extend(c.to_uppercase());
            cap = false;
        } else {
            out.push(c.to_ascii_lowercase());
        }
    }
    out
}

/// First Range-typed / Target-like param name for Worksheet_Change.
pub fn event_target_param(p: &VbaProc) -> Option<&str> {
    p.params
        .iter()
        .map(|(n, _)| n.as_str())
        .find(|n| n.eq_ignore_ascii_case("Target") || n.eq_ignore_ascii_case("Sh"))
        .or_else(|| p.params.first().map(|(n, _)| n.as_str()))
}

pub fn proc_kind(p: &VbaProc) -> ProcKind {
    if classify_event(&p.name).is_some() {
        ProcKind::Event
    } else if p.is_function && p.export {
        ProcKind::Udf
    } else {
        ProcKind::Sub
    }
}

pub fn event_bind_for(p: &VbaProc) -> Option<EventBind> {
    let (source, event) = classify_event(&p.name)?;
    Some(EventBind {
        source: source.into(),
        sheet: None,
        event: event.into(),
        handler: event_handler_name(&p.name),
    })
}

pub fn udf_decl_for(p: &VbaProc) -> Option<UdfDecl> {
    if !matches!(proc_kind(p), ProcKind::Udf) {
        return None;
    }
    Some(UdfDecl {
        excel_name: p.name.clone(),
        export: p.name.clone(),
    })
}
