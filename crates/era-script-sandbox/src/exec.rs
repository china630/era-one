//! Execute EraIr statements against workbook / ui / doc hosts.

use crate::value::{Env, HostValue};
use crate::Sandbox;
use anyhow::{bail, Context, Result};
use era_vba_ast::{EraExpr, EraIrModule, EraProc, EraStmt, ProcKind};

#[derive(Debug, Default)]
pub struct SandboxResult {
    pub returned: Option<HostValue>,
    pub ops: u64,
}

/// Optional modal host: returns field values for FormIR (tests / UI).
pub type UiModalHost = Box<dyn FnMut(&str) -> Option<serde_json::Value> + Send>;

pub fn register_module(sb: &mut Sandbox, ir: &EraIrModule) -> Result<()> {
    sb.events.bind_from_module(ir);
    for p in &ir.procs {
        if p.kind == ProcKind::Udf || (p.is_function && p.export) {
            register_udf_from_proc(sb, p)?;
        }
    }
    Ok(())
}

pub fn run_module(sb: &mut Sandbox, ir: &EraIrModule, entry: &str) -> Result<SandboxResult> {
    register_module(sb, ir)?;
    run_proc(sb, ir, entry)
}

pub fn run_proc(sb: &mut Sandbox, ir: &EraIrModule, entry: &str) -> Result<SandboxResult> {
    let proc = ir
        .procs
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(entry))
        .with_context(|| format!("proc not found: {entry}"))?;
    let mut env = Env::new();
    for (name, _) in &proc.params {
        env.insert(name.clone(), HostValue::Null);
    }
    let mut ops = 0u64;
    let ret = exec_body(sb, ir, &proc.body, &mut env, &mut ops)?;
    Ok(SandboxResult {
        returned: ret,
        ops,
    })
}

/// Fire a bound sheet event (change / selectionChange).
pub fn fire_sheet_event(
    sb: &mut Sandbox,
    ir: &EraIrModule,
    sheet: &str,
    event: &str,
) -> Result<Option<SandboxResult>> {
    sb.events.bind_from_module(ir);
    let Some(handler) = sb.events.sheet_handler(sheet, event).map(|s| s.to_string()) else {
        return Ok(None);
    };
    Ok(Some(run_proc(sb, ir, &handler)?))
}

/// Fire workbook open / beforeClose.
pub fn fire_workbook_event(
    sb: &mut Sandbox,
    ir: &EraIrModule,
    event: &str,
) -> Result<Option<SandboxResult>> {
    sb.events.bind_from_module(ir);
    let Some(handler) = sb.events.workbook_handler(event).map(|s| s.to_string()) else {
        return Ok(None);
    };
    Ok(Some(run_proc(sb, ir, &handler)?))
}

fn register_udf_from_proc(sb: &mut Sandbox, proc: &EraProc) -> Result<()> {
    let name = proc.name.clone();
    let fn_name = name.clone();
    let body = proc.body.clone();
    let params: Vec<String> = proc.params.iter().map(|(n, _)| n.clone()).collect();
    // Capture-free: rebuild a tiny evaluator for numeric UDF.
    sb.udfs.register(&name, move |args: &[String]| {
        let mut env = Env::new();
        for (i, p) in params.iter().enumerate() {
            let v = args
                .get(i)
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);
            env.insert(p.clone(), HostValue::Number(v));
        }
        // Evaluate last Return or assign-to-name
        let mut last = HostValue::Null;
        for st in &body {
            match st {
                EraStmt::Return { value: Some(e) } => {
                    last = eval_expr_pure(e, &env).unwrap_or(HostValue::Null);
                }
                EraStmt::Assign { name: n, value } if n.eq_ignore_ascii_case(&fn_name) => {
                    last = eval_expr_pure(value, &env).unwrap_or(HostValue::Null);
                }
                EraStmt::Let {
                    name: n,
                    init: Some(e),
                    ..
                } => {
                    if let Ok(v) = eval_expr_pure(e, &env) {
                        env.insert(n.clone(), v);
                    }
                }
                EraStmt::Assign { name: n, value } => {
                    if let Ok(v) = eval_expr_pure(value, &env) {
                        env.insert(n.clone(), v);
                    }
                }
                _ => {}
            }
        }
        last.as_string()
    });
    Ok(())
}

