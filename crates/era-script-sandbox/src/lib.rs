//! ERA Script sandbox — EOM host for migrated EraIr (ADR-0032 / TBL-SCRIPT-SANDBOX).
//!
//! **Honesty:** executes EraIr against an `.erat` sheet snapshot. Not a VBA engine.
//! Limits: max ops / loop iterations; no FS/net. Host injects workbook / ui / doc / UDF.

mod events;
mod exec;
mod limits;
mod value;

pub use events::{EventBinder, SheetEvent, WorkbookEvent};
pub use exec::{
    fire_sheet_event, fire_workbook_event, register_module, run_module, run_proc, SandboxResult,
    UiModalHost,
};
pub use limits::SandboxLimits;
pub use value::HostValue;

use era_tables_core::UdfRegistry;
use era_vba_form::FormIr;
use std::collections::HashMap;

/// Sandbox session bound to a workbook snapshot.
pub struct Sandbox {
    pub sheet: era_tables_core::EratSheet,
    pub limits: SandboxLimits,
    pub udfs: UdfRegistry,
    pub forms: HashMap<String, FormIr>,
    pub msg_log: Vec<String>,
    pub modal_log: Vec<String>,
    pub events: EventBinder,
    /// Docs content buffer (Phase G lite host).
    pub doc_content: String,
    pub doc_selection: String,
}

impl Sandbox {
    pub fn new(sheet: era_tables_core::EratSheet) -> Self {
        Self {
            sheet,
            limits: SandboxLimits::default(),
            udfs: UdfRegistry::new(),
            forms: HashMap::new(),
            msg_log: Vec::new(),
            modal_log: Vec::new(),
            events: EventBinder::default(),
            doc_content: String::new(),
            doc_selection: String::new(),
        }
    }

    pub fn with_form(mut self, form: FormIr) -> Self {
        self.forms.insert(form.name.clone(), form);
        self
    }

    pub fn register_forms(&mut self, forms: impl IntoIterator<Item = FormIr>) {
        for f in forms {
            self.forms.insert(f.name.clone(), f);
        }
    }
}
