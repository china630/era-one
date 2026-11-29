//! ERA Tables pure core — `.erat` model, calc, convert, sync OpLog (S2/B0).
//!
//! No axum / Drive. Server surface: `era-tables-engine`.

pub mod calc;
pub mod chart_svg;
pub mod convert;
pub mod convert_ods;
pub mod model;
pub mod pdf_export;
pub mod sync;

#[cfg(feature = "script-udf")]
pub mod udf;

pub use chart_svg::chart_to_svg;
pub use model::EratSheet;
pub use pdf_export::{export_pdf as export_sheet_pdf, sheet_to_pdf_job};

#[cfg(feature = "script-udf")]
pub use udf::UdfRegistry;