fn eval_expr_pure(e: &EraExpr, env: &Env) -> Result<HostValue> {
    match e {
        EraExpr::LitInt { value } => Ok(HostValue::Number(*value as f64)),
        EraExpr::LitFloat { value } => Ok(HostValue::Number(*value)),
        EraExpr::LitStr { value } => Ok(HostValue::Str(value.clone())),
        EraExpr::LitBool { value } => Ok(HostValue::Bool(*value)),
        EraExpr::Name { name } => Ok(env.get(name).cloned().unwrap_or(HostValue::Null)),
        EraExpr::BinOp { op, left, right } => {
            let l = eval_expr_pure(left, env)?;
            let r = eval_expr_pure(right, env)?;
            bin_op(op, &l, &r)
        }
        EraExpr::UnaryOp { op, expr } => {
            let v = eval_expr_pure(expr, env)?;
            unary_op(op, &v)
        }
        EraExpr::Call { callee, args } => {
            let av: Result<Vec<_>> = args.iter().map(|a| eval_expr_pure(a, env)).collect();
            call_builtin(callee, &av?)
        }
        EraExpr::OmPending { text } => bail!("pending OM in UDF: {text}"),
    }
}

fn exec_body(
    sb: &mut Sandbox,
    ir: &EraIrModule,
    body: &[EraStmt],
    env: &mut Env,
    ops: &mut u64,
) -> Result<Option<HostValue>> {
    let mut ret = None;
    for st in body {
        bump(sb, ops)?;
        match st {
            EraStmt::Let { name, init, .. } => {
                let v = match init {
                    Some(e) => eval_expr(sb, e, env)?,
                    None => HostValue::Null,
                };
                env.insert(name.clone(), v);
            }
            EraStmt::Assign { name, value } => {
                let v = eval_expr(sb, value, env)?;
                env.insert(name.clone(), v);
            }
            EraStmt::Return { value } => {
                ret = match value {
                    Some(e) => Some(eval_expr(sb, e, env)?),
                    None => None,
                };
                break;
            }
            EraStmt::ForRange {
                var,
                from,
                to,
                body,
            } => {
                let a = eval_expr(sb, from, env)?.as_f64() as i64;
                let b = eval_expr(sb, to, env)?.as_f64() as i64;
                let mut i = a;
                let mut iters = 0u64;
                while i <= b {
                    bump(sb, ops)?;
                    iters += 1;
                    if iters > sb.limits.max_loop_iters {
                        bail!("sandbox: max_loop_iters exceeded");
                    }
                    env.insert(var.clone(), HostValue::Number(i as f64));
                    if let Some(r) = exec_body(sb, ir, body, env, ops)? {
                        return Ok(Some(r));
                    }
                    i += 1;
                }
            }
            EraStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let c = eval_expr(sb, cond, env)?.as_bool();
                let branch = if c { then_body } else { else_body };
                if let Some(r) = exec_body(sb, ir, branch, env, ops)? {
                    return Ok(Some(r));
                }
            }
            EraStmt::Call {
                callee,
                args,
                ..
            } => {
                // Local Sub call
                if let Some(p) = ir.procs.iter().find(|p| p.name.eq_ignore_ascii_case(callee)) {
                    let mut child = Env::new();
                    for (i, (pname, _)) in p.params.iter().enumerate() {
                        let v = args
                            .get(i)
                            .map(|e| eval_expr(sb, e, env))
                            .transpose()?
                            .unwrap_or(HostValue::Null);
                        child.insert(pname.clone(), v);
                    }
                    let _ = exec_body(sb, ir, &p.body, &mut child, ops)?;
                } else if callee.eq_ignore_ascii_case("msgbox") {
                    let t = args
                        .first()
                        .map(|e| eval_expr(sb, e, env))
                        .transpose()?
                        .unwrap_or(HostValue::Null);
                    sb.msg_log.push(t.as_string());
                }
            }
            EraStmt::Stub { .. } => {}
            EraStmt::OmSetValues {
                sheet,
                range,
                value,
                ..
            } => {
                let addr = eval_expr(sb, range, env)?.as_string();
                let val = eval_expr(sb, value, env)?;
                with_sheet(sb, sheet.as_ref(), env, |sb, env| {
                    set_range_values(sb, &addr, &val, env)
                })?;
            }
            EraStmt::OmGetValues {
                sheet,
                range,
                dest,
                ..
            } => {
                let addr = eval_expr(sb, range, env)?.as_string();
                let got = with_sheet(sb, sheet.as_ref(), env, |sb, _| {
                    Ok(get_range_values(sb, &addr))
                })?;
                if let Some(d) = dest {
                    env.insert(d.clone(), got);
                }
            }
            EraStmt::OmClear { sheet, range, .. } => {
                let addr = eval_expr(sb, range, env)?.as_string();
                with_sheet(sb, sheet.as_ref(), env, |sb, _| {
                    clear_range(sb, &addr);
                    Ok(())
                })?;
            }
            EraStmt::UiMsgBox { text } => {
                let t = eval_expr(sb, text, env)?;
                sb.msg_log.push(t.as_string());
            }
            EraStmt::UiInputBox { prompt, dest } => {
                let _ = eval_expr(sb, prompt, env)?;
                // Headless: empty string
                if let Some(d) = dest {
                    env.insert(d.clone(), HostValue::Str(String::new()));
                }
            }
            EraStmt::UiOpenModal { form_name } => {
                sb.modal_log.push(form_name.clone());
                if !sb.forms.contains_key(form_name) {
                    // Honesty: host may open by name without preloaded schema (warn via log).
                    sb.msg_log
                        .push(format!("openModal:{form_name}:schema_pending"));
                }
            }
            EraStmt::DocSetText { target, text, .. } => {
                let t = eval_expr(sb, text, env)?.as_string();
                apply_doc_set(sb, target, env, &t, false)?;
            }
            EraStmt::DocGetText { target, dest, .. } => {
                let got = doc_get(sb, target, env)?;
                if let Some(d) = dest {
                    env.insert(d.clone(), HostValue::Str(got));
                }
            }
            EraStmt::DocInsertAfter { target, text, .. } => {
                let t = eval_expr(sb, text, env)?.as_string();
                apply_doc_set(sb, target, env, &t, true)?;
            }
            EraStmt::DocClear { target, .. } => {
                apply_doc_set(sb, target, env, "", false)?;
            }
            EraStmt::RawTs { .. } => {
                // Not executed in IR host (emit-only / LLM path).
            }
        }
    }
    Ok(ret)
}

