//! ERA VBA extract (Phase A + H2) — ProjectBundle from `.bas` / lab `.xlsm` / MS-OVBA.
//!
//! **Honesty:** ERA lab CFB (`/ERA_LAB` + `/VBA_SRC/*`), plain `.bas`, and MS-OVBA
//! source decompress (`vba_format=ms_ovba`). p-code-only modules without source remain
//! unsupported. ADR-0032 — extract only, never execute.

pub mod bundle;
pub mod classify;
pub mod docm;
pub mod lab_docm;
pub mod lab_xlsm;
pub mod ms_ovba;
pub mod shadow;
pub mod xlsm;

pub use bundle::{
    DocumentModule, ModuleKind, ProjectBundle, SourceMeta, VbaModule, WorkbookHints,
};
pub use classify::{classify_source, ClassCounts, LineClass};
pub use docm::{extract_docm_bytes, extract_docm_path};
pub use shadow::{
    decode_shadow_b64, inject_shadow_vba, inject_shadow_vba_b64, inject_shadow_vba_word,
    inject_shadow_vba_word_b64, PackageKind,
};
pub use ms_ovba::{build_ms_ovba_cfb, extract_ms_ovba_modules};
pub use xlsm::{extract_bas_file, extract_bas_paths, extract_xlsm_bytes, extract_xlsm_path};
