//! Pattern-match VBA OM expressions → EraIr ops.

use era_vba_ast::{EraExpr, EraStmt, VbaExpr};

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct RangeRef {
    pub sheet: Option<EraExpr>,
    pub range: EraExpr,
    pub approx_active: bool,
    /// Phase D: range is `e.range` / offset — emit without workbook.sheet
    pub event_local: bool,
}

pub fn lower_vba_expr(e: &VbaExpr) -> EraExpr {
    lower_vba_expr_ctx(e, None)
}

pub fn lower_vba_expr_ctx(e: &VbaExpr, event_target: Option<&str>) -> EraExpr {
    match e {
        VbaExpr::LitInt(v) => EraExpr::LitInt { value: *v },
        VbaExpr::LitFloat(v) => EraExpr::LitFloat { value: *v },
        VbaExpr::LitStr(v) => EraExpr::LitStr { value: v.clone() },
        VbaExpr::LitBool(v) => EraExpr::LitBool { value: *v },
        VbaExpr::Name(n) => {
            if event_target.is_some_and(|t| n.eq_ignore_ascii_case(t)) {
                return EraExpr::Call {
                    callee: "__eRange".into(),
                    args: vec![],
                };
            }
            if n.eq_ignore_ascii_case("Now") {
                return EraExpr::Call {
                    callee: "__eraNow".into(),
                    args: vec![],
                };
            }
            EraExpr::Name { name: n.clone() }
        }
        VbaExpr::BinOp { op, left, right } => EraExpr::BinOp {
            op: op.clone(),
            left: Box::new(lower_vba_expr_ctx(left, event_target)),
            right: Box::new(lower_vba_expr_ctx(right, event_target)),
        },
        VbaExpr::UnaryOp { op, expr } => EraExpr::UnaryOp {
            op: op.clone(),
            expr: Box::new(lower_vba_expr_ctx(expr, event_target)),
        },
        VbaExpr::Call { callee, args } => {
            if callee.eq_ignore_ascii_case("Now") && args.is_empty() {
                return EraExpr::Call {
                    callee: "__eraNow".into(),
                    args: vec![],
                };
            }
            EraExpr::Call {
                callee: callee.clone(),
                args: args
                    .iter()
                    .map(|a| lower_vba_expr_ctx(a, event_target))
                    .collect(),
            }
        }
        VbaExpr::Member { base, field } => {
            if let Some(t) = event_target {
                if matches!(base.as_ref(), VbaExpr::Name(n) if n.eq_ignore_ascii_case(t)) {
                    let f = field.to_ascii_lowercase();
                    if matches!(
                        f.as_str(),
                        "column" | "row" | "address" | "count" | "rows" | "columns"
                    ) {
                        return EraExpr::Call {
                            callee: "__eRangeProp".into(),
                            args: vec![EraExpr::LitStr {
                                value: f,
                            }],
                        };
                    }
                }
            }
            if let Some((rr, prop)) = peel_range_prop_ctx(e, event_target) {
                if prop.eq_ignore_ascii_case("Value") || prop.eq_ignore_ascii_case("Value2") {
                    if rr.event_local {
                        return EraExpr::Call {
                            callee: "__eGetValues".into(),
                            args: vec![rr.range],
                        };
                    }
                    return EraExpr::Call {
                        callee: "__omGetValues".into(),
                        args: vec![
                            rr.sheet.unwrap_or(EraExpr::Name {
                                name: "__active__".into(),
                            }),
                            rr.range,
                        ],
                    };
                }
            }
            EraExpr::OmPending {
                text: format!("{e:?}"),
            }
        }
        VbaExpr::Method { .. } => {
            if let Some((rr, prop)) = peel_range_prop_ctx(e, event_target) {
                if prop.eq_ignore_ascii_case("Value") || prop.eq_ignore_ascii_case("Value2") {
                    if rr.event_local {
                        return EraExpr::Call {
                            callee: "__eGetValues".into(),
                            args: vec![rr.range],
                        };
                    }
                    return EraExpr::Call {
                        callee: "__omGetValues".into(),
                        args: vec![
                            rr.sheet.unwrap_or(EraExpr::Name {
                                name: "__active__".into(),
                            }),
                            rr.range,
                        ],
                    };
                }
            }
            EraExpr::OmPending {
                text: format!("{e:?}"),
            }
        }
    }
}

/// Peel `....Value` / `....Formula` to range ref.
pub fn peel_range_prop(e: &VbaExpr) -> Option<(RangeRef, String)> {
    peel_range_prop_ctx(e, None)
}

pub fn peel_range_prop_ctx(
    e: &VbaExpr,
    event_target: Option<&str>,
) -> Option<(RangeRef, String)> {
    match e {
        VbaExpr::Member { base, field } => {
            let rr = peel_range_ctx(base, event_target)?;
            Some((rr, field.clone()))
        }
        _ => None,
    }
}

