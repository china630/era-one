//! Read/write MS-OVBA CFB (VBA storage + dir + module streams).

use std::io::{Cursor, Read, Write};

use anyhow::{bail, Context, Result};
use cfb::CompoundFile;

use super::compress::{compress_container, decompress_container};
use super::dir::{build_dir, parse_dir};
use crate::bundle::{ModuleKind, VbaModule};
use crate::xlsm::infer_module_kind;

/// Extract modules from a production-like MS-OVBA CFB (`vbaProject.bin` bytes).
pub fn extract_ms_ovba_modules(bin: &[u8]) -> Result<Vec<VbaModule>> {
    let cursor = Cursor::new(bin.to_vec());
    let mut comp = CompoundFile::open(cursor).context("MS-OVBA: open CFB")?;

    let dir_path = find_stream_path(&mut comp, "dir").context("MS-OVBA: missing dir stream")?;
    let dir_raw = read_stream(&mut comp, &dir_path)?;
    let dir_plain = decompress_container(&dir_raw).context("MS-OVBA: decompress dir")?;
    let info = parse_dir(&dir_plain).context("MS-OVBA: parse dir")?;

    let mut modules = Vec::new();
    for m in info.modules {
        let stream_path = find_stream_path(&mut comp, &m.stream_name)
            .with_context(|| format!("MS-OVBA: missing module stream {}", m.stream_name))?;
        let raw = read_stream(&mut comp, &stream_path)?;
        if (m.text_offset as usize) > raw.len() {
            bail!(
                "MS-OVBA: MODULEOFFSET {} beyond stream {}",
                m.text_offset,
                m.stream_name
            );
        }
        let compressed = &raw[m.text_offset as usize..];
        let src_bytes = decompress_container(compressed)
            .with_context(|| format!("MS-OVBA: decompress {}", m.stream_name))?;
        let source = decode_source(&src_bytes, info.codepage);
        let kind = if m.is_doc_module {
            infer_module_kind(&m.name, &source)
        } else {
            ModuleKind::Std
        };
        modules.push(VbaModule {
            name: m.name,
            kind,
            source,
        });
    }
    modules.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(modules)
}

/// Build a minimal MS-OVBA CFB for tests (not ERA_LAB).
pub fn build_ms_ovba_cfb(modules: &[(&str, &str)]) -> Result<Vec<u8>> {
    if modules.is_empty() {
        bail!("MS-OVBA build: no modules");
    }
    let mut dir_mods = Vec::new();
    for (name, _) in modules {
        dir_mods.push((name.to_string(), name.to_string(), 0u32));
    }
    let dir_plain = build_dir(&dir_mods);
    let dir_comp = compress_container(&dir_plain);

    let cursor = Cursor::new(Vec::new());
    let mut comp = CompoundFile::create(cursor).context("MS-OVBA: create CFB")?;
    comp.create_storage("/VBA").context("create /VBA")?;

    {
        let mut s = comp.create_stream("/VBA/dir").context("create dir")?;
        s.write_all(&dir_comp)?;
    }
    // Minimal PROJECT stream (text)
    {
        let mut s = comp.create_stream("/PROJECT").context("create PROJECT")?;
        let proj = "ID=\"{00000000-0000-0000-0000-000000000000}\"\r\nName=\"VBAProject\"\r\n";
        s.write_all(proj.as_bytes())?;
    }
    for (name, source) in modules {
        let path = format!("/VBA/{name}");
        let mut s = comp.create_stream(&path).with_context(|| format!("create {path}"))?;
        // text_offset = 0 → compressed source immediately
        let compressed = compress_container(source.as_bytes());
        s.write_all(&compressed)?;
    }
    // Flush
    let cursor = comp.into_inner();
    Ok(cursor.into_inner())
}

fn find_stream_path<F: Read + std::io::Seek>(
    comp: &mut CompoundFile<F>,
    leaf: &str,
) -> Result<String> {
    let leaf_l = leaf.to_ascii_lowercase();
    let mut entries = Vec::new();
    walk(comp, "/", &mut entries)?;
    // Prefer /VBA/<leaf>
    for e in &entries {
        let name = e.rsplit('/').next().unwrap_or(e);
        if name.eq_ignore_ascii_case(leaf) {
            return Ok(e.clone());
        }
        if e.to_ascii_lowercase().ends_with(&format!("/{leaf_l}")) {
            return Ok(e.clone());
        }
    }
    bail!("stream '{leaf}' not found in CFB");
}

fn walk<F: Read + std::io::Seek>(
    comp: &mut CompoundFile<F>,
    path: &str,
    out: &mut Vec<String>,
) -> Result<()> {
    let entries: Vec<String> = comp
        .read_storage(if path == "/" { "/" } else { path })
        .map_err(|e| anyhow::anyhow!("read_storage {path}: {e}"))?
        .map(|e| e.name().to_string())
        .collect();
    for name in entries {
        let child = if path == "/" {
            format!("/{name}")
        } else {
            format!("{path}/{name}")
        };
        if comp.is_storage(&child) {
            walk(comp, &child, out)?;
        } else {
            out.push(child);
        }
    }
    Ok(())
}

fn read_stream<F: Read + std::io::Seek>(comp: &mut CompoundFile<F>, path: &str) -> Result<Vec<u8>> {
    let mut s = comp.open_stream(path).with_context(|| format!("open {path}"))?;
    let mut buf = Vec::new();
    s.read_to_end(&mut buf)?;
    Ok(buf)
}

fn decode_source(bytes: &[u8], codepage: u16) -> String {
    if codepage == 1200 {
        let u16s: Vec<u16> = bytes
            .chunks(2)
            .filter_map(|c| {
                if c.len() == 2 {
                    Some(u16::from_le_bytes([c[0], c[1]]))
                } else {
                    None
                }
            })
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    String::from_utf8_lossy(bytes).into_owned()
}
