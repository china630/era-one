use std::collections::HashMap;

use crate::model::EratSheet;

const ERR_CIRC: &str = "#CIRC!";
const ERR_VALUE: &str = "#VALUE!";
const ERR_NA: &str = "#N/A";
const ERR_DIV0: &str = "#DIV/0!";
const ERR_NAME: &str = "#NAME?";

const EPOCH_YEAR: i32 = 1899;
const EPOCH_MONTH: u32 = 12;
const EPOCH_DAY: u32 = 30;

fn col_row(addr: &str) -> Option<(u32, u32)> {
    let addr = addr.trim().to_uppercase();
    let mut cols = 0u32;
    let mut i = 0;
    let bytes = addr.as_bytes();
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        if i >= 8 {
            return None;
        }
        cols = cols
            .checked_mul(26)?
            .checked_add((bytes[i] - b'A' + 1) as u32)?;
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let row: u32 = addr[i..].parse().ok()?;
    if cols == 0 || row == 0 {
        return None;
    }
    Some((cols, row))
}

fn addr_of(col: u32, row: u32) -> String {
    let mut n = col;
    let mut s = String::new();
    while n > 0 {
        let rem = ((n - 1) % 26) as u8;
        s.insert(0, (b'A' + rem) as char);
        n = (n - 1) / 26;
    }
    format!("{s}{row}")
}

fn is_leap_year(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn date_to_serial(y: i32, m: u32, d: u32) -> Option<f64> {
    if m < 1 || m > 12 || d < 1 || d > days_in_month(y, m) {
        return None;
    }
    let mut days: i64 = 0;
    for year in EPOCH_YEAR..y {
        days += if is_leap_year(year) { 366 } else { 365 };
    }
    for month in 1..m {
        days += days_in_month(y, month) as i64;
    }
    days += d as i64;
    let epoch_days = {
        let mut ed: i64 = 0;
        for year in EPOCH_YEAR..1899 {
            ed += if is_leap_year(year) { 366 } else { 365 };
        }
        for month in 1..EPOCH_MONTH {
            ed += days_in_month(1899, month) as i64;
        }
        ed += EPOCH_DAY as i64;
        ed
    };
    Some((days - epoch_days) as f64)
}

fn serial_to_ymd(serial: f64) -> Option<(i32, u32, u32)> {
    let mut remaining = serial.floor() as i64;
    let mut y = EPOCH_YEAR;
    loop {
        let diy = if is_leap_year(y) { 366 } else { 365 };
        if remaining < diy {
            break;
        }
        remaining -= diy;
        y += 1;
    }
    let mut m = 1u32;
    loop {
        let dim = days_in_month(y, m) as i64;
        if remaining < dim {
            break;
        }
        remaining -= dim;
        m += 1;
    }
    Some((y, m, remaining as u32 + 1))
}

fn excel_today_serial() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs as f64 / 86400.0;
    days - 25569.0
}

fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if is_error(t) {
        return None;
    }
    t.parse::<f64>().ok()
}

fn is_error(s: &str) -> bool {
    s.starts_with('#')
}

fn format_num(v: f64) -> String {
    if !v.is_finite() {
        return ERR_VALUE.into();
    }
    if (v - v.round()).abs() < 1e-9 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v}");
        if s.len() > 15 {
            format!("{v:.10}")
        } else {
            s
        }
    }
}

struct EvalCtx<'a> {
    sheet: &'a EratSheet,
    cache: HashMap<String, String>,
    stack: Vec<String>,
    #[cfg(feature = "script-udf")]
    udfs: Option<&'a crate::udf::UdfRegistry>,
}

impl<'a> EvalCtx<'a> {
    fn cell_value(&mut self, addr: &str) -> String {
        self.eval_cell(&addr.trim().to_uppercase())
    }

    fn eval_cell(&mut self, key: &str) -> String {
        if self.stack.iter().any(|s| s == key) {
            return ERR_CIRC.into();
        }
        if let Some(v) = self.cache.get(key) {
            return v.clone();
        }
        self.stack.push(key.to_string());
        let result = match self.sheet.cells.get(key) {
            Some(c) if !c.formula.is_empty() => self.eval_formula(&c.formula),
            Some(c) => c.value.clone(),
            None => String::new(),
        };
        self.stack.pop();
        self.cache.insert(key.to_string(), result.clone());
        result
    }

    fn resolve_range_spec(&self, spec: &str) -> String {
        let s = spec.trim();
        if col_row(s).is_some() {
            return s.to_uppercase();
        }
        if let Some(r) = self.sheet.resolve_named(s) {
            return r.to_uppercase();
        }
        s.to_uppercase()
    }

    fn expand_range(&mut self, range: &str) -> Vec<String> {
        let resolved = self.resolve_range_spec(range);
        let parts: Vec<_> = resolved.split(':').collect();
        if parts.len() == 1 {
            let p = parts[0].trim();
            if col_row(p).is_some() {
                return vec![p.to_string()];
            }
            if let Some(named) = self.sheet.resolve_named(p) {
                return self.expand_range(named);
            }
            return vec![];
        }
        let (c1, r1) = match col_row(parts[0]) {
            Some(v) => v,
            None => return vec![],
        };
        let (c2, r2) = match col_row(parts[1]) {
            Some(v) => v,
            None => return vec![],
        };
        let mut out = Vec::new();
        for c in c1.min(c2)..=c1.max(c2) {
            for r in r1.min(r2)..=r1.max(r2) {
                out.push(addr_of(c, r));
            }
        }
        out
    }

    fn values_from_range(&mut self, range: &str) -> Vec<String> {
        self.expand_range(range)
            .into_iter()
            .map(|a| self.cell_value(&a))
            .collect()
    }

    fn nums_from_range(&mut self, range: &str) -> Vec<f64> {
        self.values_from_range(range)
            .into_iter()
            .filter_map(|v| parse_num(&v))
            .collect()
    }
}

/// Wave NX–NC: evaluate simple binary `a*b` / `a+b` after ARG substitution (no precedence).
fn try_simple_arith(expr: &str) -> Option<f64> {
    let e = expr.trim();
    for op in ['*', '/', '+', '-'] {
        if let Some(i) = e.rfind(op) {
            if i == 0 {
                continue;
            }
            let left = e[..i].trim().parse::<f64>().ok()?;
            let right = e[i + 1..].trim().parse::<f64>().ok()?;
            return Some(match op {
                '*' => left * right,
                '/' => {
                    if right == 0.0 {
                        return None;
                    }
                    left / right
                }
                '+' => left + right,
                '-' => left - right,
                _ => return None,
            });
        }
    }
    None
}

fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut in_str = false;
    for ch in s.chars() {
        match ch {
            '"' if !in_str => in_str = true,
            '"' if in_str => in_str = false,
            '(' if !in_str => {
                depth += 1;
                cur.push(ch);
            }
            ')' if !in_str => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if !in_str && depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn strip_quotes(s: &str) -> String {
    let a = s.trim();
    if (a.starts_with('"') && a.ends_with('"')) || (a.starts_with('\'') && a.ends_with('\'')) {
        a[1..a.len() - 1].to_string()
    } else {
        a.to_string()
    }
}


fn countif_match(value: &str, criteria: &str) -> bool {
    let c = criteria.trim();
    for op in [">=", "<=", "<>", "!=", "=", ">", "<"] {
        if let Some(rest) = c.strip_prefix(op) {
            let right = strip_quotes(rest.trim());
            let ln = value.parse::<f64>().ok();
            let rn = right.parse::<f64>().ok();
            return match (ln, rn, op) {
                (Some(l), Some(r), ">") => l > r,
                (Some(l), Some(r), "<") => l < r,
                (Some(l), Some(r), ">=") => l >= r,
                (Some(l), Some(r), "<=") => l <= r,
                (Some(l), Some(r), "=") => (l - r).abs() < 1e-9,
                (Some(l), Some(r), "<>") | (Some(l), Some(r), "!=") => (l - r).abs() >= 1e-9,
                (_, _, "=") => value == right,
                (_, _, "<>") | (_, _, "!=") => value != right,
                _ => false,
            };
        }
    }
    let crit = strip_quotes(c);
    value == crit || value.eq_ignore_ascii_case(&crit)
}

fn fn_name_and_args(formula: &str) -> Option<(String, String)> {
    let f = formula.trim().trim_start_matches('=');
    let open = f.find('(')?;
    let name = f[..open].trim().to_uppercase();
    let rest = f[open + 1..].trim();
    if !rest.ends_with(')') {
        return None;
    }
    Some((name, rest[..rest.len() - 1].to_string()))
}

impl EvalCtx<'_> {
    fn eval_atom(&mut self, atom: &str) -> String {
        let a = atom.trim();
        if a.is_empty() {
            return String::new();
        }
        if (a.starts_with('"') && a.ends_with('"')) || (a.starts_with('\'') && a.ends_with('\'')) {
            return strip_quotes(a);
        }
        if let Ok(n) = a.parse::<f64>() {
            return format_num(n);
        }
        if let Some((name, args_raw)) = fn_name_and_args(a) {
            return self.eval_named_fn(&name, &args_raw);
        }
        if col_row(a).is_some() {
            return self.cell_value(a);
        }
        if let Some(resolved) = self.sheet.resolve_named(a) {
            if col_row(resolved).is_some() && !resolved.contains(':') {
                return self.cell_value(resolved);
            }
            if resolved.contains(':') {
                return String::new();
            }
        }
        a.to_string()
    }

    fn eval_expr(&mut self, expr: &str) -> String {
        let e = expr.trim();
        if let Some((name, args_raw)) = fn_name_and_args(e) {
            return self.eval_named_fn(&name, &args_raw);
        }
        self.eval_atom(e)
    }

    fn eval_num_expr(&mut self, expr: &str) -> Option<f64> {
        let v = self.eval_expr(expr);
        parse_num(&v)
    }

    fn eval_cond(&mut self, cond: &str) -> bool {
        let c = cond.trim();
        for op in [">=", "<=", "<>", "!=", "=", ">", "<"] {
            if let Some(i) = c.find(op) {
                let left = self.eval_expr(&c[..i]);
                let right = self.eval_expr(&c[i + op.len()..]);
                let ln = left.parse::<f64>().ok();
                let rn = right.parse::<f64>().ok();
                return match (ln, rn, op) {
                    (Some(l), Some(r), ">") => l > r,
                    (Some(l), Some(r), "<") => l < r,
                    (Some(l), Some(r), ">=") => l >= r,
                    (Some(l), Some(r), "<=") => l <= r,
                    (Some(l), Some(r), "=") => (l - r).abs() < 1e-9,
                    (Some(l), Some(r), "<>") | (Some(l), Some(r), "!=") => (l - r).abs() >= 1e-9,
                    (_, _, "=") => left == right,
                    (_, _, "<>") | (_, _, "!=") => left != right,
                    _ => false,
                };
            }
        }
        let v = self.eval_expr(c);
        if let Ok(n) = v.parse::<f64>() {
            return n != 0.0;
        }
        if is_error(&v) {
            return false;
        }
        !v.is_empty()
    }



    fn eval_formula(&mut self, formula: &str) -> String {
        let f = formula.trim();
        let Some((name, args_raw)) = fn_name_and_args(f) else {
            return self.eval_expr(f.trim_start_matches('='));
        };
        self.eval_named_fn(&name, &args_raw)
    }

    fn eval_named_fn(&mut self, name: &str, args_raw: &str) -> String {
        match name {
            "IF" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                if self.eval_cond(&args[0]) {
                    self.eval_expr(&args[1])
                } else {
                    self.eval_expr(args.get(2).map(|s| s.as_str()).unwrap_or(""))
                }
            }
            "IFS" => {
                let args = split_args(args_raw);
                let mut i = 0;
                while i + 1 < args.len() {
                    if self.eval_cond(&args[i]) {
                        return self.eval_expr(&args[i + 1]);
                    }
                    i += 2;
                }
                if args.len() % 2 == 1 {
                    return self.eval_expr(args.last().unwrap());
                }
                ERR_NA.into()
            }
            "SWITCH" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                let expr = self.eval_expr(&args[0]);
                let mut i = 1;
                while i + 1 < args.len() {
                    let case = self.eval_expr(&args[i]);
                    if expr == case {
                        return self.eval_expr(&args[i + 1]);
                    }
                    i += 2;
                }
                if args.len() % 2 == 0 {
                    return self.eval_expr(args.last().unwrap());
                }
                ERR_NA.into()
            }
            "IFERROR" | "IFNA" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let v = self.eval_expr(&args[0]);
                let is_na = v == ERR_NA;
                let is_err = is_error(&v);
                if (name == "IFNA" && is_na) || (name == "IFERROR" && is_err) {
                    self.eval_expr(&args[1])
                } else {
                    v
                }
            }
            "ISERROR" => {
                let args = split_args(args_raw);
                let v = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                if is_error(&v) { "TRUE".into() } else { "FALSE".into() }
            }
            "ISBLANK" => {
                let args = split_args(args_raw);
                let v = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                if v.is_empty() { "TRUE".into() } else { "FALSE".into() }
            }
            "ISTEXT" => {
                let args = split_args(args_raw);
                let v = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                if v.is_empty() {
                    "FALSE".into()
                } else if parse_num(&v).is_some() {
                    "FALSE".into()
                } else if is_error(&v) {
                    "FALSE".into()
                } else {
                    "TRUE".into()
                }
            }
            "ISNUMBER" => {
                let args = split_args(args_raw);
                let v = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                if parse_num(&v).is_some() { "TRUE".into() } else { "FALSE".into() }
            }
            "COUNT" => {
                let addrs = self.expand_range(args_raw.trim());
                let n = addrs
                    .iter()
                    .filter(|a| parse_num(&self.cell_value(a)).is_some())
                    .count();
                format_num(n as f64)
            }
            "COUNTA" => {
                let addrs = self.expand_range(args_raw.trim());
                let n = addrs.iter().filter(|a| !self.cell_value(a).is_empty()).count();
                format_num(n as f64)
            }
            "COUNTBLANK" => {
                let addrs = self.expand_range(args_raw.trim());
                let n = addrs.iter().filter(|a| self.cell_value(a).is_empty()).count();
                format_num(n as f64)
            }
            "COUNTIF" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let addrs = self.expand_range(&args[0]);
                let crit = strip_quotes(&args[1]);
                let n = addrs
                    .iter()
                    .filter(|a| countif_match(&self.cell_value(a), &crit))
                    .count();
                format_num(n as f64)
            }
            "COUNTIFS" => {
                let args = split_args(args_raw);
                if args.len() < 2 || args.len() % 2 != 0 {
                    return ERR_VALUE.into();
                }
                let ranges: Vec<Vec<String>> = (0..args.len())
                    .step_by(2)
                    .map(|i| self.expand_range(&args[i]))
                    .collect();
                if ranges.is_empty() || ranges[0].is_empty() {
                    return format_num(0.0);
                }
                let len = ranges[0].len();
                let mut count = 0;
                for idx in 0..len {
                    let mut ok = true;
                    for p in 0..(args.len() / 2) {
                        if ranges[p].get(idx).is_none() {
                            ok = false;
                            break;
                        }
                        let addr = &ranges[p][idx];
                        let crit = strip_quotes(&args[p * 2 + 1]);
                        if !countif_match(&self.cell_value(addr), &crit) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        count += 1;
                    }
                }
                format_num(count as f64)
            }
            "SUMIF" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let addrs = self.expand_range(&args[0]);
                let crit = strip_quotes(&args[1]);
                let sum_range = if args.len() >= 3 {
                    self.expand_range(&args[2])
                } else {
                    addrs.clone()
                };
                let mut sum = 0.0;
                for (i, a) in addrs.iter().enumerate() {
                    if countif_match(&self.cell_value(a), &crit) {
                        let src = sum_range.get(i).map(|s| s.as_str()).unwrap_or(a.as_str());
                        sum += parse_num(&self.cell_value(src)).unwrap_or(0.0);
                    }
                }
                format_num(sum)
            }
            "SUMIFS" => {
                let args = split_args(args_raw);
                if args.len() < 3 || args.len() % 2 != 1 {
                    return ERR_VALUE.into();
                }
                let sum_addrs = self.expand_range(&args[0]);
                let crit_pairs = &args[1..];
                let crit_ranges: Vec<Vec<String>> = (0..crit_pairs.len())
                    .step_by(2)
                    .map(|i| self.expand_range(&crit_pairs[i]))
                    .collect();
                let mut sum = 0.0;
                for (i, sa) in sum_addrs.iter().enumerate() {
                    let mut ok = true;
                    for p in 0..(crit_pairs.len() / 2) {
                        let range = &crit_ranges[p];
                        let crit = strip_quotes(&crit_pairs[p * 2 + 1]);
                        if let Some(addr) = range.get(i) {
                            if !countif_match(&self.cell_value(addr), crit.as_str()) {
                                ok = false;
                                break;
                            }
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        sum += parse_num(&self.cell_value(sa)).unwrap_or(0.0);
                    }
                }
                format_num(sum)
            }
            "AVERAGEIF" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let addrs = self.expand_range(&args[0]);
                let crit = strip_quotes(&args[1]);
                let avg_range = if args.len() >= 3 {
                    self.expand_range(&args[2])
                } else {
                    addrs.clone()
                };
                let mut sum = 0.0;
                let mut n = 0.0;
                for (i, a) in addrs.iter().enumerate() {
                    if countif_match(&self.cell_value(a), &crit) {
                        let src = avg_range.get(i).map(|s| s.as_str()).unwrap_or(a.as_str());
                        if let Some(v) = parse_num(&self.cell_value(src)) {
                            sum += v;
                            n += 1.0;
                        }
                    }
                }
                if n == 0.0 {
                    ERR_DIV0.into()
                } else {
                    format_num(sum / n)
                }
            }
            "AVERAGEIFS" => {
                let args = split_args(args_raw);
                if args.len() < 3 || args.len() % 2 != 1 {
                    return ERR_VALUE.into();
                }
                let avg_addrs = self.expand_range(&args[0]);
                let crit_pairs = &args[1..];
                let crit_ranges: Vec<Vec<String>> = (0..crit_pairs.len())
                    .step_by(2)
                    .map(|i| self.expand_range(&crit_pairs[i]))
                    .collect();
                let mut sum = 0.0;
                let mut n = 0.0;
                for (i, aa) in avg_addrs.iter().enumerate() {
                    let mut ok = true;
                    for p in 0..(crit_pairs.len() / 2) {
                        let range = &crit_ranges[p];
                        let crit = strip_quotes(&crit_pairs[p * 2 + 1]);
                        if let Some(addr) = range.get(i) {
                            if !countif_match(&self.cell_value(addr), crit.as_str()) {
                                ok = false;
                                break;
                            }
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        if let Some(v) = parse_num(&self.cell_value(aa)) {
                            sum += v;
                            n += 1.0;
                        }
                    }
                }
                if n == 0.0 {
                    ERR_DIV0.into()
                } else {
                    format_num(sum / n)
                }
            }
            "ROUND" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                let n = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let digits = args
                    .get(1)
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .unwrap_or(0)
                    .clamp(-10, 10);
                let factor = 10f64.powi(digits);
                format_num((n * factor).round() / factor)
            }
            "SUM" => {
                let nums = self.nums_from_range(args_raw.trim());
                format_num(nums.iter().sum())
            }
            "AVERAGE" | "AVG" => {
                let nums = self.nums_from_range(args_raw.trim());
                if nums.is_empty() {
                    ERR_DIV0.into()
                } else {
                    format_num(nums.iter().sum::<f64>() / nums.len() as f64)
                }
            }
            "MIN" => {
                let nums = self.nums_from_range(args_raw.trim());
                if nums.is_empty() {
                    "0".into()
                } else {
                    format_num(nums.iter().cloned().fold(f64::INFINITY, f64::min))
                }
            }
            "MAX" => {
                let nums = self.nums_from_range(args_raw.trim());
                if nums.is_empty() {
                    "0".into()
                } else {
                    format_num(nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
                }
            }
            "MEDIAN" => {
                let mut nums = self.nums_from_range(args_raw.trim());
                if nums.is_empty() {
                    return ERR_NA.into();
                }
                nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mid = nums.len() / 2;
                let v = if nums.len() % 2 == 0 {
                    (nums[mid - 1] + nums[mid]) / 2.0
                } else {
                    nums[mid]
                };
                format_num(v)
            }
            "STDEV" => {
                let nums = self.nums_from_range(args_raw.trim());
                if nums.len() < 2 {
                    return ERR_DIV0.into();
                }
                let mean = nums.iter().sum::<f64>() / nums.len() as f64;
                let var = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (nums.len() as f64 - 1.0);
                format_num(var.sqrt())
            }
            "VAR" => {
                let nums = self.nums_from_range(args_raw.trim());
                if nums.len() < 2 {
                    return ERR_DIV0.into();
                }
                let mean = nums.iter().sum::<f64>() / nums.len() as f64;
                let var = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (nums.len() as f64 - 1.0);
                format_num(var)
            }
            "PERCENTILE" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let mut nums = self.nums_from_range(&args[0]);
                let k = self.eval_num_expr(&args[1]).unwrap_or(-1.0);
                if nums.is_empty() || k < 0.0 || k > 1.0 {
                    return ERR_VALUE.into();
                }
                nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let n = nums.len();
                if n == 1 {
                    return format_num(nums[0]);
                }
                let pos = k * (n as f64 - 1.0);
                let lo = pos.floor() as usize;
                let hi = pos.ceil() as usize;
                let frac = pos - lo as f64;
                format_num(nums[lo] * (1.0 - frac) + nums[hi] * frac)
            }
            "SUMPRODUCT" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return format_num(0.0);
                }
                let ranges: Vec<Vec<f64>> = args
                    .iter()
                    .map(|r| self.nums_from_range(r))
                    .collect();
                let len = ranges.first().map(|r| r.len()).unwrap_or(0);
                let mut sum = 0.0;
                for i in 0..len {
                    let mut prod = 1.0;
                    let mut ok = true;
                    for r in &ranges {
                        if let Some(v) = r.get(i) {
                            prod *= v;
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        sum += prod;
                    }
                }
                format_num(sum)
            }
            "POWER" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let base = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let exp = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                format_num(base.powf(exp))
            }
            "SQRT" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(-1.0);
                if n < 0.0 {
                    ERR_VALUE.into()
                } else {
                    format_num(n.sqrt())
                }
            }
            "EXP" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                format_num(n.exp())
            }
            "LN" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(-1.0);
                if n <= 0.0 {
                    ERR_VALUE.into()
                } else {
                    format_num(n.ln())
                }
            }
            "LOG" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                let n = self.eval_num_expr(&args[0]).unwrap_or(-1.0);
                let base = args
                    .get(1)
                    .and_then(|s| self.eval_num_expr(s))
                    .unwrap_or(10.0);
                if n <= 0.0 || base <= 0.0 || base == 1.0 {
                    ERR_VALUE.into()
                } else {
                    format_num(n.log(base))
                }
            }
            "PI" => format_num(std::f64::consts::PI),
            "LEFT" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let text = self.eval_expr(&args[0]);
                let n = self.eval_num_expr(&args[1]).unwrap_or(0.0) as usize;
                text.chars().take(n).collect()
            }
            "RIGHT" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let text = self.eval_expr(&args[0]);
                let n = self.eval_num_expr(&args[1]).unwrap_or(0.0) as usize;
                let chars: Vec<char> = text.chars().collect();
                if n >= chars.len() {
                    text
                } else {
                    chars[chars.len() - n..].iter().collect()
                }
            }
            "MID" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let text = self.eval_expr(&args[0]);
                let start = self.eval_num_expr(&args[1]).unwrap_or(1.0) as i64;
                let len = self.eval_num_expr(&args[2]).unwrap_or(0.0) as usize;
                let chars: Vec<char> = text.chars().collect();
                let start0 = (start - 1).max(0) as usize;
                if start0 >= chars.len() {
                    String::new()
                } else {
                    chars.iter().skip(start0).take(len).collect()
                }
            }
            "LEN" => {
                let args = split_args(args_raw);
                let text = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                format_num(text.chars().count() as f64)
            }
            "TRIM" => {
                let args = split_args(args_raw);
                let text = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            }
            "UPPER" => {
                let args = split_args(args_raw);
                self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or("")).to_uppercase()
            }
            "LOWER" => {
                let args = split_args(args_raw);
                self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or("")).to_lowercase()
            }
            "PROPER" => {
                let args = split_args(args_raw);
                let text = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                let mut out = String::new();
                let mut cap = true;
                for ch in text.chars() {
                    if ch.is_whitespace() {
                        cap = true;
                        out.push(ch);
                    } else if cap {
                        out.extend(ch.to_uppercase());
                        cap = false;
                    } else {
                        out.extend(ch.to_lowercase());
                    }
                }
                out
            }
            "CONCAT" => {
                let args = split_args(args_raw);
                args.iter().map(|a| self.eval_expr(a)).collect::<String>()
            }
            "TEXTJOIN" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let delim = self.eval_expr(&args[0]);
                let ignore = self.eval_expr(&args[1]).eq_ignore_ascii_case("TRUE");
                let parts: Vec<String> = args[2..]
                    .iter()
                    .map(|a| self.eval_expr(a))
                    .filter(|s| !ignore || !s.is_empty())
                    .collect();
                parts.join(&delim)
            }
            "TEXT" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let n = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let fmt = strip_quotes(&args[1]);
                if fmt == "0.00" {
                    format!("{n:.2}")
                } else if fmt == "0" {
                    format_num(n.round())
                } else {
                    format_num(n)
                }
            }
            "VALUE" => {
                let args = split_args(args_raw);
                let v = self.eval_expr(args.first().map(|s| s.as_str()).unwrap_or(""));
                parse_num(&v).map(format_num).unwrap_or_else(|| ERR_VALUE.into())
            }
            "SUBSTITUTE" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let text = self.eval_expr(&args[0]);
                let old = self.eval_expr(&args[1]);
                let new = self.eval_expr(&args[2]);
                if args.len() >= 4 {
                    let inst = self.eval_num_expr(&args[3]).unwrap_or(1.0) as usize;
                    if inst == 0 {
                        return text;
                    }
                    let mut count = 0;
                    let mut out = String::new();
                    let mut rest = text.as_str();
                    while let Some(i) = rest.find(&old) {
                        count += 1;
                        out.push_str(&rest[..i]);
                        if count == inst {
                            out.push_str(&new);
                            out.push_str(&rest[i + old.len()..]);
                            return out;
                        }
                        out.push_str(&rest[..i + old.len()]);
                        rest = &rest[i + old.len()..];
                    }
                    out.push_str(rest);
                    out
                } else {
                    text.replace(&old, &new)
                }
            }
            "FIND" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let find = self.eval_expr(&args[0]);
                let within = self.eval_expr(&args[1]);
                let start = args
                    .get(2)
                    .and_then(|s| self.eval_num_expr(s))
                    .unwrap_or(1.0) as usize;
                let start0 = start.saturating_sub(1);
                let hay: String = within.chars().skip(start0).collect();
                if let Some(pos) = hay.find(&find) {
                    format_num((start0 + within[..start0].chars().count() + pos) as f64 + 1.0)
                } else {
                    ERR_VALUE.into()
                }
            }
            "TODAY" => format_num(excel_today_serial().floor()),
            "NOW" => format_num(excel_today_serial()),
            "DATE" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let y = self.eval_num_expr(&args[0]).unwrap_or(0.0) as i32;
                let m = self.eval_num_expr(&args[1]).unwrap_or(0.0) as u32;
                let d = self.eval_num_expr(&args[2]).unwrap_or(0.0) as u32;
                date_to_serial(y, m, d).map(format_num).unwrap_or_else(|| ERR_VALUE.into())
            }
            "TIME" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let h = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let m = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                let s = self.eval_num_expr(&args[2]).unwrap_or(0.0);
                format_num((h * 3600.0 + m * 60.0 + s) / 86400.0)
            }
            "YEAR" => {
                let args = split_args(args_raw);
                let serial = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                serial_to_ymd(serial).map(|(y, _, _)| format_num(y as f64)).unwrap_or_else(|| ERR_VALUE.into())
            }
            "MONTH" => {
                let args = split_args(args_raw);
                let serial = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                serial_to_ymd(serial).map(|(_, m, _)| format_num(m as f64)).unwrap_or_else(|| ERR_VALUE.into())
            }
            "DAY" => {
                let args = split_args(args_raw);
                let serial = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                serial_to_ymd(serial).map(|(_, _, d)| format_num(d as f64)).unwrap_or_else(|| ERR_VALUE.into())
            }
            "EOMONTH" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let serial = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let months = self.eval_num_expr(&args[1]).unwrap_or(0.0) as i32;
                let (y, m, _) = serial_to_ymd(serial).unwrap_or((1900, 1, 1));
                let total = (y * 12 + m as i32 - 1) + months;
                let ny = total.div_euclid(12);
                let nm = (total.rem_euclid(12) + 1) as u32;
                let dim = days_in_month(ny, nm);
                date_to_serial(ny, nm, dim).map(format_num).unwrap_or_else(|| ERR_VALUE.into())
            }
            "EDATE" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let serial = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let months = self.eval_num_expr(&args[1]).unwrap_or(0.0) as i32;
                let (y, m, d) = serial_to_ymd(serial).unwrap_or((1900, 1, 1));
                let total = (y * 12 + m as i32 - 1) + months;
                let ny = total.div_euclid(12);
                let nm = (total.rem_euclid(12) + 1) as u32;
                let dd = d.min(days_in_month(ny, nm));
                date_to_serial(ny, nm, dd).map(format_num).unwrap_or_else(|| ERR_VALUE.into())
            }
            "NETWORKDAYS" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let start = self.eval_num_expr(&args[0]).unwrap_or(0.0).floor() as i64;
                let end = self.eval_num_expr(&args[1]).unwrap_or(0.0).floor() as i64;
                let (lo, hi) = if start <= end { (start, end) } else { (end, start) };
                let mut count = 0i64;
                for day in lo..=hi {
                    let wd = ((day + 1) % 7 + 7) % 7;
                    if wd != 0 && wd != 6 {
                        count += 1;
                    }
                }
                format_num(count as f64)
            }
            "WORKDAY" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let start = self.eval_num_expr(&args[0]).unwrap_or(0.0).floor() as i64;
                let mut days = self.eval_num_expr(&args[1]).unwrap_or(0.0) as i64;
                let step = if days >= 0 { 1 } else { -1 };
                let mut cur = start;
                while days != 0 {
                    cur += step;
                    let wd = ((cur + 1) % 7 + 7) % 7;
                    if wd != 0 && wd != 6 {
                        days -= step;
                    }
                }
                format_num(cur as f64)
            }
            "DATEDIF" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let s = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let e = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                let unit = self.eval_expr(&args[2]).to_uppercase();
                let (sy, sm, _sd) = serial_to_ymd(s.min(e)).unwrap_or((0, 0, 0));
                let (ey, em, _ed) = serial_to_ymd(s.max(e)).unwrap_or((0, 0, 0));
                match unit.as_str() {
                    "D" => format_num((e - s).abs().floor()),
                    "M" => format_num(((ey - sy) * 12 + em as i32 - sm as i32) as f64),
                    "Y" => format_num((ey - sy) as f64),
                    _ => ERR_VALUE.into(),
                }
            }
            "VLOOKUP" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let lookup = self.eval_expr(&args[0]);
                let table = self.expand_range(&args[1]);
                if table.is_empty() {
                    return ERR_NA.into();
                }
                let (c1, r1) = col_row(self.resolve_range_spec(&args[1]).split(':').next().unwrap_or("")).unwrap_or((1, 1));
                let (c2, r2) = {
                    let spec = self.resolve_range_spec(&args[1]);
                    let end = spec.split(':').nth(1).unwrap_or(spec.split(':').next().unwrap_or(""));
                    col_row(end).unwrap_or((c1, r1))
                };
                let col_index = self.eval_num_expr(&args[2]).unwrap_or(0.0) as u32;
                if col_index == 0 {
                    return ERR_VALUE.into();
                }
                let exact = args.get(3).map(|a| {
                    let v = self.eval_expr(a);
                    v == "0" || v.eq_ignore_ascii_case("FALSE")
                }).unwrap_or(true);
                let rows = r1.min(r2)..=r1.max(r2);
                for r in rows {
                    let key_addr = addr_of(c1.min(c2), r);
                    let key_val = self.cell_value(&key_addr);
                    let matches = if exact {
                        key_val == lookup
                    } else {
                        key_val == lookup
                    };
                    if matches {
                        let target_col = c1.min(c2) + col_index - 1;
                        if target_col > c1.max(c2) {
                            return ERR_REF.into();
                        }
                        return self.cell_value(&addr_of(target_col, r));
                    }
                }
                ERR_NA.into()
            }
            "HLOOKUP" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let lookup = self.eval_expr(&args[0]);
                let spec = self.resolve_range_spec(&args[1]);
                let (start, end) = {
                    let p: Vec<_> = spec.split(':').collect();
                    (p[0], p.get(1).copied().unwrap_or(p[0]))
                };
                let (c1, r1) = col_row(start).unwrap_or((1, 1));
                let (c2, r2) = col_row(end).unwrap_or((c1, r1));
                let row_index = self.eval_num_expr(&args[2]).unwrap_or(0.0) as u32;
                if row_index == 0 {
                    return ERR_VALUE.into();
                }
                let cols = c1.min(c2)..=c1.max(c2);
                for c in cols {
                    let key_addr = addr_of(c, r1.min(r2));
                    if self.cell_value(&key_addr) == lookup {
                        let target_row = r1.min(r2) + row_index - 1;
                        if target_row > r1.max(r2) {
                            return ERR_REF.into();
                        }
                        return self.cell_value(&addr_of(c, target_row));
                    }
                }
                ERR_NA.into()
            }
            "INDEX" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let addrs = self.expand_range(&args[0]);
                if addrs.is_empty() {
                    return ERR_NA.into();
                }
                let spec = self.resolve_range_spec(&args[0]);
                let start = spec.split(':').next().unwrap_or(&spec);
                let (bc, br) = col_row(start).unwrap_or((1, 1));
                let row_n = self.eval_num_expr(&args[1]).unwrap_or(1.0) as u32;
                let col_n = args.get(2).and_then(|s| self.eval_num_expr(s)).unwrap_or(1.0) as u32;
                let target = addr_of(bc + col_n - 1, br + row_n - 1);
                if addrs.iter().any(|a| a == &target) {
                    self.cell_value(&target)
                } else {
                    ERR_NA.into()
                }
            }
            "MATCH" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let lookup = self.eval_expr(&args[0]);
                let values = self.values_from_range(&args[1]);
                let match_type = args.get(2).and_then(|s| self.eval_num_expr(s)).unwrap_or(0.0);
                if match_type.abs() > 1e-9 {
                    return ERR_NA.into();
                }
                for (i, v) in values.iter().enumerate() {
                    if v == &lookup {
                        return format_num((i + 1) as f64);
                    }
                }
                ERR_NA.into()
            }
            "PMT" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let rate = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let nper = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                let pv = self.eval_num_expr(&args[2]).unwrap_or(0.0);
                let fv = args.get(3).and_then(|s| self.eval_num_expr(s)).unwrap_or(0.0);
                if rate.abs() < 1e-12 {
                    if nper.abs() < 1e-12 {
                        return ERR_DIV0.into();
                    }
                    return format_num(-(pv + fv) / nper);
                }
                let pmt = rate * (fv + pv * (1.0 + rate).powf(nper)) / ((1.0 + rate).powf(nper) - 1.0);
                format_num(-pmt)
            }
            "FV" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let rate = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let nper = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                let pmt = self.eval_num_expr(&args[2]).unwrap_or(0.0);
                let pv = args.get(3).and_then(|s| self.eval_num_expr(s)).unwrap_or(0.0);
                if rate.abs() < 1e-12 {
                    return format_num(-(pv + pmt * nper));
                }
                format_num(-(pv * (1.0 + rate).powf(nper) + pmt * ((1.0 + rate).powf(nper) - 1.0) / rate))
            }
            "PV" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let rate = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let nper = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                let pmt = self.eval_num_expr(&args[2]).unwrap_or(0.0);
                let fv = args.get(3).and_then(|s| self.eval_num_expr(s)).unwrap_or(0.0);
                if rate.abs() < 1e-12 {
                    return format_num(-(fv + pmt * nper));
                }
                format_num(-(fv + pmt * ((1.0 + rate).powf(nper) - 1.0) / rate) / (1.0 + rate).powf(nper))
            }
            "NPV" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let rate = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let mut sum = 0.0;
                for (i, a) in args[1..].iter().enumerate() {
                    let cf = self.eval_num_expr(a).unwrap_or(0.0);
                    sum += cf / (1.0 + rate).powi(i as i32 + 1);
                }
                format_num(sum)
            }
            "IRR" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                let cfs: Vec<f64> = args
                    .iter()
                    .take(args.len() - if args.len() > 1 && args.last().map(|s| s.parse::<f64>().is_ok()).unwrap_or(false) { 1 } else { 0 })
                    .filter_map(|a| self.eval_num_expr(a))
                    .collect();
                let guess = args.last().and_then(|s| self.eval_num_expr(s)).unwrap_or(0.1);
                let mut rate = guess;
                for _ in 0..50 {
                    let mut npv = 0.0;
                    let mut dnpv = 0.0;
                    for (i, cf) in cfs.iter().enumerate() {
                        let t = i as i32 + 1;
                        let denom = (1.0 + rate).powi(t);
                        npv += cf / denom;
                        dnpv -= t as f64 * cf / ((1.0 + rate).powi(t + 1));
                    }
                    if dnpv.abs() < 1e-12 {
                        break;
                    }
                    let next = rate - npv / dnpv;
                    if (next - rate).abs() < 1e-9 {
                        rate = next;
                        break;
                    }
                    rate = next;
                }
                format_num(rate)
            }
            // Wave TB/TC — logic + math expand + XLOOKUP / CHOOSE / OFFSET
            "AND" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                for a in &args {
                    if !self.eval_cond(a) {
                        return "FALSE".into();
                    }
                }
                "TRUE".into()
            }
            "OR" => {
                let args = split_args(args_raw);
                if args.is_empty() {
                    return ERR_VALUE.into();
                }
                for a in &args {
                    if self.eval_cond(a) {
                        return "TRUE".into();
                    }
                }
                "FALSE".into()
            }
            "NOT" => {
                let args = split_args(args_raw);
                let ok = self.eval_cond(args.first().map(|s| s.as_str()).unwrap_or(""));
                if ok { "FALSE".into() } else { "TRUE".into() }
            }
            "XOR" => {
                let args = split_args(args_raw);
                let mut n = 0;
                for a in &args {
                    if self.eval_cond(a) {
                        n += 1;
                    }
                }
                if n % 2 == 1 { "TRUE".into() } else { "FALSE".into() }
            }
            "INT" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                format_num(n.floor())
            }
            "ABS" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                format_num(n.abs())
            }
            "SIGN" => {
                let args = split_args(args_raw);
                let n = self.eval_num_expr(args.first().map(|s| s.as_str()).unwrap_or("")).unwrap_or(0.0);
                format_num(if n > 0.0 { 1.0 } else if n < 0.0 { -1.0 } else { 0.0 })
            }
            "MOD" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let n = self.eval_num_expr(&args[0]).unwrap_or(0.0);
                let d = self.eval_num_expr(&args[1]).unwrap_or(0.0);
                if d == 0.0 {
                    return ERR_DIV0.into();
                }
                format_num(n - d * (n / d).floor())
            }
            "XLOOKUP" => {
                // Exact match only (lite/mid honesty).
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let needle = self.eval_expr(&args[0]);
                let lookup = self.expand_range(&args[1]);
                let result = self.expand_range(&args[2]);
                for (i, addr) in lookup.iter().enumerate() {
                    if self.cell_value(addr) == needle {
                        if let Some(ra) = result.get(i) {
                            return self.cell_value(ra);
                        }
                        return ERR_REF.into();
                    }
                }
                if args.len() >= 4 {
                    return self.eval_expr(&args[3]);
                }
                ERR_NA.into()
            }
            "CHOOSE" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let idx = self.eval_num_expr(&args[0]).unwrap_or(0.0).floor() as isize;
                if idx < 1 || idx as usize >= args.len() {
                    return ERR_VALUE.into();
                }
                self.eval_expr(&args[idx as usize])
            }
            "OFFSET" => {
                let args = split_args(args_raw);
                if args.len() < 3 {
                    return ERR_VALUE.into();
                }
                let base = args[0].trim().to_uppercase();
                let Some((c, r)) = col_row(&base) else {
                    return ERR_REF.into();
                };
                let rows = self.eval_num_expr(&args[1]).unwrap_or(0.0).floor() as i64;
                let cols = self.eval_num_expr(&args[2]).unwrap_or(0.0).floor() as i64;
                let nc = c as i64 + cols;
                let nr = r as i64 + rows;
                if nc < 1 || nr < 1 {
                    return ERR_REF.into();
                }
                let height = args
                    .get(3)
                    .and_then(|s| self.eval_num_expr(s))
                    .unwrap_or(1.0)
                    .floor()
                    .max(1.0) as u32;
                let width = args
                    .get(4)
                    .and_then(|s| self.eval_num_expr(s))
                    .unwrap_or(1.0)
                    .floor()
                    .max(1.0) as u32;
                if height == 1 && width == 1 {
                    return self.cell_value(&addr_of(nc as u32, nr as u32));
                }
                // Multi-cell OFFSET: return top-left value (lite; not spill).
                self.cell_value(&addr_of(nc as u32, nr as u32))
            }
            "INDIRECT" => {
                // Air-gap honesty: same-sheet A1 / named range only — no external books.
                let args = split_args(args_raw);
                let raw = strip_quotes(args.first().map(|s| s.as_str()).unwrap_or(""));
                let target = raw.trim().to_uppercase();
                if target.contains('[') || target.contains('\\') {
                    return ERR_REF.into();
                }
                let resolved = self
                    .sheet
                    .resolve_named(&target)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| target.clone());
                let addrs = self.expand_range(&resolved);
                if addrs.is_empty() {
                    return ERR_REF.into();
                }
                self.cell_value(&addrs[0])
            }
            // Wave NX–NC: Sheets-class spill honesty — scalar / first value only (≠ dynamic arrays).
            "FILTER" => {
                let args = split_args(args_raw);
                if args.len() < 2 {
                    return ERR_VALUE.into();
                }
                let vals = self.expand_range(&args[0]);
                let crit = self.expand_range(&args[1]);
                for (i, addr) in vals.iter().enumerate() {
                    let c = crit.get(i).map(|a| self.cell_value(a)).unwrap_or_default();
                    let ok = c.eq_ignore_ascii_case("TRUE")
                        || c == "1"
                        || (!c.is_empty() && c != "0" && !c.eq_ignore_ascii_case("FALSE"));
                    if ok {
                        return self.cell_value(addr);
                    }
                }
                ERR_NA.into()
            }
            "UNIQUE" => {
                let args = split_args(args_raw);
                let vals = self.values_from_range(args.first().map(|s| s.as_str()).unwrap_or(""));
                let mut seen = std::collections::HashSet::new();
                for v in vals {
                    if seen.insert(v.clone()) {
                        return v;
                    }
                }
                String::new()
            }
            "SORT" => {
                let args = split_args(args_raw);
                let mut vals = self.values_from_range(args.first().map(|s| s.as_str()).unwrap_or(""));
                vals.sort();
                vals.into_iter().next().unwrap_or_default()
            }
            _ => {
                // Named formula aliases (≠ LAMBDA): body with ARG1..ARGn placeholders.
                if let Some(body) = self.sheet.resolve_named_function(name) {
                    let args = split_args(args_raw);
                    let mut expr = body.to_string();
                    for (i, a) in args.iter().enumerate() {
                        let v = self.eval_expr(a);
                        expr = expr.replace(&format!("ARG{}", i + 1), &v);
                    }
                    if let Some(n) = try_simple_arith(&expr) {
                        return format_num(n);
                    }
                    return self.eval_expr(&expr);
                }
                #[cfg(feature = "script-udf")]
                if let Some(reg) = self.udfs {
                    let args: Vec<String> = split_args(args_raw)
                        .iter()
                        .map(|a| self.eval_expr(a))
                        .collect();
                    if let Some(v) = reg.call(name, &args) {
                        return v;
                    }
                }
                ERR_NAME.into()
            }
        }
    }
}

