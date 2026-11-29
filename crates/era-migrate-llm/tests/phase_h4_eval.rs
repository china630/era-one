//! H4 — LLM eval harness (mock / disabled). No network.

use std::path::PathBuf;

use era_migrate_llm::{eval_corpus_disabled, eval_corpus_mock};

fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/vba/corpus")
}

#[test]
fn eval_disabled_runs() {
    let report = eval_corpus_disabled(&corpus()).unwrap();
    assert_eq!(report.model, "disabled");
    assert!(!report.cases.is_empty());
    assert!(report.cases.iter().all(|c| c.accepted == 0));
}

#[test]
fn eval_mock_runs_offline() {
    let report = eval_corpus_mock(&corpus()).unwrap();
    assert_eq!(report.model, "mock");
    assert!(!report.cases.is_empty());
}
