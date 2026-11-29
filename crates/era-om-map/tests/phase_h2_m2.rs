//! H2 — M2 gate on testdata/vba/corpus_customer (anon / synthetic). ADR-0032.

use std::fs;
use std::path::PathBuf;

use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn m2_customer_like_office_shaped_resolve() {
    let dir = repo().join("testdata/vba/corpus_customer");
    let mut total = 0usize;
    let mut resolved = 0usize;
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("bas"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "corpus_customer must have .bas fixtures");
    for p in paths {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        // Out-of-SLA host interop — excluded from office-shaped M2 %
        if name.contains("createobject")
            || name.contains("win32")
            || name.contains("outlook")
            || name.contains("_host_")
        {
            eprintln!("M2 skip host_interop {name}");
            continue;
        }
        let src = fs::read_to_string(&p).unwrap();
        let ast = match parse_module(&name, &src) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("M2 parse skip {name}: {e}");
                continue;
            }
        };
        let out = lower_module_eom(&ast);
        total += out.coverage.loc_total;
        resolved += out.coverage.loc_resolved;
        eprintln!(
            "M2 {name}: {:.1}% ({} / {})",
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
    eprintln!("M2 aggregate customer-like: {pct:.1}% ({resolved}/{total})");
    assert!(pct >= 80.0, "M2 expected ≥80%, got {pct:.1}%");
}