fn apply_doc_set(
    sb: &mut Sandbox,
    target: &EraExpr,
    env: &Env,
    text: &str,
    insert_after: bool,
) -> Result<()> {
    let key = match target {
        EraExpr::Name { name } => name.as_str(),
        EraExpr::Call { callee, .. } if callee.contains("docRange") || callee.contains("Range") => {
            "__doc_range__"
        }
        _ => "__doc_content__",
    };
    match key {
        "__doc_selection__" => {
            if insert_after {
                sb.doc_selection.push_str(text);
            } else {
                sb.doc_selection = text.to_string();
            }
        }
        _ => {
            if insert_after {
                sb.doc_content.push_str(text);
            } else {
                sb.doc_content = text.to_string();
            }
        }
    }
    let _ = env;
    Ok(())
}

fn doc_get(sb: &Sandbox, target: &EraExpr, _env: &Env) -> Result<String> {
    match target {
        EraExpr::Name { name } if name.contains("selection") => Ok(sb.doc_selection.clone()),
        _ => Ok(sb.doc_content.clone()),
    }
}

fn with_sheet<T>(
    sb: &mut Sandbox,
    sheet_expr: Option<&EraExpr>,
    env: &Env,
    f: impl FnOnce(&mut Sandbox, &Env) -> Result<T>,
) -> Result<T> {
    let prev = sb.sheet.active_sheet;
    if let Some(e) = sheet_expr {
        match e {
            EraExpr::Name { name } if name == "__event__" || name == "__active__" => {}
            other => {
                let name = eval_expr(sb, other, env)?.as_string();
                ensure_sheet_named(&mut sb.sheet, &name);
                if let Some(idx) = sb
                    .sheet
                    .sheets
                    .iter()
                    .position(|t| t.name.eq_ignore_ascii_case(&name))
                {
                    sb.sheet.switch_sheet(idx);
                }
            }
        }
    }
    let out = f(sb, env);
    sb.sheet.switch_sheet(prev);
    out
}

