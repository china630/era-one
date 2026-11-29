//! Optional LLM rewrite for unresolved VBA stubs → Era Script (Phase E / ADR-0032).
//!
//! **Air-gap:** default off. HTTP adapter accepts **localhost / 127.0.0.1 / ::1 only**.
//! Cloud phone-home is a hard error. CI/M4 = LLM disabled (deterministic goldens).

mod eval;
mod http;
mod mock;
mod pass;
mod prompt;
mod validate;

pub use eval::{eval_corpus_disabled, eval_corpus_mock, EvalCaseResult, EvalReport};
pub use http::{assert_on_prem_url, OnPremHttpLlm};
pub use mock::MockLlmRewrite;
pub use pass::{apply_llm_pass, LlmPassReport};
pub use prompt::{build_prompt, EOM_SCHEMA_SUMMARY, FORBIDDEN_APIS};
pub use validate::{validate_snippet, ValidateResult};

use era_vba_ast::EraStmt;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("LLM disabled (Solo default / M4 path)")]
    Disabled,
    #[error("on-prem URL rejected: {0}")]
    ForbiddenUrl(String),
    #[error("LLM transport: {0}")]
    Transport(String),
    #[error("LLM response invalid: {0}")]
    BadResponse(String),
    #[error("no rewrite for this stub")]
    NoRewrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteRequest {
    pub module_name: String,
    pub proc_name: String,
    pub stub_reason: String,
    pub stub_text: String,
    pub stub_code: String,
    pub eom_version: String,
}

#[derive(Debug, Clone)]
pub enum RewritePayload {
    /// Deterministic IR replacement (mock / structured).
    Stmts(Vec<EraStmt>),
    /// Raw TypeScript body lines — must pass [`validate_snippet`].
    Typescript { code: String, model_id: String },
}

/// E1: subtree/stub → EraIr stmts or validated TS.
pub trait LlmRewrite: Send + Sync {
    fn rewrite(&self, req: &RewriteRequest) -> Result<RewritePayload, LlmError>;
}

/// E5: never rewrites — Solo / CI default.
pub struct DisabledLlm;

impl LlmRewrite for DisabledLlm {
    fn rewrite(&self, _req: &RewriteRequest) -> Result<RewritePayload, LlmError> {
        Err(LlmError::Disabled)
    }
}
