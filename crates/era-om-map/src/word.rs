//! Phase G — Word VBA OM → EraIr Doc* ops.

use era_vba_ast::{EraExpr, EraStmt, VbaExpr};

use crate::rewrite::{lower_vba_expr_ctx, Diagnostic};

#[derive(Debug, Clone)]
pub struct DocTarget {
    pub target: EraExpr,
    pub approx_active: bool,
}

/// Peel ThisDocument / ActiveDocument / Selection / Content / Range(a,b).
pub fn peel_doc_target(e: &VbaExpr) -> Option<DocTarget> {
    peel_doc_target_ctx(e, None)
}

pub fn peel_doc_target_ctx(e: &VbaExpr, _event: Option<&str>) -> Option<DocTarget> {
    match e {
        VbaExpr::Name(n) if n.eq_ignore_ascii_case("Selection") => Some(DocTarget {
            target: EraExpr::Name {
                name: "__doc_selection__".into(),
            },
            approx_active: false,
        }),
        VbaExpr::Member { base, field } if field.eq_ignore_ascii_case("Content") => {
            // ThisDocument.Content / ActiveDocument.Content
            let approx = peel_document_root(base)?;
            Some(DocTarget {
                target: EraExpr::Name {
                    name: "__doc_content__".into(),
                },
                approx_active: approx,
            })
        }
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Range") && args.len() == 2 => {
            let approx = peel_document_root(base).unwrap_or(true);
            Some(DocTarget {
                target: EraExpr::Call {
                    callee: "__docRange".into(),
                    args: args.iter().map(|a| lower_vba_expr_ctx(a, None)).collect(),
                },
                approx_active: approx,
            })
        }
        VbaExpr::Call {
            callee,
            args,
        } if callee.eq_ignore_ascii_case("Selection") => Some(DocTarget {
            target: EraExpr::Name {
                name: "__doc_selection__".into(),
            },
            approx_active: false,
        }),
        _ => None,
    }
}

/// `true` = ActiveDocument (approx); `false` = ThisDocument (exact).
fn peel_document_root(e: &VbaExpr) -> Option<bool> {
    match e {
        VbaExpr::Name(n) if n.eq_ignore_ascii_case("ThisDocument") => Some(false),
        VbaExpr::Name(n) if n.eq_ignore_ascii_case("ActiveDocument") => Some(true),
        _ => None,
    }
}

/// Peel `.Text` property off a doc target.
pub fn peel_doc_text_prop(e: &VbaExpr) -> Option<(DocTarget, String)> {
    match e {
        VbaExpr::Member { base, field }
            if field.eq_ignore_ascii_case("Text") || field.eq_ignore_ascii_case("FormattedText") =>
        {
            let dt = peel_doc_target(base)?;
            Some((dt, field.clone()))
        }
        _ => None,
    }
}

pub fn rewrite_word_assign(
    target: &VbaExpr,
    value: &VbaExpr,
    diags: &mut Vec<Diagnostic>,
) -> Option<EraStmt> {
    if let Some((dt, _prop)) = peel_doc_text_prop(target) {
        if dt.approx_active {
            diags.push(Diagnostic {
                code: "W_APPROX_OM".into(),
                message: "ActiveDocument bind → doc (prefer ThisDocument)".into(),
            });
        }
        return Some(EraStmt::DocSetText {
            target: dt.target,
            text: lower_vba_expr_ctx(value, None),
            approx_active: dt.approx_active,
        });
    }
    None
}

pub fn rewrite_word_side_effect(
    expr: &VbaExpr,
    diags: &mut Vec<Diagnostic>,
) -> Option<EraStmt> {
    // Content.InsertAfter "x" / Range.InsertAfter / Selection.InsertAfter
    match expr {
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("InsertAfter") && args.len() == 1 => {
            let dt = peel_doc_target(base)?;
            if dt.approx_active {
                diags.push(Diagnostic {
                    code: "W_APPROX_OM".into(),
                    message: "ActiveDocument InsertAfter → doc".into(),
                });
            }
            return Some(EraStmt::DocInsertAfter {
                target: dt.target,
                text: lower_vba_expr_ctx(&args[0], None),
                approx_active: dt.approx_active,
            });
        }
        VbaExpr::Method {
            base,
            method,
            args,
        } if (method.eq_ignore_ascii_case("Delete") || method.eq_ignore_ascii_case("Clear"))
            && args.is_empty() =>
        {
            let dt = peel_doc_target(base)?;
            return Some(EraStmt::DocClear {
                target: dt.target,
                approx_active: dt.approx_active,
            });
        }
        VbaExpr::Member { base, field }
            if field.eq_ignore_ascii_case("Delete") || field.eq_ignore_ascii_case("Clear") =>
        {
            let dt = peel_doc_target(base)?;
            return Some(EraStmt::DocClear {
                target: dt.target,
                approx_active: dt.approx_active,
            });
        }
        _ => None,
    }
}
