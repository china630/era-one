use crate::ir::{EraExpr, EraIrModule, EraProc, EraStmt, EraTy, ProcKind};
use crate::parse::{CaseArm, VbaExpr, VbaModuleAst, VbaProc, VbaStmt, VbaTy};

pub fn lower_module(ast: &VbaModuleAst) -> EraIrModule {
    let mut stubs = ast.top_stubs.clone();
    let procs = ast
        .procs
        .iter()
        .map(|p| lower_proc(p, &mut stubs))
        .collect();
    EraIrModule {
        name: ast.name.clone(),
        procs,
        stubs,
        diagnostics: vec![],
        events: vec![],
        udfs: vec![],
    }
}

fn lower_proc(p: &VbaProc, stubs: &mut Vec<String>) -> EraProc {
    let mut body = Vec::new();
    for s in &p.body {
        body.extend(lower_stmt(s, Some(&p.name), p.is_function, stubs));
    }
    EraProc {
        name: p.name.clone(),
        is_function: p.is_function,
        params: p
            .params
            .iter()
            .map(|(n, t)| (n.clone(), map_ty(t)))
            .collect(),
        ret_ty: p.ret_ty.as_ref().map(map_ty),
        body,
        export: p.export,
        is_async: false,
        kind: ProcKind::Sub,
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

fn lower_expr(e: &VbaExpr) -> EraExpr {
    match e {
        VbaExpr::LitInt(v) => EraExpr::LitInt { value: *v },
        VbaExpr::LitFloat(v) => EraExpr::LitFloat { value: *v },
        VbaExpr::LitStr(v) => EraExpr::LitStr { value: v.clone() },
        VbaExpr::LitBool(v) => EraExpr::LitBool { value: *v },
        VbaExpr::Name(n) => EraExpr::Name { name: n.clone() },
        VbaExpr::BinOp { op, left, right } => EraExpr::BinOp {
            op: op.clone(),
            left: Box::new(lower_expr(left)),
            right: Box::new(lower_expr(right)),
        },
        VbaExpr::UnaryOp { op, expr } => EraExpr::UnaryOp {
            op: op.clone(),
            expr: Box::new(lower_expr(expr)),
        },
        VbaExpr::Call { callee, args } => EraExpr::Call {
            callee: callee.clone(),
            args: args.iter().map(lower_expr).collect(),
        },
        VbaExpr::Member { .. } | VbaExpr::Method { .. } => EraExpr::OmPending {
            text: format!("{e:?}"),
        },
    }
}

fn lower_stmt(
    s: &VbaStmt,
    proc_name: Option<&str>,
    is_function: bool,
    stubs: &mut Vec<String>,
) -> Vec<EraStmt> {
    match s {
        VbaStmt::Dim { name, ty, init } => vec![EraStmt::Let {
            name: name.clone(),
            ty: map_ty(ty),
            init: init.as_ref().map(lower_expr),
        }],
        VbaStmt::DimList(items) => items
            .iter()
            .map(|(name, ty, init)| EraStmt::Let {
                name: name.clone(),
                ty: map_ty(ty),
                init: init.as_ref().map(lower_expr),
            })
            .collect(),
        VbaStmt::Assign { name, value } => {
            if is_function && proc_name.is_some_and(|p| p.eq_ignore_ascii_case(name)) {
                vec![EraStmt::Return {
                    value: Some(lower_expr(value)),
                }]
            } else {
                vec![EraStmt::Assign {
                    name: name.clone(),
                    value: lower_expr(value),
                }]
            }
        }
        VbaStmt::AssignTarget { target, value } => {
            stubs.push(format!("om_assign:{target:?}"));
            vec![EraStmt::Stub {
                reason: "om_needs_phase_c_map".into(),
                text: format!("{target:?} = {value:?}"),
                code: "E_OM_PENDING".into(),
            }]
        }
        VbaStmt::SideEffect(expr) => {
            stubs.push(format!("om_side:{expr:?}"));
            vec![EraStmt::Stub {
                reason: "om_needs_phase_c_map".into(),
                text: format!("{expr:?}"),
                code: "E_OM_PENDING".into(),
            }]
        }
        VbaStmt::For {
            var,
            from,
            to,
            body,
        } => {
            let mut b = Vec::new();
            for st in body {
                b.extend(lower_stmt(st, proc_name, is_function, stubs));
            }
            vec![EraStmt::ForRange {
                var: var.clone(),
                from: lower_expr(from),
                to: lower_expr(to),
                body: b,
            }]
        }
        VbaStmt::If {
            cond,
            then_body,
            else_body,
        } => {
            let mut t = Vec::new();
            for st in then_body {
                t.extend(lower_stmt(st, proc_name, is_function, stubs));
            }
            let mut e = Vec::new();
            for st in else_body {
                e.extend(lower_stmt(st, proc_name, is_function, stubs));
            }
            vec![EraStmt::If {
                cond: lower_expr(cond),
                then_body: t,
                else_body: e,
            }]
        }
        VbaStmt::Select { expr, arms } => {
            // Lower to if/else if chain
            let scrut = lower_expr(expr);
            let mut chain: Option<EraStmt> = None;
            // build from the end
            for (arm, body) in arms.iter().rev() {
                let mut b = Vec::new();
                for st in body {
                    b.extend(lower_stmt(st, proc_name, is_function, stubs));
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
                        let cond = EraExpr::BinOp {
                            op: op.clone(),
                            left: Box::new(scrut.clone()),
                            right: Box::new(lower_expr(rhs)),
                        };
                        chain = Some(EraStmt::If {
                            cond,
                            then_body: b,
                            else_body: chain.map(|c| vec![c]).unwrap_or_default(),
                        });
                    }
                    CaseArm::Equals(rhs) => {
                        let cond = EraExpr::BinOp {
                            op: "=".into(),
                            left: Box::new(scrut.clone()),
                            right: Box::new(lower_expr(rhs)),
                        };
                        chain = Some(EraStmt::If {
                            cond,
                            then_body: b,
                            else_body: chain.map(|c| vec![c]).unwrap_or_default(),
                        });
                    }
                }
            }
            chain.into_iter().collect()
        }
        VbaStmt::Call { callee, args } => vec![EraStmt::Call {
            callee: callee.clone(),
            args: args.iter().map(lower_expr).collect(),
            effectful: true,
            async_required: false,
        }],
        VbaStmt::Exit { kind } => {
            if kind.eq_ignore_ascii_case("Function") || kind.eq_ignore_ascii_case("Sub") {
                vec![EraStmt::Return { value: None }]
            } else {
                stubs.push(format!("Exit {kind}"));
                vec![EraStmt::Stub {
                    reason: "exit".into(),
                    text: format!("Exit {kind}"),
                    code: "W_EXIT".into(),
                }]
            }
        }
        VbaStmt::Stub { reason, text } => {
            stubs.push(format!("{reason}: {text}"));
            vec![EraStmt::Stub {
                reason: reason.clone(),
                text: text.clone(),
                code: "E_UNPARSED".into(),
            }]
        }
    }
}
