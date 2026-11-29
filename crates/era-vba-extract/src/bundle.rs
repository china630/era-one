use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectBundle {
    pub source: SourceMeta,
    #[serde(default)]
    pub modules: Vec<VbaModule>,
    #[serde(default)]
    pub document_modules: Vec<DocumentModule>,
    #[serde(default)]
    pub forms: Vec<serde_json::Value>,
    #[serde(default)]
    pub references: Vec<serde_json::Value>,
    pub workbook: WorkbookHints,
    /// Optional original vbaProject.bin (base64) for shadow roundtrip later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow_vba_blob_b64: Option<String>,
    /// Phase A classifier totals (LOC heuristic).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_counts: Option<crate::classify::ClassCounts>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SourceMeta {
    pub path: String,
    pub sha256: String,
    /// `bas` | `xlsm` | `bas_corpus`
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VbaModule {
    pub name: String,
    pub kind: ModuleKind,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    Std,
    Class,
    Worksheet,
    Workbook,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentModule {
    pub name: String,
    pub kind: ModuleKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WorkbookHints {
    #[serde(default)]
    pub sheets: Vec<String>,
    /// Formula tokens that look like UDF calls (not in Excel builtin denylist).
    #[serde(default)]
    pub udf_formula_hits: Vec<String>,
    #[serde(default)]
    pub has_vba_project: bool,
    #[serde(default)]
    pub cfb_entries: Vec<String>,
    /// `era_lab` | `ms_ovba_pending` | `none`
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vba_format: String,
}

impl ProjectBundle {
    pub fn with_class_counts(mut self) -> Self {
        let mut counts = crate::classify::ClassCounts::default();
        for m in &self.modules {
            counts.merge(&crate::classify::classify_source(&m.source));
        }
        self.class_counts = Some(counts);
        self
    }
}
