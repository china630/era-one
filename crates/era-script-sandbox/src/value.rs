//! Host values for EraIr evaluation.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum HostValue {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    /// 1-based VBA-ish 2D array from Range.getValues (rows → cols).
    Array2d(Vec<Vec<HostValue>>),
}

impl HostValue {
    pub fn as_f64(&self) -> f64 {
        match self {
            HostValue::Number(n) => *n,
            HostValue::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            HostValue::Str(s) => s.parse().unwrap_or(0.0),
            HostValue::Null => 0.0,
            HostValue::Array2d(a) => a
                .first()
                .and_then(|r| r.first())
                .map(|v| v.as_f64())
                .unwrap_or(0.0),
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            HostValue::Bool(b) => *b,
            HostValue::Number(n) => *n != 0.0,
            HostValue::Str(s) => !s.is_empty() && s != "0" && !s.eq_ignore_ascii_case("false"),
            HostValue::Null => false,
            HostValue::Array2d(_) => true,
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            HostValue::Null => String::new(),
            HostValue::Bool(b) => b.to_string(),
            HostValue::Number(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{}", *n as i64)
                } else {
                    n.to_string()
                }
            }
            HostValue::Str(s) => s.clone(),
            HostValue::Array2d(a) => format!("[{}x{}]", a.len(), a.first().map(|r| r.len()).unwrap_or(0)),
        }
    }

    pub fn display_cell(&self) -> String {
        self.as_string()
    }
}

pub type Env = BTreeMap<String, HostValue>;
