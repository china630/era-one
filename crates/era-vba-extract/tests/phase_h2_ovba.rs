//! H2 — MS-OVBA extract roundtrip (not ERA_LAB). ADR-0032.

use era_vba_extract::{build_ms_ovba_cfb, extract_ms_ovba_modules, extract_xlsm_bytes};
use era_vba_extract::lab_xlsm::build_lab_xlsm;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[test]
fn ms_ovba_cfb_roundtrip_source() {
    let src = "Attribute VB_Name = \"M1\"\r\nOption Explicit\r\nPublic Sub Hi()\r\nEnd Sub\r\n";
    let bin = build_ms_ovba_cfb(&[("M1", src)]).unwrap();
    let mods = extract_ms_ovba_modules(&bin).unwrap();
    assert_eq!(mods.len(), 1);
    assert_eq!(mods[0].name, "M1");
    assert!(mods[0].source.contains("Sub Hi"));
}

#[test]
fn xlsm_with_ms_ovba_sets_format() {
    let src = "Attribute VB_Name = \"Cust\"\r\nPublic Sub Run()\r\nEnd Sub\r\n";
    let vba = build_ms_ovba_cfb(&[("Cust", src)]).unwrap();
    let xlsm = wrap_xlsm_with_vba(&vba).unwrap();
    let bundle = extract_xlsm_bytes(&xlsm, "lab://ms.xlsm").unwrap();
    assert_eq!(bundle.workbook.vba_format, "ms_ovba");
    assert!(bundle.modules.iter().any(|m| m.name == "Cust"));
    assert!(bundle.modules.iter().any(|m| m.source.contains("Sub Run")));
}

#[test]
fn era_lab_still_preferred() {
    let xlsm = build_lab_xlsm(&["Data"], &[("M1", "Sub A()\nEnd Sub\n")]).unwrap();
    let bundle = extract_xlsm_bytes(&xlsm, "lab://era.xlsm").unwrap();
    assert_eq!(bundle.workbook.vba_format, "era_lab");
}

fn wrap_xlsm_with_vba(vba: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("[Content_Types].xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.ms-excel.sheet.macroEnabled.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
        )?;
        zip.start_file("_rels/.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
        )?;
        zip.start_file("xl/workbook.xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        )?;
        zip.start_file("xl/_rels/workbook.xml.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rIdVba" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/>
</Relationships>"#,
        )?;
        zip.start_file("xl/worksheets/sheet1.xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData/></worksheet>"#,
        )?;
        zip.start_file("xl/vbaProject.bin", opts)?;
        zip.write_all(vba)?;
        zip.finish()?;
    }
    Ok(buf.into_inner())
}
