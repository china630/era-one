use std::fs;
use std::path::PathBuf;

use era_migrate_emit::emit_module_with_prelude;
use era_vba_ast::{lower_module, parse_module};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn assert_ts_golden(fixture_bas: &str, golden_name: &str) {
    let src = fs::read_to_string(repo_root().join("testdata/vba/corpus").join(fixture_bas)).unwrap();
    let ast = parse_module(golden_name, &src).unwrap_or_else(|e| panic!("{fixture_bas}: {e}"));
    let ir = lower_module(&ast);
    let emit = emit_module_with_prelude(&ir);
    let golden_path = repo_root().join("testdata/vba/emit").join(golden_name);
    let got = emit.typescript;
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::create_dir_all(golden_path.parent().unwrap()).unwrap();
        fs::write(&golden_path, &got).unwrap();
    }
    let want = fs::read_to_string(&golden_path).unwrap_or_else(|_| {
        panic!(
            "missing {}; set ERA_UPDATE_GOLDEN=1",
            golden_path.display()
        )
    });
    assert_eq!(got, want, "golden mismatch for {golden_name}");
}

#[test]
fn golden_select_case() {
    assert_ts_golden("04_select_case.bas", "04_select_case.golden.ts");
}

#[test]
fn golden_string_math() {
    assert_ts_golden("12_string_math.bas", "12_string_math.golden.ts");
}

#[test]
fn golden_pure_for_if() {
    // Dedicated pure fixture without OM
    let src = r#"
Option Explicit
Public Function SumTo(n As Long) As Long
    Dim i As Long
    Dim total As Long
    total = 0
    For i = 1 To n
        If i > 0 Then
            total = total + i
        End If
    Next i
    SumTo = total
End Function
"#;
    let ast = parse_module("SumTo", src).unwrap();
    let ir = lower_module(&ast);
    let emit = emit_module_with_prelude(&ir);
    let golden_path = repo_root().join("testdata/vba/emit/pure_sumto.golden.ts");
    let got = emit.typescript;
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::create_dir_all(golden_path.parent().unwrap()).unwrap();
        fs::write(&golden_path, &got).unwrap();
    }
    let want = fs::read_to_string(&golden_path).expect("pure_sumto golden");
    assert_eq!(got, want);
}

#[test]
fn fuzz_smoke_parser_does_not_panic() {
    let samples = [
        "",
        "Sub A\nEnd Sub\n",
        "Public Function X() As Long\nX = 1\nEnd Function\n",
        "%%%%",
        "For i = 1 To 10\nNext\n",
        "Select Case x\nCase Else\nEnd Select\n",
    ];
    for s in samples {
        let _ = parse_module("fuzz", s);
    }
}