fn ensure_sheet_named(sheet: &mut era_tables_core::EratSheet, name: &str) {
    sheet.normalize_tabs();
    if sheet
        .sheets
        .iter()
        .any(|t| t.name.eq_ignore_ascii_case(name))
    {
        return;
    }
    sheet.add_sheet(name);
}

fn set_range_values(sb: &mut Sandbox, addr: &str, val: &HostValue, _env: &Env) -> Result<()> {
    let cells = expand_a1(addr);
    match val {
        HostValue::Array2d(rows) => {
            for (ri, row) in rows.iter().enumerate() {
                for (ci, cell) in row.iter().enumerate() {
                    if let Some(a) = cells.get(ri * row.len() + ci).or_else(|| {
                        // single-column read path
                        if row.len() == 1 {
                            cells.get(ri)
                        } else {
                            None
                        }
                    }) {
                        sb.sheet.set_cell(a, cell.display_cell(), "");
                    } else if cells.len() == 1 && ri == 0 && ci == 0 {
                        sb.sheet.set_cell(&cells[0], cell.display_cell(), "");
                    }
                }
            }
        }
        other => {
            for a in &cells {
                sb.sheet.set_cell(a, other.display_cell(), "");
            }
        }
    }
    Ok(())
}

fn get_range_values(sb: &Sandbox, addr: &str) -> HostValue {
    let cells = expand_a1(addr);
    if cells.len() <= 1 {
        let a = cells.first().map(|s| s.as_str()).unwrap_or("A1");
        let v = sb
            .sheet
            .cells
            .get(a)
            .map(|c| c.value.clone())
            .unwrap_or_default();
        if let Ok(n) = v.parse::<f64>() {
            return HostValue::Number(n);
        }
        return HostValue::Str(v);
    }
    // Column-major VBA Value for single column → Nx1
    let mut rows = Vec::new();
    for a in &cells {
        let v = sb
            .sheet
            .cells
            .get(a)
            .map(|c| c.value.clone())
            .unwrap_or_default();
        let hv = if let Ok(n) = v.parse::<f64>() {
            HostValue::Number(n)
        } else {
            HostValue::Str(v)
        };
        rows.push(vec![hv]);
    }
    HostValue::Array2d(rows)
}

fn clear_range(sb: &mut Sandbox, addr: &str) {
    for a in expand_a1(addr) {
        sb.sheet.set_cell(&a, "", "");
    }
}