const ERR_REF: &str = "#REF!";

/// Recalculate all formula cells (dependency-aware via cache + circular stack).
pub fn recalc(sheet: &mut EratSheet) {
    #[cfg(feature = "script-udf")]
    {
        recalc_inner(sheet, None);
    }
    #[cfg(not(feature = "script-udf"))]
    {
        recalc_inner(sheet);
    }
}

#[cfg(feature = "script-udf")]
/// Recalculate with optional Era Script UDF registry (feature `script-udf`).
pub fn recalc_with_udfs(sheet: &mut EratSheet, udfs: &crate::udf::UdfRegistry) {
    recalc_inner(sheet, Some(udfs));
}

#[cfg(feature = "script-udf")]
fn recalc_inner(sheet: &mut EratSheet, udfs: Option<&crate::udf::UdfRegistry>) {
    let formulas: Vec<String> = sheet
        .cells
        .iter()
        .filter(|(_, c)| !c.formula.is_empty())
        .map(|(a, _)| a.clone())
        .collect();
    let mut ctx = EvalCtx {
        sheet: &*sheet,
        cache: HashMap::new(),
        stack: Vec::new(),
        udfs,
    };
    let updates: Vec<(String, String)> = formulas
        .into_iter()
        .map(|addr| {
            let val = ctx.eval_cell(&addr);
            (addr, val)
        })
        .collect();
    for (addr, val) in updates {
        if let Some(cell) = sheet.cells.get_mut(&addr) {
            cell.value = val;
        }
    }
}

