//! ERA VBA migrate CLI — Phase A–G (ADR-0032).

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use era_migrate_emit::{
    emit_module_with_prelude, link_udf_hits, manifest_from_ir, ManifestEvent, ManifestUdf,
    ManifestUdfLink, MigrateManifest,
};
use era_migrate_llm::{
    apply_llm_pass, DisabledLlm, LlmRewrite, MockLlmRewrite, OnPremHttpLlm,
};
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;
use era_vba_extract::{
    extract_bas_file, extract_bas_paths, extract_docm_path, extract_xlsm_path,
    inject_shadow_vba_b64, inject_shadow_vba_word_b64, ProjectBundle,
};
use era_vba_form::{bundle_entry, parse_frm_file};

#[derive(Parser, Debug)]
#[command(
    name = "era-vba-migrate",
    about = "ERA Office Script Migration (extract + EOM transpile; no VBA execute)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    Extract {
        path: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long, default_value_t = true)]
        report: bool,
    },
    /// Transpile .bas → TypeScript via EOM v1 mapper (Phase C–E)
    Transpile {
        path: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        manifest: Option<PathBuf>,
        #[arg(long)]
        llm: Option<String>,
    },
    /// End-to-end: extract `.xlsm` → TS + manifest + FormIR + shadow (Phase D–F)
    MigrateXlsm {
        path: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
        #[arg(long)]
        llm: Option<String>,
        /// Directory of `.frm` files for FormIR schemas
        #[arg(long)]
        forms_dir: Option<PathBuf>,
    },
    /// End-to-end: extract `.docm` → TS + Word EOM + shadow (Phase G)
    MigrateDocm {
        path: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
        #[arg(long)]
        llm: Option<String>,
    },
    /// F1: parse `.frm` → FormIR JSON modal schema
    FormIr {
        path: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// F2/G: inject shadow VBA blob into xlsx/xlsm or docx/docm (never execute)
    RestoreShadow {
        /// Plain xlsx/xlsm or docx/docm without VBA (or to replace)
        workbook: PathBuf,
        /// Base64 text file or raw vbaProject.bin
        shadow: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        /// `excel` (default) or `word`
        #[arg(long, default_value = "excel")]
        package: String,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Extract { path, out, report } => cmd_extract(path, out, report),
        Cmd::Transpile {
            path,
            out,
            manifest,
            llm,
        } => cmd_transpile(path, out, manifest, llm),
        Cmd::MigrateXlsm {
            path,
            out_dir,
            llm,
            forms_dir,
        } => cmd_migrate_package(path, out_dir, llm, forms_dir, false),
        Cmd::MigrateDocm {
            path,
            out_dir,
            llm,
        } => cmd_migrate_package(path, out_dir, llm, None, true),
        Cmd::FormIr { path, out } => cmd_form_ir(path, out),
        Cmd::RestoreShadow {
            workbook,
            shadow,
            out,
            package,
        } => cmd_restore_shadow(workbook, shadow, out, package),
    }
}

fn make_llm(spec: Option<&str>) -> Result<Arc<dyn LlmRewrite>> {
    match spec {
        None => Ok(Arc::new(DisabledLlm)),
        Some("mock") => Ok(Arc::new(MockLlmRewrite)),
        Some(url) if url.starts_with("http://") || url.starts_with("https://") => {
            Ok(Arc::new(OnPremHttpLlm::new(url)?))
        }
        Some(other) => bail!("unknown --llm `{other}` (use `mock` or http://127.0.0.1/...)"),
    }
}

fn cmd_extract(path: PathBuf, out: Option<PathBuf>, report: bool) -> Result<()> {
    let bundle = if path.is_dir() {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&path)
            .with_context(|| format!("read_dir {}", path.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("bas"))
            .collect();
        paths.sort();
        if paths.is_empty() {
            bail!("no .bas files in {}", path.display());
        }
        extract_bas_paths(&paths)?
    } else {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match ext.as_str() {
            "bas" => extract_bas_file(&path)?,
            "xlsm" | "xlsb" => extract_xlsm_path(&path)?,
            "docm" => extract_docm_path(&path)?,
            _ => bail!("unsupported extension .{ext}"),
        }
    };

    if report {
        if let Some(c) = &bundle.class_counts {
            eprintln!(
                "class_counts loc_code={} pure_lang={} office_api={} event={} host_interop={} form_ui={} ambiguous={}",
                c.loc_code, c.pure_lang, c.office_api, c.event, c.host_interop, c.form_ui, c.ambiguous
            );
        }
        if bundle.shadow_vba_blob_b64.is_some() {
            eprintln!("I_SHADOW_AVAILABLE: shadow_vba_blob_b64 present (not executed)");
        }
    }

    let json = serde_json::to_string_pretty(&bundle)?;
    if let Some(out) = out {
        std::fs::write(&out, json.as_bytes())?;
        eprintln!("wrote {}", out.display());
    } else {
        println!("{json}");
    }
    Ok(())
}

