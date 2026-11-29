//! Live event binder — register handlers from EraIr EventBind; fire from UI/host.

use era_vba_ast::{EraIrModule, EraProc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SheetEvent {
    Change,
    SelectionChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkbookEvent {
    Open,
    BeforeClose,
}

#[derive(Debug, Clone, Default)]
pub struct EventBinder {
    /// sheet_name (or `__active__`) → event → handler proc name
    pub sheet: HashMap<String, HashMap<String, String>>,
    pub workbook: HashMap<String, String>,
    pub document: HashMap<String, String>,
}

impl EventBinder {
    pub fn bind_from_module(&mut self, ir: &EraIrModule) {
        for ev in &ir.events {
            match ev.source.as_str() {
                "workbook" => {
                    self.workbook.insert(ev.event.clone(), ev.handler.clone());
                }
                "document" => {
                    self.document.insert(ev.event.clone(), ev.handler.clone());
                }
                _ => {
                    let sheet = ev
                        .sheet
                        .clone()
                        .unwrap_or_else(|| "__active__".into());
                    self.sheet
                        .entry(sheet)
                        .or_default()
                        .insert(ev.event.clone(), ev.handler.clone());
                }
            }
        }
    }

    pub fn sheet_handler(&self, sheet: &str, event: &str) -> Option<&str> {
        self.sheet
            .get(sheet)
            .and_then(|m| m.get(event))
            .map(|s| s.as_str())
            .or_else(|| {
                self.sheet
                    .get("__active__")
                    .and_then(|m| m.get(event))
                    .map(|s| s.as_str())
            })
    }

    pub fn workbook_handler(&self, event: &str) -> Option<&str> {
        self.workbook.get(event).map(|s| s.as_str())
    }

    pub fn find_proc<'a>(ir: &'a EraIrModule, name: &str) -> Option<&'a EraProc> {
        ir.procs
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
    }
}
