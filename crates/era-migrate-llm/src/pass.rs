//! Walk EraIr stubs → LLM rewrite → validate → replace or keep stub + WARN.

use era_vba_ast::{EraIrModule, EraStmt};
use serde::Serialize;

use crate::prompt::build_prompt;
use crate::validate::validate_snippet;
use crate::{LlmError, LlmRewrite, RewritePayload, RewriteRequest};

#[derive(Debug, Clone, Default, Serialize)]
pub struct LlmPassReport {
    pub attempted: usize,
    pub accepted: usize,
    pub rejected: usize,
    pub skipped: usize,
    pub diagnostics: Vec<String>,
}

/// Apply optional LLM pass to stub statements. Deterministic path: use [`crate::DisabledLlm`].
pub fn apply_llm_pass(ir: &mut EraIrModule, llm: &dyn LlmRewrite) -> LlmPassReport {
    let mut report = LlmPassReport::default();
    let module_name = ir.name.clone();

    for proc in &mut ir.procs {
        let proc_name = proc.name.clone();
        let mut new_body = Vec::with_capacity(proc.body.len());
        for stmt in std::mem::take(&mut proc.body) {
            match stmt {
                EraStmt::Stub {
                    reason,
                    text,
                    code,
                } => {
                    report.attempted += 1;
                    let req = RewriteRequest {
                        module_name: module_name.clone(),
                        proc_name: proc_name.clone(),
                        stub_reason: reason.clone(),
                        stub_text: text.clone(),
                        stub_code: code.clone(),
                        eom_version: "1.0".into(),
                    };
                    // Prompt built for adapters / audit (mock ignores).
                    let _prompt = build_prompt(&req);
                    match llm.rewrite(&req) {
                        Ok(RewritePayload::Stmts(sts)) if !sts.is_empty() => {
                            report.accepted += 1;
                            report.diagnostics.push(format!(
                                "W_LLM_REWRITTEN: {proc_name} stub[{code}] → {} stmt(s)",
                                sts.len()
                            ));
                            new_body.extend(sts);
                        }
                        Ok(RewritePayload::Typescript { code: ts, model_id }) => {
                            let v = validate_snippet(&ts);
                            if v.ok {
                                report.accepted += 1;
                                report.diagnostics.push(format!(
                                    "W_LLM_REWRITTEN: {proc_name} via {model_id}"
                                ));
                                new_body.push(EraStmt::RawTs {
                                    code: ts.trim().to_string(),
                                    source: model_id,
                                });
                            } else {
                                report.rejected += 1;
                                let why = v.reason.unwrap_or_else(|| "validate failed".into());
                                report.diagnostics.push(format!(
                                    "W_LLM_REJECTED: {proc_name} stub[{code}] — {why} (kept stub)"
                                ));
                                new_body.push(EraStmt::Stub { reason, text, code });
                            }
                        }
                        Ok(RewritePayload::Stmts(_)) => {
                            report.skipped += 1;
                            new_body.push(EraStmt::Stub { reason, text, code });
                        }
                        Err(LlmError::Disabled) | Err(LlmError::NoRewrite) => {
                            report.skipped += 1;
                            new_body.push(EraStmt::Stub { reason, text, code });
                        }
                        Err(e) => {
                            report.rejected += 1;
                            report.diagnostics.push(format!(
                                "W_LLM_REJECTED: {proc_name} stub[{code}] — {e} (kept stub)"
                            ));
                            new_body.push(EraStmt::Stub { reason, text, code });
                        }
                    }
                }
                other => new_body.push(other),
            }
        }
        proc.body = new_body;
        // Recompute async after LLM may inject effectful ops.
        proc.is_async = proc.body.iter().any(era_om_map_effectful);
    }

    for d in &report.diagnostics {
        ir.diagnostics.push(d.clone());
    }
    report
}

fn era_om_map_effectful(s: &EraStmt) -> bool {
    // Local copy to avoid hard dep cycle; keep in sync with era_om_map::stmt_is_effectful.
    match s {
        EraStmt::OmSetValues { .. }
        | EraStmt::OmGetValues { .. }
        | EraStmt::OmClear { .. }
        | EraStmt::UiMsgBox { .. }
        | EraStmt::UiInputBox { .. }
        | EraStmt::UiOpenModal { .. }
        | EraStmt::DocSetText { .. }
        | EraStmt::DocGetText { .. }
        | EraStmt::DocInsertAfter { .. }
        | EraStmt::DocClear { .. }
        | EraStmt::Call {
            effectful: true, ..
        } => true,
        EraStmt::RawTs { code, .. } => {
            code.contains("await") || code.contains("workbook") || code.contains("ui.")
        }
        EraStmt::ForRange { body, .. } => body.iter().any(era_om_map_effectful),
        EraStmt::If {
            then_body,
            else_body,
            ..
        } => {
            then_body.iter().any(era_om_map_effectful)
                || else_body.iter().any(era_om_map_effectful)
        }
        _ => false,
    }
}