fn cmd_transpile(
    path: PathBuf,
    out: Option<PathBuf>,
    manifest: Option<PathBuf>,
    llm: Option<String>,
) -> Result<()> {
    let src = std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Module")
        .to_string();
    let ast = parse_module(&name, &src).map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut lowered = lower_module_eom(&ast);
    let llm = make_llm(llm.as_deref())?;
    let llm_report = apply_llm_pass(&mut lowered.ir, llm.as_ref());
    let emit = emit_module_with_prelude(&lowered.ir);
    eprintln!(
        "coverage_pct={:.1}% loc_total={} resolved={} error={} approx={} async_procs={} events={} udfs={} llm_accepted={} llm_rejected={}",
        lowered.coverage.pct(),
        lowered.coverage.loc_total,
        lowered.coverage.loc_resolved,
        lowered.coverage.loc_error,
        lowered.coverage.loc_approx,
        lowered.ir.procs.iter().filter(|p| p.is_async).count(),
        lowered.ir.events.len(),
        lowered.ir.udfs.len(),
        llm_report.accepted,
        llm_report.rejected,
    );
    if let Some(out) = out {
        std::fs::write(&out, emit.typescript.as_bytes())?;
        eprintln!("wrote {}", out.display());
    } else {
        print!("{}", emit.typescript);
    }
    if let Some(mp) = manifest {
        let man = manifest_from_ir(
            &name,
            &lowered.ir,
            lowered.coverage.pct(),
            lowered.coverage.loc_total,
            lowered.coverage.loc_resolved,
            &[],
        );
        std::fs::write(&mp, serde_json::to_string_pretty(&man)?)?;
        eprintln!("wrote manifest {}", mp.display());
    }
    Ok(())
}

fn cmd_migrate_package(
    path: PathBuf,
    out_dir: PathBuf,
    llm: Option<String>,
    forms_dir: Option<PathBuf>,
    is_docm: bool,
) -> Result<()> {
    std::fs::create_dir_all(&out_dir)?;
    let bundle: ProjectBundle = if is_docm {
        extract_docm_path(&path)?
    } else {
        extract_xlsm_path(&path)?
    };
    let kind = if is_docm { "docm" } else { "xlsm" };
    let hits = bundle.workbook.udf_formula_hits.clone();
    let llm = make_llm(llm.as_deref())?;
    let mut all_udfs: Vec<ManifestUdf> = Vec::new();
    let mut all_events: Vec<ManifestEvent> = Vec::new();
    let mut modules = Vec::new();
    let mut loc_total = 0usize;
    let mut loc_resolved = 0usize;
    let mut diagnostics = Vec::new();
    let mut llm_accepted = 0usize;

    for m in &bundle.modules {
        let ast = parse_module(&m.name, &m.source).map_err(|e| anyhow::anyhow!("{}: {e}", m.name))?;
        let mut lowered = lower_module_eom(&ast);
        let rep = apply_llm_pass(&mut lowered.ir, llm.as_ref());
        llm_accepted += rep.accepted;
        let emit = emit_module_with_prelude(&lowered.ir);
        let ts_name = format!("{}.ts", sanitize_file(&m.name));
        let ts_path = out_dir.join(&ts_name);
        std::fs::write(&ts_path, emit.typescript.as_bytes())?;
        eprintln!("wrote {}", ts_path.display());
        modules.push(serde_json::json!({ "name": m.name, "path": ts_name }));
        loc_total += lowered.coverage.loc_total;
        loc_resolved += lowered.coverage.loc_resolved;
        for u in &lowered.ir.udfs {
            all_udfs.push(ManifestUdf {
                excel_name: u.excel_name.clone(),
                export: u.export.clone(),
            });
        }
        for e in &lowered.ir.events {
            all_events.push(ManifestEvent {
                source: e.source.clone(),
                sheet: e.sheet.clone(),
                event: e.event.clone(),
                handler: e.handler.clone(),
            });
        }
        diagnostics.extend(lowered.ir.diagnostics);
    }

    let mut forms_json = Vec::new();
    if let Some(dir) = forms_dir {
        let mut paths: Vec<_> = std::fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("frm"))
            .collect();
        paths.sort();
        let forms_out = out_dir.join("forms");
        std::fs::create_dir_all(&forms_out)?;
        for p in paths {
            let ir = parse_frm_file(&p).map_err(|e| anyhow::anyhow!("{e}"))?;
            let entry = bundle_entry(ir.clone(), Some(p.display().to_string()));
            let fname = format!("{}.formir.json", sanitize_file(&ir.name));
            std::fs::write(
                forms_out.join(&fname),
                serde_json::to_string_pretty(&entry)?,
            )?;
            forms_json.push(serde_json::to_value(entry)?);
            eprintln!("wrote forms/{fname}");
        }
    }

    if let Some(shadow) = &bundle.shadow_vba_blob_b64 {
        let sp = out_dir.join("shadow_vba_blob.b64");
        std::fs::write(&sp, shadow.as_bytes())?;
        eprintln!("wrote {} (I_SHADOW_AVAILABLE)", sp.display());
    }

    let links: Vec<ManifestUdfLink> = link_udf_hits(&hits, &all_udfs);
    let pct = if loc_total == 0 {
        100.0
    } else {
        loc_resolved as f64 * 100.0 / loc_total as f64
    };
    let man = MigrateManifest {
        eom_version: "1.0".into(),
        module_name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(if is_docm { "document" } else { "workbook" })
            .into(),
        coverage_pct: pct,
        loc_total,
        loc_resolved,
        diagnostics,
        udfs: all_udfs,
        events: all_events,
        udf_formula_hits: hits,
        udf_formula_links: links,
    };
    let man_path = out_dir.join("era-migrate-manifest.json");
    let mut man_json = serde_json::to_value(&man)?;
    if let Some(obj) = man_json.as_object_mut() {
        obj.insert("modules".into(), serde_json::Value::Array(modules.clone()));
        obj.insert("forms".into(), serde_json::Value::Array(forms_json.clone()));
        obj.insert(
            "source".into(),
            serde_json::json!({
                "path": path.display().to_string(),
                "kind": kind,
                "vba_format": bundle.workbook.vba_format,
                "product": if is_docm { "word" } else { "excel" },
            }),
        );
        obj.insert("llm_accepted".into(), serde_json::json!(llm_accepted));
        obj.insert(
            "shadow_available".into(),
            serde_json::json!(bundle.shadow_vba_blob_b64.is_some()),
        );
        obj.insert(
            "honesty".into(),
            serde_json::json!("ERA Script migration only — VBA runtime never (ADR-0032)"),
        );
    }
    std::fs::write(&man_path, serde_json::to_string_pretty(&man_json)?)?;

    let studio = serde_json::json!({
        "title": "ERA Migration Studio report",
        "honesty": "Migrate macros → Era Script. No VBA execute.",
        "product": if is_docm { "word" } else { "excel" },
        "coverage_pct": pct,
        "modules": modules,
        "forms": forms_json,
        "shadow_available": bundle.shadow_vba_blob_b64.is_some(),
        "manifest_path": "era-migrate-manifest.json",
    });
    let studio_path = out_dir.join("studio-report.json");
    std::fs::write(&studio_path, serde_json::to_string_pretty(&studio)?)?;
    eprintln!(
        "wrote {} · {} coverage={:.1}% product={} llm_accepted={}",
        man_path.display(),
        studio_path.display(),
        pct,
        kind,
        llm_accepted
    );
    Ok(())
}

