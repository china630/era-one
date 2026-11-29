//! Build synthetic lab `.xlsm` (ZIP + ERA lab CFB) for Phase A tests — not MS Excel twin.

use std::io::{Cursor, Write};

use anyhow::{Context, Result};
use cfb::CompoundFile;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// Build minimal xlsm bytes with ERA lab VBA streams under `/VBA_SRC/<name>`.
pub fn build_lab_xlsm(sheet_names: &[&str], modules: &[(&str, &str)]) -> Result<Vec<u8>> {
    let vba = build_lab_vba_project(modules)?;
    let sheets = if sheet_names.is_empty() {
        vec!["Sheet1"]
    } else {
        sheet_names.to_vec()
    };

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        zip.start_file("[Content_Types].xml", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="bin" ContentType="application/vnd.ms-office.vbaProject"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.ms-excel.sheet.macroEnabled.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
        )?;

        zip.start_file("_rels/.rels", opts)?;
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
        )?;

        let mut workbook = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
 xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
"#,
        );
        for (i, name) in sheets.iter().enumerate() {
            workbook.push_str(&format!(
                r#"    <sheet name="{name}" sheetId="{id}" r:id="rId{id}"/>
"#,
                name = xml_escape(name),
                id = i + 1
            ));
        }
        workbook.push_str("  </sheets>\n</workbook>");
        zip.start_file("xl/workbook.xml", opts)?;
        zip.write_all(workbook.as_bytes())?;

        zip.start_file("xl/_rels/workbook.xml.rels", opts)?;
        let mut rels = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
"#,
        );
        for (i, _) in sheets.iter().enumerate() {
            rels.push_str(&format!(
                r#"  <Relationship Id="rId{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{id}.xml"/>
"#,
                id = i + 1
            ));
        }
        rels.push_str(
            r#"  <Relationship Id="rIdVba" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/>
</Relationships>"#,
        );
        zip.write_all(rels.as_bytes())?;

        for (i, name) in sheets.iter().enumerate() {
            let path = format!("xl/worksheets/sheet{}.xml", i + 1);
            zip.start_file(&path, opts)?;
            // Include a fake UDF call on Data sheet for scanner tests.
            let formula = if *name == "Data" {
                r#"<c r="C1"><f>MyCost(A1)</f><v>0</v></c>"#
            } else {
                ""
            };
            let sheet_xml = format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
    <row r="1">
      <c r="A1"><v>1</v></c>
      {formula}
    </row>
  </sheetData>
</worksheet>"#
            );
            zip.write_all(sheet_xml.as_bytes())?;
        }

        zip.start_file("xl/vbaProject.bin", opts)?;
        zip.write_all(&vba)?;
        zip.finish()?;
    }
    Ok(buf.into_inner())
}

pub fn build_lab_vba_project(modules: &[(&str, &str)]) -> Result<Vec<u8>> {
    let cursor = Cursor::new(Vec::new());
    let mut comp = CompoundFile::create(cursor).context("create CFB")?;
    comp.create_storage("/VBA_SRC")?;
    {
        let mut marker = comp.create_stream("/ERA_LAB")?;
        marker.write_all(b"era-lab-v1")?;
    }
    for (name, src) in modules {
        let path = format!("/VBA_SRC/{name}");
        let mut stream = comp.create_stream(&path)?;
        stream.write_all(src.as_bytes())?;
    }
    Ok(comp.into_inner().into_inner())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}