#[cfg(not(feature = "script-udf"))]
fn recalc_inner(sheet: &mut EratSheet) {
    let formulas: Vec<String> = sheet
        .cells
        .iter()
        .filter(|(_, c)| !c.formula.is_empty())
        .map(|(a, _)| a.clone())
        .collect();
    let mut ctx = EvalCtx {
        sheet: &*sheet,
        cache: HashMap::new(),
        stack: Vec::new(),
    };
    let updates: Vec<(String, String)> = formulas
        .into_iter()
        .map(|addr| {
            let val = ctx.eval_cell(&addr);
            (addr, val)
        })
        .collect();
    for (addr, val) in updates {
        if let Some(cell) = sheet.cells.get_mut(&addr) {
            cell.value = val;
        }
    }
}

#[cfg(test)]
fn dump_wave_ta_keys(sheet: &EratSheet) -> String {
    let keys = [
        "A3", "B3", "B4", "B5", "C7", "B1", "B2", "D1", "D2", "D3", "D4", "D5", "D6",
        "E1", "E2", "E3", "E4", "F1", "F2", "G1", "G2", "H1", "H2", "H3", "I1", "I2",
        "J1", "J2", "K1", "L3", "M1", "N1", "O1", "P1", "Q1", "R1", "S1", "T1", "U1",
        "V1", "W1", "X1", "Y1", "Z1",
    ];
    keys.iter()
        .filter_map(|k| {
            sheet.cells.get(*k).map(|c| format!("{k}={}", c.value))
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[cfg(test)]
fn build_wave_ta_golden_sheet() -> EratSheet {
    let mut s = EratSheet::empty();
    s.named_ranges.insert("MYRANGE".into(), "A1:A2".into());
    s.set_cell("A1", "10", "");
    s.set_cell("A2", "20", "");
    s.set_cell("A3", "", "=SUM(A1:A2)");
    s.set_cell("B1", "2", "");
    s.set_cell("B2", "4", "");
    s.set_cell("B3", "", "=AVERAGE(B1:B2)");
    s.set_cell("B4", "", "=MIN(B1:B2)");
    s.set_cell("B5", "", "=MAX(B1:B2)");
    s.set_cell("C6", "3.14159", "");
    s.set_cell("C7", "", "=ROUND(C6,2)");
    s.set_cell("A4", "x", "");
    s.set_cell("A5", "20", "");
    s.set_cell("B6", "", "=COUNT(A1:A5)");
    s.set_cell("B7", "", "=IF(A1>5,\"yes\",\"no\")");
    s.set_cell("C1", "10", "");
    s.set_cell("C2", "20", "");
    s.set_cell("C3", "10", "");
    s.set_cell("D1", "", "=COUNTIF(C1:C3,10)");
    s.set_cell("D2", "", "=ISBLANK(A4)");
    s.set_cell("D3", "", "=COUNTA(A1:A5)");
    s.set_cell("D4", "", "=IFS(A1>15,\"big\",A1>5,\"mid\")");
    s.set_cell("D5", "", "=IFERROR(VLOOKUP(\"x\",A1:A1,2),\"err\")");
    s.set_cell("D6", "", "=LEFT(\"hello\",2)");
    s.set_cell("E1", "", "=UPPER(\"abc\")");
    s.set_cell("E2", "", "=POWER(2,3)");
    s.set_cell("E3", "", "=PI()");
    s.set_cell("F1", "a", "");
    s.set_cell("F2", "a", "");
    s.set_cell("F3", "b", "");
    s.set_cell("G1", "1", "");
    s.set_cell("G2", "2", "");
    s.set_cell("G3", "", "=COUNTIFS(F1:F3,\"a\",G1:G2,\">0\")");
    s.set_cell("H1", "1", "");
    s.set_cell("H2", "2", "");
    s.set_cell("H3", "3", "");
    s.set_cell("I1", "x", "");
    s.set_cell("I2", "1", "");
    s.set_cell("I3", "2", "");
    s.set_cell("J1", "", "=SUMIFS(H1:H3,I1:I3,\">0\")");
    s.set_cell("K1", "a", "");
    s.set_cell("L1", "1", "");
    s.set_cell("K2", "b", "");
    s.set_cell("L2", "2", "");
    s.set_cell("L3", "", "=VLOOKUP(\"b\",K1:L2,2,FALSE)");
    s.set_cell("M1", "10", "");
    s.set_cell("M2", "20", "");
    s.set_cell("M3", "30", "");
    s.set_cell("N1", "", "=INDEX(M1:M3,2)");
    s.set_cell("N2", "", "=MATCH(20,M1:M3,0)");
    s.set_cell("O1", "", "=SUM(MYRANGE)");
    s.set_cell("P1", "", "=A1");
    s.set_cell("Q1", "", "=P1");
    s.set_cell("R1", "", "=MEDIAN(H1:H3)");
    s.set_cell("S1", "", "=PMT(0.05/12,12,-1000)");
    s.set_cell("T1", "", "=DATE(2020,1,15)");
    s.set_cell("U1", "", "=YEAR(T1)");
    s.set_cell("V1", "", "=LEN(\"abc\")");
    s.set_cell("W1", "", "=CONCAT(\"a\",\"b\")");
    s.set_cell("X1", "", "=SQRT(9)");
    s.set_cell("Y1", "", "=SUMPRODUCT(H1:H2,I2:I3)");
    s.set_cell("Z1", "", "=STDEV(H1:H3)");
    s
}

#[cfg(test)]
mod calc_tests {
    use super::*;

    #[test]
    fn calc_sum_range_recalc() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("A2", "20", "");
        s.set_cell("A3", "", "=SUM(A1:A2)");
        recalc(&mut s);
        assert_eq!(s.cells["A3"].value, "30");
    }

    #[test]
    fn calc_average_min_max() {
        let mut s = EratSheet::empty();
        s.set_cell("B1", "2", "");
        s.set_cell("B2", "4", "");
        s.set_cell("B3", "", "=AVERAGE(B1:B2)");
        s.set_cell("B4", "", "=MIN(B1:B2)");
        s.set_cell("B5", "", "=MAX(B1:B2)");
        recalc(&mut s);
        assert_eq!(s.cells["B3"].value, "3");
        assert_eq!(s.cells["B4"].value, "2");
        assert_eq!(s.cells["B5"].value, "4");
    }

    #[test]
    fn avg_min_max_round() {
        let mut s = EratSheet::empty();
        s.set_cell("C1", "2", "");
        s.set_cell("C2", "4", "");
        s.set_cell("C3", "", "=AVERAGE(C1:C2)");
        s.set_cell("C4", "", "=MIN(C1:C2)");
        s.set_cell("C5", "", "=MAX(C1:C2)");
        s.set_cell("C6", "3.14159", "");
        s.set_cell("C7", "", "=ROUND(C6,2)");
        recalc(&mut s);
        assert_eq!(s.cells["C3"].value, "3");
        assert_eq!(s.cells["C4"].value, "2");
        assert_eq!(s.cells["C5"].value, "4");
        assert_eq!(s.cells["C7"].value, "3.14");
    }

    #[test]
    fn calc_count_and_if() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("A2", "x", "");
        s.set_cell("A3", "20", "");
        s.set_cell("B1", "", "=COUNT(A1:A3)");
        s.set_cell("B2", "", "=IF(A1>5,\"yes\",\"no\")");
        s.set_cell("B3", "", "=IF(A1<5,\"yes\",\"no\")");
        recalc(&mut s);
        assert_eq!(s.cells["B1"].value, "2");
        assert_eq!(s.cells["B2"].value, "yes");
        assert_eq!(s.cells["B3"].value, "no");
    }

    #[test]
    fn calc_countif() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("A2", "20", "");
        s.set_cell("A3", "10", "");
        s.set_cell("B1", "", "=COUNTIF(A1:A3,10)");
        s.set_cell("B2", "", "=COUNTIF(A1:A3,\">15\")");
        recalc(&mut s);
        assert_eq!(s.cells["B1"].value, "2");
        assert_eq!(s.cells["B2"].value, "1");
    }

    #[test]
    fn isblank_counta() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "1", "");
        s.set_cell("A2", "", "");
        s.set_cell("B1", "", "=ISBLANK(A2)");
        s.set_cell("B2", "", "=COUNTA(A1:A2)");
        recalc(&mut s);
        assert_eq!(s.cells["B1"].value, "TRUE");
        assert_eq!(s.cells["B2"].value, "1");
    }

    #[test]
    fn ifs_iferror() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("B1", "", "=IFS(A1>15,\"big\",A1>5,\"mid\")");
        s.set_cell("B2", "", "=IFERROR(VLOOKUP(\"x\",A1:A1,2),\"bad\")");
        recalc(&mut s);
        assert_eq!(s.cells["B1"].value, "mid");
        assert_eq!(s.cells["B2"].value, "bad");
    }

    #[test]
    fn text_left_upper() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "", "=LEFT(\"hello\",2)");
        s.set_cell("A2", "", "=UPPER(\"abc\")");
        recalc(&mut s);
        assert_eq!(s.cells["A1"].value, "he");
        assert_eq!(s.cells["A2"].value, "ABC");
    }

    #[test]
    fn power_pi() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "", "=POWER(2,3)");
        s.set_cell("A2", "", "=PI()");
        recalc(&mut s);
        assert_eq!(s.cells["A1"].value, "8");
        assert!(s.cells["A2"].value.starts_with("3.14"));
    }

    #[test]
    fn countifs_sumifs() {
        let mut s = EratSheet::empty();
        s.set_cell("F1", "a", "");
        s.set_cell("F2", "a", "");
        s.set_cell("G1", "1", "");
        s.set_cell("G2", "2", "");
        s.set_cell("H1", "", "=COUNTIFS(F1:F2,\"a\",G1:G2,\">0\")");
        s.set_cell("H2", "1", "");
        s.set_cell("H3", "2", "");
        s.set_cell("I1", "x", "");
        s.set_cell("I2", "1", "");
        s.set_cell("I3", "2", "");
        s.set_cell("J1", "", "=SUMIFS(H2:H3,I2:I3,\">0\")");
        recalc(&mut s);
        assert_eq!(s.cells["H1"].value, "2");
        assert_eq!(s.cells["J1"].value, "3");
    }

    #[test]
    fn vlookup_exact() {
        let mut s = EratSheet::empty();
        s.set_cell("K1", "a", "");
        s.set_cell("L1", "1", "");
        s.set_cell("K2", "b", "");
        s.set_cell("L2", "2", "");
        s.set_cell("L3", "", "=VLOOKUP(\"b\",K1:L2,2,FALSE)");
        recalc(&mut s);
        assert_eq!(s.cells["L3"].value, "2");
    }

    #[test]
    fn index_match() {
        let mut s = EratSheet::empty();
        s.set_cell("M1", "10", "");
        s.set_cell("M2", "20", "");
        s.set_cell("M3", "30", "");
        s.set_cell("N1", "", "=INDEX(M1:M3,2)");
        s.set_cell("N2", "", "=MATCH(20,M1:M3,0)");
        recalc(&mut s);
        assert_eq!(s.cells["N1"].value, "20");
        assert_eq!(s.cells["N2"].value, "2");
    }

    #[test]
    fn named_range_sum() {
        let mut s = EratSheet::empty();
        s.named_ranges.insert("DATA".into(), "A1:A2".into());
        s.set_cell("A1", "5", "");
        s.set_cell("A2", "7", "");
        s.set_cell("A3", "", "=SUM(DATA)");
        recalc(&mut s);
        assert_eq!(s.cells["A3"].value, "12");
    }

    #[test]
    fn circular_circ() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "", "=B1");
        s.set_cell("B1", "", "=A1");
        recalc(&mut s);
        assert_eq!(s.cells["A1"].value, ERR_CIRC);
        assert_eq!(s.cells["B1"].value, ERR_CIRC);
    }

    #[test]
    fn median_smoke() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "1", "");
        s.set_cell("A2", "2", "");
        s.set_cell("A3", "9", "");
        s.set_cell("B1", "", "=MEDIAN(A1:A3)");
        recalc(&mut s);
        assert_eq!(s.cells["B1"].value, "2");
    }

    #[test]
    fn pmt_smoke() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "", "=PMT(0.05/12,12,-1000)");
        recalc(&mut s);
        let v: f64 = s.cells["A1"].value.parse().unwrap();
        assert!(v > 80.0 && v < 90.0);
    }

    #[test]
    fn wave_ta_formulas_golden() {
        let mut s = build_wave_ta_golden_sheet();
        recalc(&mut s);
        let got = dump_wave_ta_keys(&s);
        let golden_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata/wave_ta_formulas.golden.txt");
        if std::env::var("UPDATE_GOLDEN").ok().as_deref() == Some("1") {
            std::fs::create_dir_all(golden_path.parent().unwrap()).ok();
            std::fs::write(&golden_path, &got).unwrap();
        }
        assert!(golden_path.exists(), "missing golden; run with UPDATE_GOLDEN=1");
        let want = std::fs::read_to_string(&golden_path).unwrap();
        assert_eq!(got, want, "golden mismatch; UPDATE_GOLDEN=1 to refresh");
    }

    #[test]
    fn wave_tb_and_xlookup_choose() {
        let mut s = EratSheet::empty();
        s.set_cell("A1", "10", "");
        s.set_cell("A2", "20", "");
        s.set_cell("B1", "x", "");
        s.set_cell("B2", "y", "");
        s.set_cell("C1", "", "=AND(A1>0,A2>0)");
        s.set_cell("C2", "", "=OR(A1<0,A2>15)");
        s.set_cell("C3", "", "=NOT(A1<0)");
        s.set_cell("C4", "", "=ABS(-5)");
        s.set_cell("C5", "", "=MOD(10,3)");
        s.set_cell("C6", "", "=INT(3.9)");
        s.set_cell("C7", "", "=XLOOKUP(\"y\",B1:B2,A1:A2)");
        s.set_cell("C8", "", "=CHOOSE(2,\"a\",\"b\",\"c\")");
        s.set_cell("C9", "", "=OFFSET(A1,1,0)");
        recalc(&mut s);
        assert_eq!(s.cells["C1"].value, "TRUE");
        assert_eq!(s.cells["C2"].value, "TRUE");
        assert_eq!(s.cells["C3"].value, "TRUE");
        assert_eq!(s.cells["C4"].value, "5");
        assert_eq!(s.cells["C5"].value, "1");
        assert_eq!(s.cells["C6"].value, "3");
        assert_eq!(s.cells["C7"].value, "20");
        assert_eq!(s.cells["C8"].value, "b");
        assert_eq!(s.cells["C9"].value, "20");
    }

    #[test]
    fn wave_nx_named_function_and_filter_scalar() {
        let mut s = EratSheet::empty();
        s.set_named_function("DOUBLE", "ARG1*2");
        s.set_cell("A1", "5", "");
        s.set_cell("A2", "10", "");
        s.set_cell("B1", "TRUE", "");
        s.set_cell("B2", "FALSE", "");
        s.set_cell("C1", "", "=DOUBLE(A1)");
        s.set_cell("C2", "", "=FILTER(A1:A2,B1:B2)");
        s.set_cell("C3", "", "=UNIQUE(A1:A2)");
        s.set_cell("C4", "", "=SORT(A2:A1)");
        recalc(&mut s);
        assert_eq!(s.cells["C1"].value, "10");
        assert_eq!(s.cells["C2"].value, "5");
        assert_eq!(s.cells["C3"].value, "5");
        assert_eq!(s.cells["C4"].value, "10");
    }
}
