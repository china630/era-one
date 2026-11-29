//! EOM v1 mapper — VBA Office OM → EraIr (Phase C–G; Excel + Word).

mod events;
mod lower;
mod mapfile;
mod rewrite;
mod word;

pub use events::{classify_event, event_handler_name};
pub use lower::{lower_module_eom, Coverage, LowerOutput};
pub use mapfile::{
    load_excel_v1, load_excel_v1_1, load_word_v1, load_word_v1_1, ExcelMapFile, OmMapFile,
};
pub use rewrite::{peel_range_prop, rewrite_assign_target, Diagnostic};
pub use word::{peel_doc_target, rewrite_word_assign, rewrite_word_side_effect};
