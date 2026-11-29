//! Heuristic line classifier (Phase A diagnostics — not a full parser).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineClass {
    PureLang,
    OfficeApi,
    Event,
    HostInterop,
    FormUi,
    Ambiguous,
    EmptyOrComment,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClassCounts {
    pub pure_lang: usize,
    pub office_api: usize,
    pub event: usize,
    pub host_interop: usize,
    pub form_ui: usize,
    pub ambiguous: usize,
    pub empty_or_comment: usize,
    /// Lines that count toward LOC coverage (excludes empty/comment).
    pub loc_code: usize,
}

impl ClassCounts {
    pub fn merge(&mut self, other: &ClassCounts) {
        self.pure_lang += other.pure_lang;
        self.office_api += other.office_api;
        self.event += other.event;
        self.host_interop += other.host_interop;
        self.form_ui += other.form_ui;
        self.ambiguous += other.ambiguous;
        self.empty_or_comment += other.empty_or_comment;
        self.loc_code += other.loc_code;
    }

    /// Share of code LOC that is host_interop (Win32/COM risk).
    pub fn host_interop_pct(&self) -> f64 {
        if self.loc_code == 0 {
            return 0.0;
        }
        (self.host_interop as f64) * 100.0 / (self.loc_code as f64)
    }

    /// Office-shaped share: pure_lang + office_api + event (+ form stub later).
    pub fn office_shaped_pct(&self) -> f64 {
        if self.loc_code == 0 {
            return 0.0;
        }
        let n = self.pure_lang + self.office_api + self.event;
        (n as f64) * 100.0 / (self.loc_code as f64)
    }
}

pub fn classify_line(line: &str) -> LineClass {
    let t = line.trim();
    if t.is_empty() || t.starts_with('\'') || t.starts_with("Rem ") || t.starts_with("REM ") {
        return LineClass::EmptyOrComment;
    }
    let lower = t.to_ascii_lowercase();

    if lower.starts_with("declare ")
        || lower.contains(" declare ")
        || lower.contains("createobject(")
        || lower.contains("getobject(")
        || lower.contains("shell(")
        || lower.contains("wscript.")
        || lower.contains("adodb.")
        || lower.contains("scripting.filesystemobject")
    {
        return LineClass::HostInterop;
    }
    if lower.contains("userform")
        || (lower.contains(".show") && (lower.contains("frm") || lower.contains("form")))
        || lower.contains("controls(")
    {
        return LineClass::FormUi;
    }
    if lower.contains("worksheet_")
        || lower.contains("workbook_")
        || lower.contains("document_")
        || lower.starts_with("private sub worksheet_")
        || lower.starts_with("private sub workbook_")
        || lower.starts_with("public sub worksheet_")
        || lower.starts_with("public sub workbook_")
    {
        return LineClass::Event;
    }
    if lower.contains("range(")
        || lower.contains("cells(")
        || lower.contains("sheets(")
        || lower.contains("worksheets(")
        || lower.contains("workbooks(")
        || lower.contains("thisworkbook")
        || lower.contains("activesheet")
        || lower.contains("selection")
        || lower.contains("msgbox")
        || lower.contains("inputbox")
        || lower.contains(".value")
        || lower.contains(".formula")
    {
        return LineClass::OfficeApi;
    }
    if lower.starts_with("dim ")
        || lower.starts_with("for ")
        || lower.starts_with("if ")
        || lower.starts_with("elseif ")
        || lower.starts_with("else")
        || lower.starts_with("end ")
        || lower.starts_with("next")
        || lower.starts_with("select case")
        || lower.starts_with("case ")
        || lower.starts_with("do ")
        || lower.starts_with("loop")
        || lower.starts_with("while ")
        || lower.starts_with("wend")
        || lower.starts_with("function ")
        || lower.starts_with("sub ")
        || lower.starts_with("public function")
        || lower.starts_with("public sub")
        || lower.starts_with("private function")
        || lower.starts_with("private sub")
        || lower.starts_with("exit ")
        || lower.starts_with("option ")
        || lower.contains(" as integer")
        || lower.contains(" as long")
        || lower.contains(" as string")
        || lower.contains(" as double")
        || lower.contains(" as boolean")
        || lower.contains(" as variant")
    {
        return LineClass::PureLang;
    }
    // Assignments / calls without OM keywords
    if t.contains('=') || lower.starts_with("call ") || t.ends_with(')') {
        return LineClass::Ambiguous;
    }
    LineClass::Ambiguous
}

pub fn classify_source(source: &str) -> ClassCounts {
    let mut c = ClassCounts::default();
    for line in source.lines() {
        match classify_line(line) {
            LineClass::PureLang => {
                c.pure_lang += 1;
                c.loc_code += 1;
            }
            LineClass::OfficeApi => {
                c.office_api += 1;
                c.loc_code += 1;
            }
            LineClass::Event => {
                c.event += 1;
                c.loc_code += 1;
            }
            LineClass::HostInterop => {
                c.host_interop += 1;
                c.loc_code += 1;
            }
            LineClass::FormUi => {
                c.form_ui += 1;
                c.loc_code += 1;
            }
            LineClass::Ambiguous => {
                c.ambiguous += 1;
                c.loc_code += 1;
            }
            LineClass::EmptyOrComment => c.empty_or_comment += 1,
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_host_and_crud() {
        assert_eq!(
            classify_line(r#"Declare Function GetSystemMetrics Lib "user32" (ByVal n As Long) As Long"#),
            LineClass::HostInterop
        );
        assert_eq!(
            classify_line(r#"Private Declare Function GetSystemMetrics Lib "user32" (ByVal n As Long) As Long"#),
            LineClass::HostInterop
        );
        assert_eq!(
            classify_line(r#"Sheets("Data").Range("A1").Value = 1"#),
            LineClass::OfficeApi
        );
        assert_eq!(classify_line("For i = 1 To 10"), LineClass::PureLang);
        assert_eq!(
            classify_line("Private Sub Worksheet_Change(ByVal Target As Range)"),
            LineClass::Event
        );
    }
}
