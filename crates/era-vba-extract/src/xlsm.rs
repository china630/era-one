use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use cfb::CompoundFile;
use regex::Regex;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::bundle::{
    DocumentModule, ModuleKind, ProjectBundle, SourceMeta, VbaModule, WorkbookHints,
};

const VBA_BIN: &str = "xl/vbaProject.bin";
const ERA_LAB_MARKER: &str = "/ERA_LAB";
const ERA_LAB_SRC_PREFIX: &str = "/VBA_SRC/";

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

pub fn extract_bas_file(path: &Path) -> Result<ProjectBundle> {
    let raw = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Module1")
        .to_string();
    let kind = infer_module_kind(&name, &text);
    let mut bundle = ProjectBundle {
        source: SourceMeta {
            path: path.display().to_string(),
            sha256: sha256_hex(&raw),
            kind: "bas".into(),
        },
        modules: vec![VbaModule {
            name: name.clone(),
            kind: kind.clone(),
            source: text,
        }],
        document_modules: document_modules_for(&name, &kind),
        forms: vec![],
        references: vec![],
        workbook: WorkbookHints::default(),
        shadow_vba_blob_b64: None,
        class_counts: None,
    };
    bundle = bundle.with_class_counts();
    Ok(bundle)
}

pub fn extract_bas_paths(paths: &[std::path::PathBuf]) -> Result<ProjectBundle> {
    if paths.is_empty() {
        bail!("no .bas paths");
    }
    let mut modules = Vec::new();
    let mut doc_mods = Vec::new();
    let mut hasher = Sha256::new();
    for p in paths {
        let raw = fs::read(p).with_context(|| format!("read {}", p.display()))?;
        hasher.update(&raw);
        let text = String::from_utf8_lossy(&raw).into_owned();
        let name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Module")
            .to_string();
        let kind = infer_module_kind(&name, &text);
        doc_mods.extend(document_modules_for(&name, &kind));
        modules.push(VbaModule {
            name,
            kind,
            source: text,
        });
    }
    let mut bundle = ProjectBundle {
        source: SourceMeta {
            path: paths[0]
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| ".".into()),
            sha256: format!("{:x}", hasher.finalize()),
            kind: "bas_corpus".into(),
        },
        modules,
        document_modules: doc_mods,
        forms: vec![],
        references: vec![],
        workbook: WorkbookHints::default(),
        shadow_vba_blob_b64: None,
        class_counts: None,
    };
    bundle = bundle.with_class_counts();
    Ok(bundle)
}

pub fn extract_xlsm_path(path: &Path) -> Result<ProjectBundle> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    extract_xlsm_bytes(&bytes, &path.display().to_string())
}

pub fn extract_xlsm_bytes(bytes: &[u8], path_label: &str) -> Result<ProjectBundle> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).context("xlsm zip")?;
    let sheets = read_sheet_names(&mut zip)?;
    let udf_hits = scan_udf_formula_hits(&mut zip)?;

    let mut vba_bin: Option<Vec<u8>> = None;
    if let Ok(mut f) = zip.by_name(VBA_BIN) {
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        vba_bin = Some(buf);
    }

    let mut workbook = WorkbookHints {
        sheets,
        udf_formula_hits: udf_hits,
        has_vba_project: vba_bin.is_some(),
        cfb_entries: vec![],
        vba_format: if vba_bin.is_some() {
            "unknown".into()
        } else {
            "none".into()
        },
    };

    let mut modules = Vec::new();
    let mut document_modules = Vec::new();
    let mut shadow = None;

    if let Some(bin) = vba_bin {
        shadow = Some(base64::engine::general_purpose::STANDARD.encode(&bin));
        let (mods, entries, fmt) = extract_modules_from_cfb(&bin)?;
        workbook.cfb_entries = entries;
        workbook.vba_format = fmt;
        for m in mods {
            document_modules.extend(document_modules_for(&m.name, &m.kind));
            modules.push(m);
        }
    }

    let mut bundle = ProjectBundle {
        source: SourceMeta {
            path: path_label.into(),
            sha256: sha256_hex(bytes),
            kind: "xlsm".into(),
        },
        modules,
        document_modules,
        forms: vec![],
        references: vec![],
        workbook,
        shadow_vba_blob_b64: shadow,
        class_counts: None,
    };
    bundle = bundle.with_class_counts();
    Ok(bundle)
}

