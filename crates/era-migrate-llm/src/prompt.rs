//! E2: Prompt = EOM schema + forbidden APIs + local-only policy.

use crate::RewriteRequest;

pub const EOM_SCHEMA_SUMMARY: &str = r#"
EOM v1 (@era/script) — ONLY these surfaces:
  workbook.sheet(name|index).range(a1).getValues()/setValues(v)/clear()
  range.offset(rows, cols); range.column|row|address
  sheet.on("change"|"selectionChange", handler)
  workbook.on("open"|"beforeClose", handler)
  ui.msgBox(text); ui.inputBox(prompt)
  registerUdf(name, fn)
Async: effectful ops use await inside async function.
"#;

pub const FORBIDDEN_APIS: &str = r#"
FORBIDDEN in emitted TypeScript (hard reject):
  createObject, GetObject, ActiveX, WScript, Shell
  fetch(, XMLHttpRequest, WebSocket, Deno., process.env
  require(, import( that is not from "@era/script"
  eval(, Function(, fs., child_process, net.
  VBA runtime / COM / Win32 Declare
"#;

pub fn build_prompt(req: &RewriteRequest) -> String {
    format!(
        r#"You are ERA Office Script Migration assistant (ADR-0032).
Environment: ON-PREM / air-gapped. Do not suggest cloud APIs or egress.
Rewrite ONE unresolved VBA stub into Era Script TypeScript statements only
(no markdown fences, no imports, no function wrapper).

{EOM_SCHEMA_SUMMARY}
{FORBIDDEN_APIS}

Module: {module}
Proc: {proc}
Stub code: {code}
Stub reason: {reason}
Stub text:
{text}

Return only TypeScript statement(s) using @era/script host (`workbook`, `ui`) if needed.
If impossible under EOM, reply exactly: NO_REWRITE
"#,
        module = req.module_name,
        proc = req.proc_name,
        code = req.stub_code,
        reason = req.stub_reason,
        text = req.stub_text,
    )
}
