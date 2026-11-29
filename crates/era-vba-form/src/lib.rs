//! FormIR lite — parse VBA/VB6-ish `.frm` text → JSON modal schema (Phase F).
//! Not a UserForm runtime. ADR-0032.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FormParseError {
    #[error("form parse: {0}")]
    Msg(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormIr {
    pub name: String,
    /// Always `modal` in v1.
    pub kind: String,
    pub title: String,
    pub controls: Vec<FormControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormControl {
    pub id: String,
    /// `button` | `textbox` | `label` | `checkbox` | `unknown`
    #[serde(rename = "type")]
    pub control_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Bundle entry for ProjectBundle.forms / Studio.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormBundleEntry {
    pub name: String,
    pub form_ir: FormIr,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_ref: Option<String>,
}

/// Parse lite `.frm` source (ERA lab dialect + common VB6 Caption lines).
pub fn parse_frm(name_hint: &str, source: &str) -> Result<FormIr, FormParseError> {
    let mut name = name_hint.trim().to_string();
    if name.is_empty() {
        name = "Form1".into();
    }
    // strip extension from hint
    if let Some(stem) = std::path::Path::new(&name)
        .file_stem()
        .and_then(|s| s.to_str())
    {
        name = stem.to_string();
    }

    let mut title = name.clone();
    let mut controls = Vec::new();
    let mut cur_ctrl: Option<(String, String, Option<String>)> = None; // id, type, label

    for raw in source.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('\'') || line.starts_with("VERSION") {
            continue;
        }
        // Begin Form Name / Begin {guid} Name / Begin MSForms.CommandButton id
        if let Some(rest) = line.strip_prefix("Begin ") {
            let rest = rest.trim();
            let parts: Vec<_> = rest.split_whitespace().collect();
            let is_form = parts
                .first()
                .is_some_and(|p| p.eq_ignore_ascii_case("Form") || p.starts_with('{'));
            if is_form {
                if let Some(n) = parts.last() {
                    if !n.starts_with('{') && !n.eq_ignore_ascii_case("Form") {
                        name = (*n).to_string();
                        if title == "Form1" || title.is_empty() {
                            title = name.clone();
                        }
                    }
                }
                continue;
            }
            // control begin
            let (ctype, id) = parse_begin_control(rest)?;
            if let Some((cid, ct, lab)) = cur_ctrl.take() {
                controls.push(FormControl {
                    id: cid,
                    control_type: ct,
                    label: lab,
                });
            }
            cur_ctrl = Some((id, ctype, None));
            continue;
        }
        if line.eq_ignore_ascii_case("End") {
            if let Some((cid, ct, lab)) = cur_ctrl.take() {
                controls.push(FormControl {
                    id: cid,
                    control_type: ct,
                    label: lab,
                });
            }
            continue;
        }
        if let Some(cap) = parse_prop(line, "Caption") {
            if let Some((_, _, lab)) = cur_ctrl.as_mut() {
                *lab = Some(cap);
            } else {
                title = cap;
            }
            continue;
        }
        // ERA lite: Control CommandButton cmdOk Caption="OK"
        if let Some(rest) = line.strip_prefix("Control ") {
            let (ctype, id, lab) = parse_control_shorthand(rest)?;
            controls.push(FormControl {
                id,
                control_type: ctype,
                label: lab,
            });
        }
    }
    if let Some((cid, ct, lab)) = cur_ctrl.take() {
        controls.push(FormControl {
            id: cid,
            control_type: ct,
            label: lab,
        });
    }

    Ok(FormIr {
        name,
        kind: "modal".into(),
        title,
        controls,
        source_path: None,
    })
}

pub fn parse_frm_file(path: &std::path::Path) -> Result<FormIr, FormParseError> {
    let src = std::fs::read_to_string(path)
        .map_err(|e| FormParseError::Msg(format!("{}: {e}", path.display())))?;
    let mut ir = parse_frm(
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Form1"),
        &src,
    )?;
    ir.source_path = Some(path.display().to_string());
    Ok(ir)
}

pub fn form_to_json(ir: &FormIr) -> serde_json::Value {
    serde_json::to_value(ir).unwrap_or(serde_json::json!({}))
}

pub fn bundle_entry(ir: FormIr, raw_ref: Option<String>) -> FormBundleEntry {
    FormBundleEntry {
        name: ir.name.clone(),
        form_ir: ir,
        raw_ref,
    }
}

fn parse_begin_control(rest: &str) -> Result<(String, String), FormParseError> {
    // MSForms.CommandButton cmdOk  OR  CommandButton cmdOk
    let parts: Vec<_> = rest.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(FormParseError::Msg(format!("bad Begin control: {rest}")));
    }
    let type_tok = parts[0];
    let id = parts[1].to_string();
    Ok((map_control_type(type_tok), id))
}

fn parse_control_shorthand(rest: &str) -> Result<(String, String, Option<String>), FormParseError> {
    // CommandButton cmdOk Caption="OK"
    let mut parts = rest.split_whitespace();
    let ctype = map_control_type(parts.next().unwrap_or("Unknown"));
    let id = parts.next().unwrap_or("ctrl").to_string();
    let rem: String = parts.collect::<Vec<_>>().join(" ");
    let label = parse_prop(&rem, "Caption");
    if id.is_empty() {
        return Err(FormParseError::Msg("control missing id".into()));
    }
    Ok((ctype, id, label))
}

fn map_control_type(tok: &str) -> String {
    let t = tok.rsplit('.').next().unwrap_or(tok).to_ascii_lowercase();
    match t.as_str() {
        "commandbutton" | "button" => "button".into(),
        "textbox" | "textfield" => "textbox".into(),
        "label" => "label".into(),
        "checkbox" | "checkboxed" => "checkbox".into(),
        "combobox" | "listbox" => "unknown".into(),
        other => {
            if other.contains("button") {
                "button".into()
            } else if other.contains("text") {
                "textbox".into()
            } else {
                "unknown".into()
            }
        }
    }
}

fn parse_prop(line: &str, key: &str) -> Option<String> {
    let line = line.trim();
    let prefix = format!("{key}");
    // Caption = "..."
    let lower = line.to_ascii_lowercase();
    let key_l = key.to_ascii_lowercase();
    if !lower.starts_with(&key_l) {
        // Caption="..."
        if let Some(rest) = line.strip_prefix(&format!("{prefix}=")) {
            return Some(strip_quotes(rest.trim()));
        }
        return None;
    }
    let after = line[key.len()..].trim_start();
    let after = after.strip_prefix('=').unwrap_or(after).trim();
    Some(strip_quotes(after))
}

fn strip_quotes(s: &str) -> String {
    let s = s.trim().trim_matches('"').trim_matches('\'').to_string();
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_era_lite_frm() {
        let src = r#"
Begin Form frmExport
  Caption = "Export Options"
  Control CommandButton cmdOk Caption="OK"
  Control TextBox txtPath Caption="Path"
  Control Label lblStatus Caption="Ready"
End
"#;
        let ir = parse_frm("frmExport.frm", src).unwrap();
        assert_eq!(ir.name, "frmExport");
        assert_eq!(ir.title, "Export Options");
        assert_eq!(ir.controls.len(), 3);
        assert_eq!(ir.controls[0].control_type, "button");
        assert_eq!(ir.controls[0].label.as_deref(), Some("OK"));
    }
}
