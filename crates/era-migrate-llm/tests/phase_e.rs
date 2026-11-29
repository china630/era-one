//! Phase E — LLM optional path; M4 = LLM off stays golden-stable.

use std::fs;
use std::path::PathBuf;

use era_migrate_emit::emit_module_with_prelude;
use era_migrate_llm::{
    apply_llm_pass, assert_on_prem_url, build_prompt, validate_snippet, DisabledLlm, MockLlmRewrite,
    RewriteRequest,
};
use era_om_map::lower_module_eom;
use era_vba_ast::{parse_module, EraStmt};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lower_bas(name: &str) -> era_om_map::LowerOutput {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(name)).unwrap();
    let ast = parse_module(name, &src).unwrap();
    lower_module_eom(&ast)
}

#[test]
fn e5_disabled_is_noop_m4() {
    let mut out = lower_bas("01_crud_loop.bas");
    let before = emit_module_with_prelude(&out.ir).typescript;
    let report = apply_llm_pass(&mut out.ir, &DisabledLlm);
    assert_eq!(report.accepted, 0);
    let after = emit_module_with_prelude(&out.ir).typescript;
    assert_eq!(before, after, "M4: LLM off must be bit-stable");
}

#[test]
fn form_show_maps_open_modal_without_llm() {
    // Phase F deterministic path — Form.Show is not an LLM stub anymore.
    let out = lower_bas("14_form_show.bas");
    let ts = emit_module_with_prelude(&out.ir).typescript;
    assert!(ts.contains("ui.openModal(\"frmExport\")"), "got:\n{ts}");
    assert!(!ts.contains("// stub ["), "should not stub form.Show:\n{ts}");
}

#[test]
fn e1_mock_rewrites_synthetic_form_stub() {
    let mut out = lower_bas("01_crud_loop.bas");
    // Inject a form-like stub the mock knows how to rewrite.
    if let Some(p) = out.ir.procs.first_mut() {
        p.body.push(EraStmt::Stub {
            reason: "unmapped_side_effect".into(),
            text: r#"Member { base: Name("frmLegacy"), field: "Show" }"#.into(),
            code: "E_UNSUPPORTED_OM".into(),
        });
    }
    let report = apply_llm_pass(&mut out.ir, &MockLlmRewrite);
    assert!(report.accepted >= 1, "{report:?}");
    let ts = emit_module_with_prelude(&out.ir).typescript;
    assert!(ts.contains("ui.msgBox") || ts.contains("TODO form:"));
}

#[test]
fn e2_prompt_contains_schema_and_forbidden() {
    let req = RewriteRequest {
        module_name: "M".into(),
        proc_name: "P".into(),
        stub_reason: "x".into(),
        stub_text: "frm.Show".into(),
        stub_code: "E_UNSUPPORTED_OM".into(),
        eom_version: "1.0".into(),
    };
    let p = build_prompt(&req);
    assert!(p.contains("workbook.sheet"));
    assert!(p.contains("FORBIDDEN"));
    assert!(p.contains("air-gapped") || p.contains("ON-PREM"));
    assert!(p.contains("frm.Show"));
}

#[test]
fn e3_validate_rejects_egress_keeps_policy() {
    assert!(validate_snippet(r#"await ui.msgBox("ok");"#).ok);
    assert!(!validate_snippet("await fetch(\"https://x\");").ok);
    assert!(!validate_snippet("import fs from \"fs\";\n1;").ok);
}

#[test]
fn e4_on_prem_url_gate() {
    assert!(assert_on_prem_url("http://127.0.0.1:8080/v1").is_ok());
    assert!(assert_on_prem_url("https://api.openai.com/v1").is_err());
}

#[test]
fn mock_does_not_rewrite_createobject() {
    let mut out = lower_bas("10_createobject.bas");
    let report = apply_llm_pass(&mut out.ir, &MockLlmRewrite);
    assert_eq!(report.accepted, 0);
    let ts = emit_module_with_prelude(&out.ir).typescript;
    assert!(
        ts.contains("E_CREATE_OBJECT") || ts.contains("stub"),
        "COM stub must remain:\n{ts}"
    );
}

#[test]
fn m4_crud_golden_unchanged_with_disabled() {
    let mut out = lower_bas("01_crud_loop.bas");
    apply_llm_pass(&mut out.ir, &DisabledLlm);
    let got = emit_module_with_prelude(&out.ir).typescript;
    let want =
        fs::read_to_string(repo().join("testdata/vba/emit/01_crud_loop.eom.golden.ts")).unwrap();
    assert_eq!(got, want, "M4 golden must match with LLM off");
}