pub(crate) fn extract_modules_from_cfb(
    bin: &[u8],
) -> Result<(Vec<VbaModule>, Vec<String>, String)> {
    let cursor = Cursor::new(bin.to_vec());
    let mut comp = CompoundFile::open(cursor).context("open CFB")?;
    let mut entries = Vec::new();
    collect_entries(&mut comp, "/", &mut entries)?;

    let is_lab = entries
        .iter()
        .any(|e| e == ERA_LAB_MARKER || e == "/ERA_LAB");
    if is_lab || entries.iter().any(|e| e.starts_with(ERA_LAB_SRC_PREFIX)) {
        let mut modules = Vec::new();
        for e in &entries {
            if let Some(name) = e.strip_prefix(ERA_LAB_SRC_PREFIX) {
                if name.is_empty() || name.contains('/') {
                    continue;
                }
                let mut stream = comp
                    .open_stream(e)
                    .with_context(|| format!("open stream {e}"))?;
                let mut buf = Vec::new();
                stream.read_to_end(&mut buf)?;
                let source = String::from_utf8_lossy(&buf).into_owned();
                let kind = infer_module_kind(name, &source);
                modules.push(VbaModule {
                    name: name.to_string(),
                    kind,
                    source,
                });
            }
        }
        if modules.is_empty() {
            bail!("ERA lab CFB marker present but no /VBA_SRC/* modules");
        }
        modules.sort_by(|a, b| a.name.cmp(&b.name));
        return Ok((modules, entries, "era_lab".into()));
    }

    // H2: real MS-OVBA dir + module decompress ([MS-OVBA] 2.4.1).
    match crate::ms_ovba::extract_ms_ovba_modules(bin) {
        Ok(modules) if !modules.is_empty() => Ok((modules, entries, "ms_ovba".into())),
        Ok(_) => Ok((Vec::new(), entries, "ms_ovba_pending".into())),
        Err(e) => {
            // Keep listing CFB entries; surface pending + diagnostic via empty modules.
            let _ = e;
            Ok((Vec::new(), entries, "ms_ovba_pending".into()))
        }
    }
}

fn collect_entries<F: Read + std::io::Seek>(
    comp: &mut CompoundFile<F>,
    path: &str,
    out: &mut Vec<String>,
) -> Result<()> {
    let path_norm = if path.ends_with('/') && path != "/" {
        path.to_string()
    } else if path == "/" {
        "/".to_string()
    } else {
        format!("{path}/")
    };
    // cfb walk_storage / read_storage
    let entries: Vec<String> = comp
        .read_storage(if path == "/" { "/" } else { path })
        .map_err(|e| anyhow!("read_storage {path}: {e}"))?
        .map(|e| e.name().to_string())
        .collect();
    for name in entries {
        let child = if path == "/" {
            format!("/{name}")
        } else {
            format!("{path}/{name}")
        };
        out.push(child.clone());
        if comp.is_storage(&child) {
            collect_entries(comp, &child, out)?;
        }
    }
    let _ = path_norm;
    Ok(())
}

pub(crate) fn infer_module_kind(name: &str, source: &str) -> ModuleKind {
    let n = name.to_ascii_lowercase();
    if n == "thisworkbook" {
        return ModuleKind::Workbook;
    }
    if n == "thisdocument" || source.to_ascii_lowercase().contains("document_open") {
        // Word document module — reuse Workbook kind as "document host" until dedicated variant.
        return ModuleKind::Workbook;
    }
    if n.starts_with("sheet") || source.to_ascii_lowercase().contains("worksheet_") {
        return ModuleKind::Worksheet;
    }
    if n.starts_with("class")
        || source.contains("Attribute VB_Name") && source.contains("VB_Creatable")
    {
        return ModuleKind::Class;
    }
    ModuleKind::Std
}

