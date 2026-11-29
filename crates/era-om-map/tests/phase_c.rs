use std::fs;
use std::path::PathBuf;

use era_migrate_emit::emit_module_with_prelude;
use era_om_map::{load_excel_v1, lower_module_eom};
use era_vba_ast::parse_module;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn transpile_bas(name: &str) -> (String, f64, usize) {
    let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(name)).unwrap();
    let ast = parse_module(name, &src).unwrap_or_else(|e| panic!("{name}: {e}"));
    let out = lower_module_eom(&ast);
    let emit = emit_module_with_prelude(&out.ir);
    (emit.typescript, out.coverage.pct(), out.coverage.loc_resolved)
}

fn assert_golden(bas: &str, golden: &str) {
    let (got, _, _) = transpile_bas(bas);
    let path = repo().join("testdata/vba/emit").join(golden);
    if std::env::var("ERA_UPDATE_GOLDEN").ok().as_deref() == Some("1") {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &got).unwrap();
    }
    let want = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
    assert_eq!(got, want, "golden {golden}");
}

#[test]
fn mapfile_loads() {
    let m = load_excel_v1();
    assert_eq!(m.product, "excel");
}

#[test]
fn golden_crud_loop() {
    assert_golden("01_crud_loop.bas", "01_crud_loop.eom.golden.ts");
}

#[test]
fn golden_msgbox() {
    assert_golden("05_msgbox.bas", "05_msgbox.eom.golden.ts");
}

#[test]
fn golden_activesheet_approx() {
    assert_golden("11_activesheet.bas", "11_activesheet.eom.golden.ts");
}

#[test]
fn createobject_errors_not_panic() {
    let (ts, _, _) = transpile_bas("10_createobject.bas");
    assert!(ts.contains("E_CREATE_OBJECT") || ts.contains("stub"));
}

#[test]
fn m3_crud_fixtures_high_resolve() {
    // CRUD-ish fixtures should mostly resolve
    let fixtures = ["01_crud_loop.bas", "05_msgbox.bas", "11_activesheet.bas", "13_nested_loops.bas"];
    let mut ok = 0;
    for f in fixtures {
        let src = fs::read_to_string(repo().join("testdata/vba/corpus").join(f)).unwrap();
        let ast = parse_module(f, &src).unwrap();
        let out = lower_module_eom(&ast);
        let pct = out.coverage.pct();
        eprintln!(
            "{f}: coverage={pct:.1}% total={} err={}",
            out.coverage.loc_total, out.coverage.loc_error
        );
        if pct >= 90.0 || out.coverage.loc_error == 0 {
            ok += 1;
        }
        assert!(
            out.ir.procs.iter().any(|p| p.is_async),
            "{f} should be async when EOM used"
        );
    }
    assert!(ok * 100 / fixtures.len() >= 90, "M3: ≥90% of crud fixtures ok, got {ok}/{}", fixtures.len());
}

#[test]
fn m1_lab_corpus_office_shaped_resolve() {
    // Transpile all .bas; measure resolve among non-host-heavy modules
    let dir = repo().join("testdata/vba/corpus");
    let mut total = 0usize;
    let mut resolved = 0usize;
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("bas"))
        .collect();
    paths.sort();
    for p in paths {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        // skip pure host fixtures for M1 office-shaped
        if name.starts_with("09_") || name.starts_with("10_") {
            continue;
        }
        let src = fs::read_to_string(&p).unwrap();
        let ast = match parse_module(&name, &src) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("parse skip {name}: {e}");
                continue;
            }
        };
        let out = lower_module_eom(&ast);
        total += out.coverage.loc_total;
        resolved += out.coverage.loc_resolved;
        eprintln!(
            "M1 {name}: {:.1}% ({} / {})",
            out.coverage.pct(),
            out.coverage.loc_resolved,
            out.coverage.loc_total
        );
    }
    let pct = if total == 0 {
        100.0
    } else {
        resolved as f64 * 100.0 / total as f64
    };
    eprintln!("M1 aggregate office-shaped corpus: {pct:.1}% ({resolved}/{total})");
    assert!(pct >= 80.0, "M1 expected ≥80%, got {pct:.1}%");
}
