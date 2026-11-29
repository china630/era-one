//! Parse decompressed MS-OVBA `dir` stream records.

use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct DirModule {
    pub name: String,
    pub stream_name: String,
    pub text_offset: u32,
    /// 0 = procedural, 1 = document/class-ish
    pub is_doc_module: bool,
}

#[derive(Debug, Clone)]
pub struct DirInfo {
    pub codepage: u16,
    pub modules: Vec<DirModule>,
}

/// Parse PROJECTMODULES records from decompressed dir.
pub fn parse_dir(data: &[u8]) -> Result<DirInfo> {
    let mut pos = 0usize;
    let mut codepage: u16 = 1252;
    let mut modules = Vec::new();

    let mut cur_name: Option<String> = None;
    let mut cur_stream: Option<String> = None;
    let mut cur_offset: u32 = 0;
    let mut cur_doc = false;
    let mut in_module = false;

    let flush = |modules: &mut Vec<DirModule>,
                 cur_name: &mut Option<String>,
                 cur_stream: &mut Option<String>,
                 cur_offset: &mut u32,
                 cur_doc: &mut bool| {
        if let (Some(name), Some(stream)) = (cur_name.take(), cur_stream.take()) {
            modules.push(DirModule {
                name,
                stream_name: stream,
                text_offset: *cur_offset,
                is_doc_module: *cur_doc,
            });
        }
        *cur_offset = 0;
        *cur_doc = false;
    };

    while pos + 6 <= data.len() {
        let id = u16::from_le_bytes([data[pos], data[pos + 1]]);
        let size =
            u32::from_le_bytes([data[pos + 2], data[pos + 3], data[pos + 4], data[pos + 5]]) as usize;
        pos += 6;
        if pos + size > data.len() {
            break;
        }
        let body = &data[pos..pos + size];
        pos += size;

        match id {
            0x0003 => {
                // PROJECTCODEPAGE
                if body.len() >= 2 {
                    codepage = u16::from_le_bytes([body[0], body[1]]);
                }
            }
            0x0019 => {
                // MODULENAME
                if in_module {
                    flush(
                        &mut modules,
                        &mut cur_name,
                        &mut cur_stream,
                        &mut cur_offset,
                        &mut cur_doc,
                    );
                }
                in_module = true;
                cur_name = Some(decode_mbcs(body, codepage));
            }
            0x001A => {
                // MODULESTREAMNAME
                cur_stream = Some(decode_mbcs(body, codepage));
            }
            0x0031 => {
                // MODULEOFFSET
                if body.len() >= 4 {
                    cur_offset = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
                }
            }
            0x0021 => {
                // MODULETYPE procedural
                cur_doc = false;
            }
            0x0022 => {
                // MODULETYPE document/class
                cur_doc = true;
            }
            0x002B => {
                // MODULE cookie end — ignore
            }
            0x0010 => {
                // PROJECTMODULES — ignore container
            }
            _ => {}
        }
    }
    if in_module {
        flush(
            &mut modules,
            &mut cur_name,
            &mut cur_stream,
            &mut cur_offset,
            &mut cur_doc,
        );
    }
    if modules.is_empty() {
        bail!("MS-OVBA dir: no MODULE records");
    }
    Ok(DirInfo { codepage, modules })
}

fn decode_mbcs(bytes: &[u8], codepage: u16) -> String {
    // Strip trailing NULs; for 1252/latin1 treat as ISO-8859-1-ish.
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let slice = &bytes[..end];
    if codepage == 1200 {
        // UTF-16LE
        let u16s: Vec<u16> = slice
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
    String::from_utf8_lossy(slice).into_owned()
}

/// Build a minimal dir stream for lab MS-OVBA CFB (one or more std modules).
pub fn build_dir(modules: &[(String, String, u32)]) -> Vec<u8> {
    let mut out = Vec::new();
    // PROJECTINFORMATION-ish: PROJECTCODEPAGE 1252
    push_rec(&mut out, 0x0003, &1252u16.to_le_bytes());
    // PROJECTMODULES count
    let count = modules.len() as u16;
    push_rec(&mut out, 0x000F, &count.to_le_bytes()); // PROJECTCOOKIE placeholder id used loosely
    // Actually PROJECTMODULES id is 0x000F with Count — keep simple for our parser
    for (name, stream, offset) in modules {
        push_rec(&mut out, 0x0019, name.as_bytes());
        push_rec(&mut out, 0x001A, stream.as_bytes());
        push_rec(&mut out, 0x0031, &offset.to_le_bytes());
        push_rec(&mut out, 0x0021, &[]); // procedural
        push_rec(&mut out, 0x002B, &0xFFFFu16.to_le_bytes()); // terminator-ish
    }
    out
}

fn push_rec(out: &mut Vec<u8>, id: u16, body: &[u8]) {
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
}
