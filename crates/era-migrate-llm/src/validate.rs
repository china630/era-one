//! E3: Post-validate LLM TypeScript — allowlist imports / forbid egress APIs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidateResult {
    pub ok: bool,
    pub reason: Option<String>,
}

const FORBIDDEN_SUBSTR: &[&str] = &[
    "createobject",
    "getobject",
    "activex",
    "wscript",
    "xmlhttprequest",
    "websocket",
    "deno.",
    "process.env",
    "child_process",
    "node:fs",
    "node:net",
    "node:http",
    "require(",
    "eval(",
    "function(",
    "import(",
    "fetch(",
    "fs.",
    "net.",
];

/// Validate a snippet intended as function-body statements (no module imports expected).
pub fn validate_snippet(ts: &str) -> ValidateResult {
    let trimmed = ts.trim();
    if trimmed.is_empty() {
        return ValidateResult {
            ok: false,
            reason: Some("empty snippet".into()),
        };
    }
    if trimmed.eq_ignore_ascii_case("NO_REWRITE") {
        return ValidateResult {
            ok: false,
            reason: Some("model declined".into()),
        };
    }
    let lower = trimmed.to_ascii_lowercase();
    for bad in FORBIDDEN_SUBSTR {
        if lower.contains(bad) {
            return ValidateResult {
                ok: false,
                reason: Some(format!("forbidden API: {bad}")),
            };
        }
    }
    // Disallow import statements except we don't expect any; reject all imports.
    for line in trimmed.lines() {
        let l = line.trim().to_ascii_lowercase();
        if l.starts_with("import ") {
            if l.contains("@era/script") {
                return ValidateResult {
                    ok: false,
                    reason: Some("imports not allowed in stub rewrite (module already imports)".into()),
                };
            }
            return ValidateResult {
                ok: false,
                reason: Some("non-allowlisted import".into()),
            };
        }
        if l.starts_with("export ") {
            return ValidateResult {
                ok: false,
                reason: Some("export not allowed in stub rewrite".into()),
            };
        }
    }
    // Lightweight brace balance
    let mut depth = 0i32;
    for c in trimmed.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return ValidateResult {
                ok: false,
                reason: Some("unbalanced braces".into()),
            };
        }
    }
    if depth != 0 {
        return ValidateResult {
            ok: false,
            reason: Some("unbalanced braces".into()),
        };
    }
    ValidateResult {
        ok: true,
        reason: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ui_msgbox() {
        assert!(validate_snippet(r#"await ui.msgBox("form");"#).ok);
    }

    #[test]
    fn rejects_fetch() {
        let r = validate_snippet("await fetch(\"https://evil\");");
        assert!(!r.ok);
    }

    #[test]
    fn rejects_createobject() {
        assert!(!validate_snippet("createObject(\"Excel.Application\");").ok);
    }
}