pub(crate) fn document_modules_for(name: &str, kind: &ModuleKind) -> Vec<DocumentModule> {
    match kind {
        ModuleKind::Workbook | ModuleKind::Worksheet => vec![DocumentModule {
            name: name.to_string(),
            kind: kind.clone(),
            sheet_name: if matches!(kind, ModuleKind::Worksheet) {
                Some(name.to_string())
            } else {
                None
            },
        }],
        _ => vec![],
    }
}

fn read_sheet_names<R: Read + std::io::Seek>(zip: &mut ZipArchive<R>) -> Result<Vec<String>> {
    let mut file = match zip.by_name("xl/workbook.xml") {
        Ok(f) => f,
        Err(_) => return Ok(vec![]),
    };
    let mut xml = String::new();
    file.read_to_string(&mut xml)?;
    // <sheet name="Data" .../>
    let re = Regex::new(r#"sheet[^>]*\bname="([^"]+)""#).unwrap();
    let mut names = Vec::new();
    for cap in re.captures_iter(&xml) {
        names.push(cap[1].to_string());
    }
    Ok(names)
}

fn scan_udf_formula_hits<R: Read + std::io::Seek>(zip: &mut ZipArchive<R>) -> Result<Vec<String>> {
    // OOXML `<f>` usually omits leading `=`; also accept `=NAME(` in shared formulas.
    let re = Regex::new(r#"(?:=|<f[^>]*>)\s*([A-Za-z_][A-Za-z0-9_.]*)\("#).unwrap();
    let mut hits = std::collections::BTreeSet::new();
    let names: Vec<String> = (0..zip.len())
        .filter_map(|i| {
            zip.by_index(i)
                .ok()
                .map(|f| f.name().unwrap_or_default().into_owned())
        })
        .filter(|n| n.starts_with("xl/worksheets/") && n.ends_with(".xml"))
        .collect();
    for name in names {
        let mut f = zip.by_name(&name)?;
        let mut xml = String::new();
        f.read_to_string(&mut xml)?;
        for cap in re.captures_iter(&xml) {
            let tok = &cap[1];
            let upper = tok.to_ascii_uppercase();
            if !EXCEL_BUILTIN.contains(&upper.as_str()) {
                hits.insert(tok.to_string());
            }
        }
    }
    Ok(hits.into_iter().collect())
}

/// Common Excel functions — not treated as UDF hits in Phase A scan.
const EXCEL_BUILTIN: &[&str] = &[
    "SUM",
    "IF",
    "AND",
    "OR",
    "NOT",
    "AVERAGE",
    "MIN",
    "MAX",
    "COUNT",
    "COUNTA",
    "COUNTIF",
    "SUMIF",
    "SUMIFS",
    "VLOOKUP",
    "HLOOKUP",
    "INDEX",
    "MATCH",
    "XLOOKUP",
    "LEFT",
    "RIGHT",
    "MID",
    "LEN",
    "TRIM",
    "UPPER",
    "LOWER",
    "TEXT",
    "VALUE",
    "DATE",
    "YEAR",
    "MONTH",
    "DAY",
    "NOW",
    "TODAY",
    "ROUND",
    "ROUNDUP",
    "ROUNDDOWN",
    "ABS",
    "MOD",
    "INT",
    "CONCATENATE",
    "CONCAT",
    "TEXTJOIN",
    "IFERROR",
    "ISBLANK",
    "ISNUMBER",
    "ISTEXT",
    "NA",
    "CHOOSE",
    "OFFSET",
    "INDIRECT",
    "ROW",
    "COLUMN",
    "ROWS",
    "COLUMNS",
    "TRUE",
    "FALSE",
];
