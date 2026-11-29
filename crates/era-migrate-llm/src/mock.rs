//! Deterministic mock rewrite for CI / Solo opt-in demos (not a real model).

use era_vba_ast::{EraExpr, EraStmt};

use crate::{LlmError, LlmRewrite, RewritePayload, RewriteRequest};

pub struct MockLlmRewrite;

impl LlmRewrite for MockLlmRewrite {
    fn rewrite(&self, req: &RewriteRequest) -> Result<RewritePayload, LlmError> {
        // Never "improve" host interop — must stay error stubs.
        if req.stub_code.starts_with('E')
            && (req.stub_code.contains("CREATE_OBJECT")
                || req.stub_code.contains("WIN32")
                || req.stub_text.to_ascii_lowercase().contains("createobject"))
        {
            return Err(LlmError::NoRewrite);
        }

        let text = req.stub_text.to_ascii_lowercase();
        // Form.Show / .Show side-effects → UI placeholder (approx, Phase F will replace).
        if text.contains("show")
            && (text.contains("frm") || text.contains("form") || req.stub_reason.contains("side"))
        {
            let form = extract_form_name(&req.stub_text).unwrap_or_else(|| "Form".into());
            return Ok(RewritePayload::Stmts(vec![EraStmt::UiMsgBox {
                text: EraExpr::LitStr {
                    value: format!("TODO form:{form}"),
                },
            }]));
        }

        Err(LlmError::NoRewrite)
    }
}

fn extract_form_name(stub_text: &str) -> Option<String> {
    // Debug dumps look like: Method { base: Name("frmExport"), method: "Show", ...}
    if let Some(i) = stub_text.find("Name(\"") {
        let rest = &stub_text[i + 6..];
        let end = rest.find('"')?;
        return Some(rest[..end].to_string());
    }
    // Or Identifier.Show
    for part in stub_text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if part.to_ascii_lowercase().starts_with("frm") || part.ends_with("Form") {
            return Some(part.to_string());
        }
    }
    None
}