fn cmd_form_ir(path: PathBuf, out: Option<PathBuf>) -> Result<()> {
    let ir = parse_frm_file(&path).map_err(|e| anyhow::anyhow!("{e}"))?;
    let entry = bundle_entry(ir, Some(path.display().to_string()));
    let json = serde_json::to_string_pretty(&entry)?;
    if let Some(out) = out {
        std::fs::write(&out, json.as_bytes())?;
        eprintln!("wrote {}", out.display());
    } else {
        println!("{json}");
    }
    Ok(())
}

fn cmd_restore_shadow(
    workbook: PathBuf,
    shadow: PathBuf,
    out: PathBuf,
    package: String,
) -> Result<()> {
    let wb = std::fs::read(&workbook).with_context(|| format!("read {}", workbook.display()))?;
    let shadow_raw =
        std::fs::read(&shadow).with_context(|| format!("read {}", shadow.display()))?;
    let is_word = package.eq_ignore_ascii_case("word") || package.eq_ignore_ascii_case("docm");
    let as_b64 = shadow
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| e.eq_ignore_ascii_case("b64") || e.eq_ignore_ascii_case("txt"))
        .unwrap_or(false)
        || looks_like_b64(&shadow_raw);
    let restored = if is_word {
        if as_b64 {
            let s = String::from_utf8_lossy(&shadow_raw);
            inject_shadow_vba_word_b64(&wb, s.trim())?
        } else {
            era_vba_extract::inject_shadow_vba_word(&wb, &shadow_raw)?
        }
    } else if as_b64 {
        let s = String::from_utf8_lossy(&shadow_raw);
        inject_shadow_vba_b64(&wb, s.trim())?
    } else {
        era_vba_extract::inject_shadow_vba(&wb, &shadow_raw)?
    };
    std::fs::write(&out, &restored)?;
    eprintln!(
        "wrote {} ({} bytes) — shadow VBA preserved, not executed",
        out.display(),
        restored.len()
    );
    Ok(())
}

fn looks_like_b64(bytes: &[u8]) -> bool {
    let s = String::from_utf8_lossy(bytes);
    let t = s.trim();
    t.len() > 32
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' || c.is_whitespace())
}

fn sanitize_file(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