/// Peel Sheets/Worksheets/ActiveSheet/Range/Cells/Offset/Target chain to RangeRef.
pub fn peel_range(e: &VbaExpr) -> Option<RangeRef> {
    peel_range_ctx(e, None)
}

pub fn peel_range_ctx(e: &VbaExpr, event_target: Option<&str>) -> Option<RangeRef> {
    match e {
        VbaExpr::Name(n) if event_target.is_some_and(|t| n.eq_ignore_ascii_case(t)) => {
            Some(RangeRef {
                sheet: None,
                range: EraExpr::Call {
                    callee: "__eRange".into(),
                    args: vec![],
                },
                approx_active: false,
                event_local: true,
            })
        }
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Offset") && args.len() >= 2 => {
            let inner = peel_range_ctx(base, event_target)?;
            Some(RangeRef {
                sheet: inner.sheet,
                range: EraExpr::Call {
                    callee: if inner.event_local {
                        "__eOffset".into()
                    } else {
                        "__omOffset".into()
                    },
                    args: vec![
                        inner.range,
                        lower_vba_expr_ctx(&args[0], event_target),
                        lower_vba_expr_ctx(&args[1], event_target),
                    ],
                },
                approx_active: inner.approx_active,
                event_local: inner.event_local,
            })
        }
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Range") && args.len() == 1 => {
            let (sheet, approx) = peel_sheet(base);
            Some(RangeRef {
                sheet,
                range: lower_vba_expr_ctx(&args[0], event_target),
                approx_active: approx,
                event_local: false,
            })
        }
        VbaExpr::Call {
            callee,
            args,
        } if callee.eq_ignore_ascii_case("Range") && args.len() == 1 => Some(RangeRef {
            sheet: None,
            range: lower_vba_expr_ctx(&args[0], event_target),
            approx_active: true,
            event_local: false,
        }),
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Cells") && args.len() == 2 => {
            let (sheet, approx) = peel_sheet(base);
            Some(RangeRef {
                sheet,
                range: EraExpr::Call {
                    callee: "__eraCellsA1".into(),
                    args: args
                        .iter()
                        .map(|a| lower_vba_expr_ctx(a, event_target))
                        .collect(),
                },
                approx_active: approx,
                event_local: false,
            })
        }
        VbaExpr::Call {
            callee,
            args,
        } if callee.eq_ignore_ascii_case("Cells") && args.len() == 2 => Some(RangeRef {
            sheet: None,
            range: EraExpr::Call {
                callee: "__eraCellsA1".into(),
                args: args
                    .iter()
                    .map(|a| lower_vba_expr_ctx(a, event_target))
                    .collect(),
            },
            approx_active: true,
            event_local: false,
        }),
        _ => None,
    }
}

fn peel_sheet(e: &VbaExpr) -> (Option<EraExpr>, bool) {
    match e {
        VbaExpr::Call { callee, args }
            if (callee.eq_ignore_ascii_case("Sheets")
                || callee.eq_ignore_ascii_case("Worksheets"))
                && args.len() == 1 =>
        {
            (Some(lower_vba_expr(&args[0])), false)
        }
        VbaExpr::Name(n) if n.eq_ignore_ascii_case("ActiveSheet") => (None, true),
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Sheets") || method.eq_ignore_ascii_case("Worksheets")
        => {
            if let VbaExpr::Name(wb) = base.as_ref() {
                if wb.eq_ignore_ascii_case("ThisWorkbook") && args.len() == 1 {
                    return (Some(lower_vba_expr(&args[0])), false);
                }
            }
            if args.len() == 1 {
                (Some(lower_vba_expr(&args[0])), false)
            } else {
                (None, true)
            }
        }
        VbaExpr::Call { callee, args }
            if callee.eq_ignore_ascii_case("ThisWorkbook") =>
        {
            let _ = args;
            (None, true)
        }
        _ => (None, true),
    }
}

pub fn rewrite_assign_target(
    target: &VbaExpr,
    value: &VbaExpr,
    diags: &mut Vec<Diagnostic>,
) -> Option<EraStmt> {
    rewrite_assign_target_ctx(target, value, diags, None)
}

pub fn rewrite_assign_target_ctx(
    target: &VbaExpr,
    value: &VbaExpr,
    diags: &mut Vec<Diagnostic>,
    event_target: Option<&str>,
) -> Option<EraStmt> {
    if let Some(st) = crate::word::rewrite_word_assign(target, value, diags) {
        return Some(st);
    }
    if let Some((rr, prop)) = peel_range_prop_ctx(target, event_target) {
        if prop.eq_ignore_ascii_case("Value")
            || prop.eq_ignore_ascii_case("Value2")
            || prop.eq_ignore_ascii_case("Formula")
        {
            if rr.approx_active && !rr.event_local {
                diags.push(Diagnostic {
                    code: "W_APPROX_OM".into(),
                    message: "implicit ActiveSheet / bare Range → sheet(__active__)".into(),
                });
            }
            let sheet = if rr.event_local {
                Some(EraExpr::Name {
                    name: "__event__".into(),
                })
            } else {
                rr.sheet
            };
            return Some(EraStmt::OmSetValues {
                sheet,
                range: rr.range,
                value: lower_vba_expr_ctx(value, event_target),
                approx_active: rr.approx_active,
            });
        }
        diags.push(Diagnostic {
            code: "E_UNSUPPORTED_OM".into(),
            message: format!("unsupported range property {prop}"),
        });
        return Some(EraStmt::Stub {
            reason: "unsupported_om_prop".into(),
            text: format!("{target:?}"),
            code: "E_UNSUPPORTED_OM".into(),
        });
    }
    None
}

