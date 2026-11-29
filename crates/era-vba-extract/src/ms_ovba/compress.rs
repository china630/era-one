//! MS-OVBA 2.4.1 CompressedContainer — compress (raw chunks) + decompress.

use anyhow::{bail, Result};

/// Decompress CompressedContainer (signature 0x01 + chunks).
pub fn decompress_container(data: &[u8]) -> Result<Vec<u8>> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    if data[0] != 0x01 {
        bail!(
            "MS-OVBA: bad compression signature 0x{:02X} (expected 0x01)",
            data[0]
        );
    }
    let mut out = Vec::with_capacity(data.len() * 2);
    let mut pos = 1usize;
    while pos + 2 <= data.len() {
        let header = u16::from_le_bytes([data[pos], data[pos + 1]]);
        pos += 2;
        let size = (header & 0x0FFF) as usize + 3;
        let compressed = (header & 0x8000) != 0;
        // size includes the 2-byte header
        let payload_len = size.saturating_sub(2);
        if pos + payload_len > data.len() {
            bail!("MS-OVBA: truncated chunk at {pos}");
        }
        let chunk = &data[pos..pos + payload_len];
        pos += payload_len;
        if !compressed {
            out.extend_from_slice(chunk);
            continue;
        }
        let chunk_start = out.len();
        let mut i = 0usize;
        while i < chunk.len() {
            let flags = chunk[i];
            i += 1;
            for bit in 0..8 {
                if i >= chunk.len() {
                    break;
                }
                if (flags >> bit) & 1 == 0 {
                    out.push(chunk[i]);
                    i += 1;
                } else {
                    if i + 1 >= chunk.len() {
                        bail!("MS-OVBA: truncated copy token");
                    }
                    let token = u16::from_le_bytes([chunk[i], chunk[i + 1]]);
                    i += 2;
                    let decompressed_current = out.len() - chunk_start;
                    let bit_count = copy_token_bit_count(decompressed_current);
                    let length_mask = 0xFFFFu16 >> bit_count;
                    let length = ((token & length_mask) + 3) as usize;
                    let offset = (((token & !length_mask) >> (16 - bit_count)) + 1) as usize;
                    if offset == 0 || offset > out.len() {
                        bail!("MS-OVBA: invalid copy offset {offset}");
                    }
                    let start = out.len() - offset;
                    for n in 0..length {
                        let b = out[start + (n % offset)];
                        out.push(b);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// Bit count for CopyToken offset field (MS-OVBA 2.4.1.3.19.1).
fn copy_token_bit_count(decompressed_current: usize) -> u16 {
    // Number of bits required to encode offset; length bits = 16 - bit_count.
    // Spec: bitCount = ceil(log2(max(decompressedCurrent, 1))) clamped so length ≥ 4 bits
    // ⇒ bitCount ∈ [4, 12].
    if decompressed_current <= 16 {
        return 12;
    }
    if decompressed_current <= 32 {
        return 11;
    }
    if decompressed_current <= 64 {
        return 10;
    }
    if decompressed_current <= 128 {
        return 9;
    }
    if decompressed_current <= 256 {
        return 8;
    }
    if decompressed_current <= 512 {
        return 7;
    }
    if decompressed_current <= 1024 {
        return 6;
    }
    if decompressed_current <= 2048 {
        return 5;
    }
    4
}

/// Compress using raw (uncompressed) chunks — valid MS-OVBA container for lab fixtures.
pub fn compress_container(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x01u8];
    if raw.is_empty() {
        // Minimal empty container: signature only + zero-size uncompressed chunk header.
        out.extend_from_slice(&0u16.to_le_bytes());
        return out;
    }
    for chunk in raw.chunks(4096) {
        let payload_len = chunk.len();
        // size = payload_len + 2 (header included in size) ⇒ (header&0xFFF)+3 = payload+2
        // ⇒ header&0xFFF = payload_len - 1
        let size_field = (payload_len + 2).saturating_sub(3); // = payload_len - 1
        let header = (size_field as u16) & 0x0FFF; // uncompressed flag clear
        out.extend_from_slice(&header.to_le_bytes());
        out.extend_from_slice(chunk);
        // Pad uncompressed chunks to 4096 when not last? Spec allows shorter final chunk.
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_raw() {
        let src = b"Attribute VB_Name = \"M1\"\r\nSub A()\r\nEnd Sub\r\n";
        let c = compress_container(src);
        let d = decompress_container(&c).unwrap();
        assert_eq!(d, src);
    }
}
