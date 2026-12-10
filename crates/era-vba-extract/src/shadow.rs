//! Phase F — Shadow VBA preserve/restore (blob only; never execute). ADR-0032.

use std::io::{Cursor, Read, Write};

use anyhow::{bail, Context, Result};
use base64::Engine;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const VBA_BIN_XL: &str = "xl/vbaProject.bin";
const VBA_BIN_WORD: &str = "word/vbaProject.bin";
const CONTENT_TYPES: &str = "[Content_Types].xml";
const WB_RELS: &str = "xl/_rels/workbook.xml.rels";
const DOC_RELS: &str = "word/_rels/document.xml.rels";

#[derive(Debug, Clone, Copy)]
pub enum PackageKind {
    Excel,
    Word,
}

/// Decode shadow field from ProjectBundle.
pub fn decode_shadow_b64(b64: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .context("decode shadow_vba_blob_b64")
}

/// Inject `vbaProject.bin` into an xlsx/xlsm (or docx/docm) zip → macro-enabled package.
pub fn inject_shadow_vba(workbook_zip: &[u8], vba_project_bin: &[u8]) -> Result<Vec<u8>> {
    inject_shadow_vba_kind(workbook_zip, vba_project_bin, PackageKind::Excel)
}

pub fn inject_shadow_vba_word(doc_zip: &[u8], vba_project_bin: &[u8]) -> Result<Vec<u8>> {
    inject_shadow_vba_kind(doc_zip, vba_project_bin, PackageKind::Word)
}

pub fn inject_shadow_vba_kind(
    package_zip: &[u8],
    vba_project_bin: &[u8],
    kind: PackageKind,
) -> Result<Vec<u8>> {
    if vba_project_bin.is_empty() {
        bail!("empty vba project blob");
    }
    let vba_path = match kind {
        PackageKind::Excel => VBA_BIN_XL,
        PackageKind::Word => VBA_BIN_WORD,
    };
    let rels_path = match kind {
        PackageKind::Excel => WB_RELS,
        PackageKind::Word => DOC_RELS,
    };
    let mut zin = ZipArchive::new(Cursor::new(package_zip)).context("open package zip")?;
    let mut out = Cursor::new(Vec::new());
    {
        let mut zout = ZipWriter::new(&mut out);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut names: Vec<String> = Vec::new();
        for i in 0..zin.len() {
            names.push(zin.by_index(i)?.name().unwrap_or_default().into_owned());
        }
        for name in &names {
            if name == vba_path {
                continue;
            }
            let mut f = zin.by_name(name)?;
            let mut data = Vec::new();
            f.read_to_end(&mut data)?;
            let data = if name == CONTENT_TYPES {
                ensure_vba_content_type(&data, kind)?
            } else if name == rels_path {
                ensure_vba_rel(&data)?
            } else {
                data
            };
            zout.start_file(name.as_str(), opts)?;
            zout.write_all(&data)?;
        }
        zout.start_file(vba_path, opts)?;
        zout.write_all(vba_project_bin)?;
        zout.finish()?;
    }
    Ok(out.into_inner())
}

pub fn inject_shadow_vba_b64(workbook_zip: &[u8], shadow_b64: &str) -> Result<Vec<u8>> {
    let bin = decode_shadow_b64(shadow_b64)?;
    inject_shadow_vba(workbook_zip, &bin)
}

pub fn inject_shadow_vba_word_b64(doc_zip: &[u8], shadow_b64: &str) -> Result<Vec<u8>> {
    let bin = decode_shadow_b64(shadow_b64)?;
    inject_shadow_vba_word(doc_zip, &bin)
}

fn ensure_vba_content_type(xml: &[u8], kind: PackageKind) -> Result<Vec<u8>> {
    let s = String::from_utf8_lossy(xml);
    if s.contains("vbaProject") {
        return Ok(xml.to_vec());
    }
    let part = match kind {
        PackageKind::Excel => "/xl/vbaProject.bin",
        PackageKind::Word => "/word/vbaProject.bin",
    };
    let override_line = format!(
        r#"  <Override PartName="{part}" ContentType="application/vnd.ms-office.vbaProject"/>
"#
    );
    let default_bin = r#"  <Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/>
"#;
    let mut out = s.to_string();
    if !out.contains("Extension=\"bin\"") {
        if let Some(pos) = out.find("<Override") {
            out.insert_str(pos, default_bin);
        } else if let Some(pos) = out.find("</Types>") {
            out.insert_str(pos, default_bin);
        }
    }
    if let Some(pos) = out.find("</Types>") {
        out.insert_str(pos, &override_line);
    } else {
        bail!("Content_Types.xml missing </Types>");
    }
    match kind {
        PackageKind::Excel => {
            out = out.replace(
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml",
                "application/vnd.ms-excel.sheet.macroEnabled.main+xml",
            );
        }
        PackageKind::Word => {
            out = out.replace(
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
                "application/vnd.ms-word.document.macroEnabled.main+xml",
            );
        }
    }
    Ok(out.into_bytes())
}

fn ensure_vba_rel(xml: &[u8]) -> Result<Vec<u8>> {
    let s = String::from_utf8_lossy(xml);
    if s.contains("vbaProject") {
        return Ok(xml.to_vec());
    }
    let rel = r#"  <Relationship Id="rIdVba" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/>
"#;
    let mut out = s.to_string();
    if let Some(pos) = out.find("</Relationships>") {
        out.insert_str(pos, rel);
    } else {
        bail!("workbook.xml.rels missing </Relationships>");
    }
    Ok(out.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_xlsm::build_lab_xlsm;
    use crate::xlsm::extract_xlsm_bytes;

    #[test]
    fn shadow_roundtrip_inject() {
        let xlsm = build_lab_xlsm(&["Data"], &[("M1", "Sub A()\nEnd Sub\n")]).unwrap();
        let bundle = extract_xlsm_bytes(&xlsm, "lab://f2.xlsm").unwrap();
        let shadow = bundle.shadow_vba_blob_b64.expect("shadow");
        // Strip VBA to simulate plain xlsx then restore
        let stripped = strip_vba_for_test(&xlsm).unwrap();
        assert!(!zip_has_vba(&stripped, VBA_BIN_XL));
        let restored = inject_shadow_vba_b64(&stripped, &shadow).unwrap();
        assert!(zip_has_vba(&restored, VBA_BIN_XL));
        let again = extract_xlsm_bytes(&restored, "lab://restored.xlsm").unwrap();
        assert!(again.shadow_vba_blob_b64.is_some());
        assert!(again.modules.iter().any(|m| m.name == "M1"));
    }

    fn zip_has_vba(bytes: &[u8], path: &str) -> bool {
        let mut z = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let ok = z.by_name(path).is_ok();
        ok
    }

    fn strip_vba_for_test(bytes: &[u8]) -> Result<Vec<u8>> {
        let mut zin = ZipArchive::new(Cursor::new(bytes))?;
        let mut out = Cursor::new(Vec::new());
        {
            let mut zout = ZipWriter::new(&mut out);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            for i in 0..zin.len() {
                let mut f = zin.by_index(i)?;
                let name = f.name().unwrap_or_default().into_owned();
                if name == VBA_BIN_XL || name == VBA_BIN_WORD {
                    continue;
                }
                let mut data = Vec::new();
                f.read_to_end(&mut data)?;
                zout.start_file(name, opts)?;
                zout.write_all(&data)?;
            }
            zout.finish()?;
        }
        Ok(out.into_inner())
    }
}