fn eval_expr(sb: &mut Sandbox, e: &EraExpr, env: &Env) -> Result<HostValue> {
    match e {
        EraExpr::LitInt { value } => Ok(HostValue::Number(*value as f64)),
        EraExpr::LitFloat { value } => Ok(HostValue::Number(*value)),
        EraExpr::LitStr { value } => Ok(HostValue::Str(value.clone())),
        EraExpr::LitBool { value } => Ok(HostValue::Bool(*value)),
        EraExpr::Name { name } => {
            if let Some(v) = env.get(name) {
                return Ok(v.clone());
            }
            // VBA array index: v(i, 1) lowered may be Call
            Ok(HostValue::Null)
        }
        EraExpr::BinOp { op, left, right } => {
            let l = eval_expr(sb, left, env)?;
            let r = eval_expr(sb, right, env)?;
            bin_op(op, &l, &r)
        }
        EraExpr::UnaryOp { op, expr } => {
            let v = eval_expr(sb, expr, env)?;
            unary_op(op, &v)
        }
        EraExpr::Call { callee, args } => {
            // Array index: name(i, j) where name is Array2d in env
            if let Some(HostValue::Array2d(rows)) = env.get(callee) {
                let i = args
                    .first()
                    .map(|a| eval_expr(sb, a, env))
                    .transpose()?
                    .map(|v| v.as_f64() as usize)
                    .unwrap_or(1);
                let j = args
                    .get(1)
                    .map(|a| eval_expr(sb, a, env))
                    .transpose()?
                    .map(|v| v.as_f64() as usize)
                    .unwrap_or(1);
                let r = i.saturating_sub(1);
                let c = j.saturating_sub(1);
                return Ok(rows
                    .get(r)
                    .and_then(|row| row.get(c))
                    .cloned()
                    .unwrap_or(HostValue::Null));
            }
            let av: Result<Vec<_>> = args.iter().map(|a| eval_expr(sb, a, env)).collect();
            let av = av?;
            if callee.eq_ignore_ascii_case("CStr") || callee.eq_ignore_ascii_case("Str") {
                return Ok(HostValue::Str(
                    av.first().map(|v| v.as_string()).unwrap_or_default(),
                ));
            }
            if callee.eq_ignore_ascii_case("String") && av.len() >= 2 {
                // String(i) concat path from emit — treat as Str of first
                return Ok(HostValue::Str(av[0].as_string()));
            }
            call_builtin(callee, &av)
        }
        EraExpr::OmPending { text } => bail!("pending OM: {text}"),
    }
}

fn bin_op(op: &str, l: &HostValue, r: &HostValue) -> Result<HostValue> {
    let o = op.trim();
    // String concat
    if o == "&" || o == "+" && (matches!(l, HostValue::Str(_)) || matches!(r, HostValue::Str(_))) {
        if o == "&" || matches!(l, HostValue::Str(_)) || matches!(r, HostValue::Str(_)) {
            if o == "&" {
                return Ok(HostValue::Str(format!("{}{}", l.as_string(), r.as_string())));
            }
        }
    }
    if o == "&" {
        return Ok(HostValue::Str(format!("{}{}", l.as_string(), r.as_string())));
    }
    let a = l.as_f64();
    let b = r.as_f64();
    Ok(match o {
        "+" => HostValue::Number(a + b),
        "-" => HostValue::Number(a - b),
        "*" => HostValue::Number(a * b),
        "/" => HostValue::Number(if b == 0.0 { 0.0 } else { a / b }),
        "\\" => HostValue::Number((a as i64 / b as i64) as f64),
        "mod" | "Mod" => HostValue::Number((a as i64 % b as i64) as f64),
        "=" | "==" => HostValue::Bool((a - b).abs() < 1e-9 || l.as_string() == r.as_string()),
        "<>" | "!=" => HostValue::Bool(l.as_string() != r.as_string()),
        "<" => HostValue::Bool(a < b),
        "<=" => HostValue::Bool(a <= b),
        ">" => HostValue::Bool(a > b),
        ">=" => HostValue::Bool(a >= b),
        "and" | "And" => HostValue::Bool(l.as_bool() && r.as_bool()),
        "or" | "Or" => HostValue::Bool(l.as_bool() || r.as_bool()),
        _ => {
            // emit uses + for string concat of "A" & i → (String("A") + String(i))
            if o == "+" {
                HostValue::Str(format!("{}{}", l.as_string(), r.as_string()))
            } else {
                bail!("unsupported binop {o}")
            }
        }
    })
}

fn unary_op(op: &str, v: &HostValue) -> Result<HostValue> {
    match op {
        "-" => Ok(HostValue::Number(-v.as_f64())),
        "not" | "Not" => Ok(HostValue::Bool(!v.as_bool())),
        _ => bail!("unsupported unary {op}"),
    }
}

