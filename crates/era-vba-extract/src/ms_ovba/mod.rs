//! MS-OVBA source extract (H2) — CFB `dir` + module streams.
//! Algorithm from [MS-OVBA] 2.4.1 (ideas only; no third-party ovba crate). ADR-0032.

mod compress;
mod dir;
mod project;

pub use compress::{compress_container, decompress_container};
pub use dir::{parse_dir, DirModule};
pub use project::{build_ms_ovba_cfb, extract_ms_ovba_modules};
