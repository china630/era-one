//! H4 — on-prem LLM eval harness (mock CI; HTTP opt-in). ADR-0032 / air-gap.

use crate::{apply_llm_pass, DisabledLlm, LlmRewrite, MockLlmRewrite};
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct EvalCaseResult {
    pub file: String,
    pub attempted: usize,
    pub accepted: usize,
    pub rejected: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvalReport {
    pub model: String,
    pub cases: Vec<EvalCaseResult>,
    pub honesty: &'static str,
}

/// Run mock rewriter over corpus `.bas` files; never opens network.
pub fn eval_corpus_mock(dir: &Path) -> anyhow::Result<EvalReport> {
    eval_corpus_with(dir, &MockLlmRewrite, "mock")
}

/// Explicit Disabled path — M4 / CI default.
pub fn eval_corpus_disabled(dir: &Path) -> anyhow::Result<EvalReport> {
    eval_corpus_with(dir, &DisabledLlm, "disabled")
}

fn eval_corpus_with(
    dir: &Path,
    llm: &dyn LlmRewrite,
    model: &str,
) -> anyhow::Result<EvalReport> {
    let mut cases = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("bas"))
        .collect();
    paths.sort();
    for p in paths {
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("mod")
            .to_string();
        let src = std::fs::read_to_string(&p)?;
        let ast = match parse_module(&name, &src) {
            Ok(a) => a,
            Err(_) => continue,
        };
        let mut out = lower_module_eom(&ast);
        let report = apply_llm_pass(&mut out.ir, llm);
        cases.push(EvalCaseResult {
            file: name,
            attempted: report.attempted,
            accepted: report.accepted,
            rejected: report.rejected,
            skipped: report.skipped,
        });
    }
    Ok(EvalReport {
        model: model.into(),
        cases,
        honesty: "eval harness — mock/disabled in CI; OnPremHttpLlm only on loopback",
    })
}