fn call_builtin(callee: &str, args: &[HostValue]) -> Result<HostValue> {
    let c = callee.to_ascii_lowercase();
    match c.as_str() {
        "abs" => Ok(HostValue::Number(args.first().map(|v| v.as_f64().abs()).unwrap_or(0.0))),
        "int" => Ok(HostValue::Number(args.first().map(|v| v.as_f64().floor()).unwrap_or(0.0))),
        "len" | "__eralen" => Ok(HostValue::Number(
            args.first().map(|v| v.as_string().len() as f64).unwrap_or(0.0),
        )),
        "cstr" | "str" | "string" => Ok(HostValue::Str(
            args.first().map(|v| v.as_string()).unwrap_or_default(),
        )),
        "val" | "cdbl" => Ok(HostValue::Number(args.first().map(|v| v.as_f64()).unwrap_or(0.0))),
        "__eracellsa1" => {
            let row = args.first().map(|v| v.as_f64() as u32).unwrap_or(1).max(1);
            let col = args.get(1).map(|v| v.as_f64() as u32).unwrap_or(1).max(1);
            Ok(HostValue::Str(format!("{}{}", col_name(col), row)))
        }
        "__eraucase" => Ok(HostValue::Str(
            args.first().map(|v| v.as_string().to_ascii_uppercase()).unwrap_or_default(),
        )),
        "__eralcase" => Ok(HostValue::Str(
            args.first().map(|v| v.as_string().to_ascii_lowercase()).unwrap_or_default(),
        )),
        _ => Ok(HostValue::Null),
    }
}

fn bump(sb: &Sandbox, ops: &mut u64) -> Result<()> {
    *ops += 1;
    if *ops > sb.limits.max_ops {
        bail!("sandbox: max_ops exceeded");
    }
    Ok(())
}

/// Expand A1 / A1:B2 / A1:A10 into cell addresses (row-major).
pub fn expand_a1(addr: &str) -> Vec<String> {
    let addr = addr.trim();
    if addr.is_empty() {
        return vec!["A1".into()];
    }
    if let Some((a, b)) = addr.split_once(':') {
        let (c1, r1) = parse_a1(a.trim());
        let (c2, r2) = parse_a1(b.trim());
        let mut out = Vec::new();
        for r in r1.min(r2)..=r1.max(r2) {
            for c in c1.min(c2)..=c1.max(c2) {
                out.push(format!("{}{}", col_name(c), r));
            }
        }
        return out;
    }
    vec![normalize_a1(addr)]
}

fn normalize_a1(addr: &str) -> String {
    let (c, r) = parse_a1(addr);
    format!("{}{}", col_name(c), r)
}

fn parse_a1(addr: &str) -> (u32, u32) {
    let mut cols = String::new();
    let mut rows = String::new();
    for ch in addr.chars() {
        if ch.is_ascii_alphabetic() {
            cols.push(ch.to_ascii_uppercase());
        } else if ch.is_ascii_digit() {
            rows.push(ch);
        }
    }
    let c = col_index(&cols).unwrap_or(1);
    let r = rows.parse().unwrap_or(1);
    (c, r)
}

fn col_index(s: &str) -> Option<u32> {
    if s.is_empty() {
        return None;
    }
    let mut n = 0u32;
    for ch in s.chars() {
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        n = n * 26 + (ch.to_ascii_uppercase() as u32 - b'A' as u32 + 1);
    }
    Some(n)
}

fn col_name(mut n: u32) -> String {
    if n == 0 {
        return "A".into();
    }
    let mut s = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        s.push(b'A' + rem as u8);
        n = (n - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

#[cfg(test)]
mod a1_tests {
    use super::*;

    #[test]
    fn expand_column() {
        let v = expand_a1("A1:A3");
        assert_eq!(v, vec!["A1", "A2", "A3"]);
    }

    #[test]
    fn expand_block() {
        let v = expand_a1("A1:B2");
        assert_eq!(v, vec!["A1", "B1", "A2", "B2"]);
    }
}
