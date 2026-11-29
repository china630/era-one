use era_vba_ast::{
    EraExpr, EraIrModule, EraProc, EraStmt, EraTy, ProcKind, VbaModuleAst, VbaProc, VbaStmt, VbaTy,
};
use serde::{Deserialize, Serialize};

use crate::events::{event_bind_for, event_handler_name, event_target_param, proc_kind, udf_decl_for};
use crate::rewrite::{
    lower_vba_expr_ctx, peel_range_prop_ctx, rewrite_assign_target_ctx, rewrite_call,
    rewrite_side_effect, stmt_is_effectful, Diagnostic,
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coverage {
    pub loc_total: usize,
    pub loc_resolved: usize,
    pub loc_error: usize,
    pub loc_approx: usize,
}

impl Coverage {
    pub fn pct(&self) -> f64 {
        if self.loc_total == 0 {
            return 100.0;
        }
        (self.loc_resolved as f64) * 100.0 / (self.loc_total as f64)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LowerOutput {
    pub ir: EraIrModule,
    pub coverage: Coverage,
    pub diagnostics: Vec<DiagnosticDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticDto {
    pub code: String,
    pub message: String,
}

pub fn lower_module_eom(ast: &VbaModuleAst) -> LowerOutput {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let mut stubs = ast.top_stubs.clone();
    for s in &ast.top_stubs {
        if s.contains("Declare") {
            diags.push(Diagnostic {
                code: "E_WIN32_DECLARE".into(),
                message: s.clone(),
            });
        }
    }
    let mut coverage = Coverage::default();
    let mut events = Vec::new();
    let mut udfs = Vec::new();
    let procs: Vec<EraProc> = ast
        .procs
        .iter()
        .map(|p| {
            if let Some(bind) = event_bind_for(p) {
                if bind.sheet.is_none() && bind.source == "sheet" {
                    diags.push(Diagnostic {
                        code: "W_APPROX_OM".into(),
                        message: format!(
                            "{} bound to sheet(\"__active__\") — sheet module name unknown",
                            p.name
                        ),
                    });
                }
                events.push(bind);
            }
            if let Some(u) = udf_decl_for(p) {
                udfs.push(u);
            }
            lower_proc(p, &mut stubs, &mut diags, &mut coverage)
        })
        .collect();

    let diag_strings: Vec<String> = diags
        .iter()
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect();
    let dto: Vec<DiagnosticDto> = diags
        .iter()
        .map(|d| DiagnosticDto {
            code: d.code.clone(),
            message: d.message.clone(),
        })
        .collect();

    LowerOutput {
        ir: EraIrModule {
            name: ast.name.clone(),
            procs,
            stubs,
            diagnostics: diag_strings,
            events,
            udfs,
        },
        coverage,
        diagnostics: dto,
    }
}

fn lower_proc(
    p: &VbaProc,
    stubs: &mut Vec<String>,
    diags: &mut Vec<Diagnostic>,
    coverage: &mut Coverage,
) -> EraProc {
    let kind = proc_kind(p);
    let event_target = if kind == ProcKind::Event {
        event_target_param(p)
    } else {
        None
    };
    let mut body = Vec::new();
    for s in &p.body {
        body.extend(lower_stmt(
            s,
            Some(&p.name),
            p.is_function,
            event_target,
            stubs,
            diags,
            coverage,
        ));
    }
    let is_async = body.iter().any(stmt_is_effectful);
    let name = if kind == ProcKind::Event {
        event_handler_name(&p.name)
    } else {
        p.name.clone()
    };
    EraProc {
        name,
        is_function: p.is_function,
        params: if kind == ProcKind::Event {
            // Handler signature is (e) — emit owns the shape; drop VBA Target param.
            vec![]
        } else {
            p.params
                .iter()
                .map(|(n, t)| (n.clone(), map_ty(t)))
                .collect()
        },
        ret_ty: p.ret_ty.as_ref().map(map_ty),
        body,
        export: matches!(kind, ProcKind::Udf | ProcKind::Sub) && p.export,
        is_async,
        kind,
    }
}

fn map_ty(t: &VbaTy) -> EraTy {
    match t {
        VbaTy::Number => EraTy::Number,
        VbaTy::String => EraTy::String,
        VbaTy::Bool => EraTy::Bool,
        VbaTy::Variant | VbaTy::Unknown(_) => EraTy::Unknown,
    }
}

fn bump_resolved(c: &mut Coverage) {
    c.loc_total += 1;
    c.loc_resolved += 1;
}
fn bump_error(c: &mut Coverage) {
    c.loc_total += 1;
    c.loc_error += 1;
}
fn bump_approx(c: &mut Coverage) {
    c.loc_total += 1;
    c.loc_resolved += 1;
    c.loc_approx += 1;
}

fn lower_stmt(
    s: &VbaStmt,
    proc_name: Option<&str>,
    is_function: bool,
    event_target: Option<&str>,
    stubs: &mut Vec<String>,
    diags: &mut Vec<Diagnostic>,
    coverage: &mut Coverage,
) -> Vec<EraStmt> {
    let lx = |e: &era_vba_ast::VbaExpr| lower_vba_expr_ctx(e, event_target);
    match s {
        VbaStmt::Dim { name, ty, init } => {
            bump_resolved(coverage);
            vec![EraStmt::Let {
                name: name.clone(),
                ty: map_ty(ty),
                init: init.as_ref().map(lx),
            }]
        }
        VbaStmt::DimList(items) => items
            .iter()
            .map(|(name, ty, init)| {
                bump_resolved(coverage);
                EraStmt::Let {
                    name: name.clone(),
                    ty: map_ty(ty),
                    init: init.as_ref().map(lx),
                }
            })
            .collect(),
        VbaStmt::Assign { name, value } => {
            if is_function && proc_name.is_some_and(|p| p.eq_ignore_ascii_case(name)) {
                bump_resolved(coverage);
                return vec![EraStmt::Return {
                    value: Some(lx(value)),
                }];
            }
            if let Some((dt, _prop)) = crate::word::peel_doc_text_prop(value) {
                if dt.approx_active {
                    bump_approx(coverage);
                } else {
                    bump_resolved(coverage);
                }
                return vec![EraStmt::DocGetText {
                    target: dt.target,
                    approx_active: dt.approx_active,
                    dest: Some(name.clone()),
                }];
            }
            if let Some((rr, prop)) = peel_range_prop_ctx(value, event_target) {
                if prop.eq_ignore_ascii_case("Value") || prop.eq_ignore_ascii_case("Value2") {
                    if rr.event_local {
                        bump_resolved(coverage);
                        return vec![EraStmt::OmGetValues {
                            sheet: Some(EraExpr::Name {
                                name: "__event__".into(),
                            }),
                            range: rr.range,
                            approx_active: false,
                            dest: Some(name.clone()),
                        }];
                    }
                    if rr.approx_active {
                        bump_approx(coverage);
                        diags.push(Diagnostic {
                            code: "W_APPROX_OM".into(),
                            message: "read via ActiveSheet/bare Range".into(),
                        });
                    } else {
                        bump_resolved(coverage);
                    }
                    return vec![EraStmt::OmGetValues {
                        sheet: rr.sheet,
                        range: rr.range,
                        approx_active: rr.approx_active,
                        dest: Some(name.clone()),
                    }];
                }
            }
            bump_resolved(coverage);
            vec![EraStmt::Assign {
                name: name.clone(),
                value: lx(value),
            }]
        }
        VbaStmt::AssignTarget { target, value } => {
            if let Some(st) = rewrite_assign_target_ctx(target, value, diags, event_target) {
                if matches!(&st, EraStmt::Stub { code, .. } if code.starts_with('E')) {
                    bump_error(coverage);
                } else if matches!(
                    &st,
                    EraStmt::OmSetValues {
                        approx_active: true,
                        ..
                    } | EraStmt::DocSetText {
                        approx_active: true,
                        ..
                    } | EraStmt::DocInsertAfter {
                        approx_active: true,
                        ..
                    }
                ) {
                    bump_approx(coverage);
                } else {
                    bump_resolved(coverage);
                }
                return vec![st];
            }
            bump_error(coverage);
            stubs.push(format!("unmapped_assign:{target:?}"));
            vec![EraStmt::Stub {
                reason: "unmapped_om_assign".into(),
                text: format!("{target:?}"),
                code: "E_UNSUPPORTED_OM".into(),
            }]
        }
        VbaStmt::SideEffect(expr) => {
            if let Some(st) = rewrite_side_effect(expr, diags) {
                if matches!(
                    &st,
                    EraStmt::OmClear {
                        approx_active: true,
                        ..
                    }
                ) {
                    bump_approx(coverage);
                } else {
                    bump_resolved(coverage);
                }
                return vec![st];
            }
            bump_error(coverage);
            vec![EraStmt::Stub {
                reason: "unmapped_side_effect".into(),
                text: format!("{expr:?}"),
                code: "E_UNSUPPORTED_OM".into(),
            }]
        }
        VbaStmt::For {
            var,
            from,
            to,
            body,
        } => {
            bump_resolved(coverage);
            let mut b = Vec::new();
            for st in body {
                b.extend(lower_stmt(
                    st,
                    proc_name,
                    is_function,
                    event_target,
                    stubs,
                    diags,
                    coverage,
                ));
            }
            vec![EraStmt::ForRange {
                var: var.clone(),
                from: lx(from),
                to: lx(to),
                body: b,
            }]
        }
        VbaStmt::If {
            cond,
            then_body,
            else_body,
        } => {
            bump_resolved(coverage);
            let mut t = Vec::new();
            for st in then_body {
                t.extend(lower_stmt(
                    st,
                    proc_name,
                    is_function,
                    event_target,
                    stubs,
                    diags,
                    coverage,
                ));
            }
            let mut e = Vec::new();
            for st in else_body {
                e.extend(lower_stmt(
                    st,
                    proc_name,
                    is_function,
                    event_target,
                    stubs,
                    diags,
                    coverage,
                ));
            }
            vec![EraStmt::If {
                cond: lx(cond),
                then_body: t,
                else_body: e,
            }]
        }
        VbaStmt::Select { expr, arms } => {
            bump_resolved(coverage);
            use era_vba_ast::parse::CaseArm;
            let scrut = lx(expr);
            let mut chain: Option<EraStmt> = None;
            for (arm, body) in arms.iter().rev() {
                let mut b = Vec::new();
                for st in body {
                    b.extend(lower_stmt(
                        st,
                        proc_name,
                        is_function,
                        event_target,
                        stubs,
                        diags,
                        coverage,
                    ));
                }
                match arm {
                    CaseArm::Else => {
                        chain = Some(EraStmt::If {
                            cond: EraExpr::LitBool { value: true },
                            then_body: b,
                            else_body: chain.map(|c| vec![c]).unwrap_or_default(),
                        });
                    }
                    CaseArm::Compare { op, expr: rhs } => {
                        chain = Some(EraStmt::If {
                            cond: EraExpr::BinOp {
                                op: op.clone(),
                                left: Box::new(scrut.clone()),
                                right: Box::new(lx(rhs)),
                            },
                            then_body: b,
                            else_body: chain.map(|c| vec![c]).unwrap_or_default(),
                        });
                    }
                    CaseArm::Equals(rhs) => {
                        chain = Some(EraStmt::If {
                            cond: EraExpr::BinOp {
                                op: "=".into(),
                                left: Box::new(scrut.clone()),
                                right: Box::new(lx(rhs)),
                            },
                            then_body: b,
                            else_body: chain.map(|c| vec![c]).unwrap_or_default(),
                        });
                    }
                }
            }
            chain.into_iter().collect()
        }
        VbaStmt::Call { callee, args } => {
            if let Some(sts) = rewrite_call(callee, args, diags) {
                for st in &sts {
                    if matches!(st, EraStmt::Stub { code, .. } if code.starts_with('E')) {
                        bump_error(coverage);
                    } else {
                        bump_resolved(coverage);
                    }
                }
                return sts;
            }
            bump_resolved(coverage);
            vec![EraStmt::Call {
                callee: callee.clone(),
                args: args.iter().map(lx).collect(),
                effectful: true,
                async_required: false,
            }]
        }
        VbaStmt::Exit { kind } => {
            bump_resolved(coverage);
            if kind.eq_ignore_ascii_case("Function") || kind.eq_ignore_ascii_case("Sub") {
                vec![EraStmt::Return { value: None }]
            } else {
                vec![EraStmt::Stub {
                    reason: "exit".into(),
                    text: format!("Exit {kind}"),
                    code: "W_EXIT".into(),
                }]
            }
        }
        VbaStmt::Stub { reason, text } => {
            let code = if reason == "host_interop" {
                if text.to_ascii_lowercase().contains("createobject") {
                    "E_CREATE_OBJECT"
                } else {
                    "E_WIN32_DECLARE"
                }
            } else {
                "E_UNPARSED"
            };
            if code.starts_with('E') {
                bump_error(coverage);
            } else {
                bump_resolved(coverage);
            }
            diags.push(Diagnostic {
                code: code.into(),
                message: text.clone(),
            });
            stubs.push(format!("{reason}: {text}"));
            vec![EraStmt::Stub {
                reason: reason.clone(),
                text: text.clone(),
                code: code.into(),
            }]
        }
    }
}