pub fn rewrite_side_effect(expr: &VbaExpr, diags: &mut Vec<Diagnostic>) -> Option<EraStmt> {
    // Phase F: UserForm.Show / frmX.Show → ui.openModal(formName)
    if let Some(form) = peel_form_show(expr) {
        diags.push(Diagnostic {
            code: "I_FORM_IR".into(),
            message: format!("Form.Show → ui.openModal(\"{form}\") — schema from FormIR"),
        });
        return Some(EraStmt::UiOpenModal { form_name: form });
    }
    // Phase G: Word InsertAfter / Delete
    if let Some(st) = crate::word::rewrite_word_side_effect(expr, diags) {
        return Some(st);
    }
    // ClearContents — VBA often omits () so it parses as Member
    let (base, is_clear) = match expr {
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("ClearContents") && args.is_empty() => (base.as_ref(), true),
        VbaExpr::Member { base, field }
            if field.eq_ignore_ascii_case("ClearContents") =>
        {
            (base.as_ref(), true)
        }
        _ => (expr, false),
    };
    if is_clear {
        if let Some(rr) = peel_range(base) {
            if rr.approx_active {
                diags.push(Diagnostic {
                    code: "W_APPROX_OM".into(),
                    message: "ClearContents on ActiveSheet-bound range".into(),
                });
            }
            return Some(EraStmt::OmClear {
                sheet: rr.sheet,
                range: rr.range,
                approx_active: rr.approx_active,
            });
        }
    }
    None
}

pub fn rewrite_call(
    callee: &str,
    args: &[VbaExpr],
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<EraStmt>> {
    let c = callee.to_ascii_lowercase();
    if c == "msgbox" {
        let text = args
            .first()
            .map(lower_vba_expr)
            .unwrap_or(EraExpr::LitStr {
                value: String::new(),
            });
        return Some(vec![EraStmt::UiMsgBox { text }]);
    }
    if c == "inputbox" {
        let prompt = args
            .first()
            .map(lower_vba_expr)
            .unwrap_or(EraExpr::LitStr {
                value: String::new(),
            });
        return Some(vec![EraStmt::UiInputBox {
            prompt,
            dest: None,
        }]);
    }
    if c == "createobject" || c == "getobject" {
        diags.push(Diagnostic {
            code: "E_CREATE_OBJECT".into(),
            message: format!("{callee}(...) blocked — no COM runtime"),
        });
        return Some(vec![EraStmt::Stub {
            reason: "host_interop".into(),
            text: format!("{callee}(...)"),
            code: "E_CREATE_OBJECT".into(),
        }]);
    }
    None
}

fn peel_form_show(expr: &VbaExpr) -> Option<String> {
    match expr {
        VbaExpr::Method {
            base,
            method,
            args,
        } if method.eq_ignore_ascii_case("Show") && args.is_empty() => {
            if let VbaExpr::Name(n) = base.as_ref() {
                return Some(n.clone());
            }
            None
        }
        VbaExpr::Member { base, field } if field.eq_ignore_ascii_case("Show") => {
            if let VbaExpr::Name(n) = base.as_ref() {
                return Some(n.clone());
            }
            None
        }
        _ => None,
    }
}

pub fn stmt_is_effectful(s: &EraStmt) -> bool {
    match s {
        EraStmt::OmSetValues { .. }
        | EraStmt::OmGetValues { .. }
        | EraStmt::OmClear { .. }
        | EraStmt::UiMsgBox { .. }
        | EraStmt::UiInputBox { .. }
        |         EraStmt::UiOpenModal { .. }
        | EraStmt::DocSetText { .. }
        | EraStmt::DocGetText { .. }
        | EraStmt::DocInsertAfter { .. }
        | EraStmt::DocClear { .. }
        | EraStmt::Call {
            effectful: true,
            ..
        } => true,
        EraStmt::RawTs { code, .. } => {
            code.contains("await")
                || code.contains("workbook")
                || code.contains("ui.")
                || code.contains("setValues")
                || code.contains("getValues")
        }
        EraStmt::ForRange { body, .. } => body.iter().any(stmt_is_effectful),
        EraStmt::If {
            then_body,
            else_body,
            ..
        } => then_body.iter().any(stmt_is_effectful) || else_body.iter().any(stmt_is_effectful),
        _ => false,
    }
}
