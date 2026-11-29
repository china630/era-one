use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct OmMapFile {
    pub version: String,
    pub product: String,
    #[serde(default)]
    pub patterns: Vec<PatternRow>,
}

/// Back-compat alias (Phase C).
pub type ExcelMapFile = OmMapFile;

#[derive(Debug, Clone, Deserialize)]
pub struct PatternRow {
    pub id: String,
    pub fidelity: String,
    #[serde(default)]
    pub diagnostic: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

pub fn load_excel_v1() -> OmMapFile {
    let raw = include_str!("../maps/excel_v1.yaml");
    serde_yaml::from_str(raw).expect("excel_v1.yaml")
}

pub fn load_word_v1() -> OmMapFile {
    let raw = include_str!("../maps/word_v1.yaml");
    serde_yaml::from_str(raw).expect("word_v1.yaml")
}

/// H4 backlog map (stubs / errors) — does not replace v1 emit surface.
pub fn load_excel_v1_1() -> OmMapFile {
    let raw = include_str!("../maps/excel_v1_1.yaml");
    serde_yaml::from_str(raw).expect("excel_v1_1.yaml")
}

pub fn load_word_v1_1() -> OmMapFile {
    let raw = include_str!("../maps/word_v1_1.yaml");
    serde_yaml::from_str(raw).expect("word_v1_1.yaml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excel_v1_loads() {
        let m = load_excel_v1();
        assert_eq!(m.version, "1.0");
        assert!(m.patterns.iter().any(|p| p.id == "sheets_range_value_set"));
    }

    #[test]
    fn word_v1_loads() {
        let m = load_word_v1();
        assert_eq!(m.product, "word");
        assert!(m.patterns.iter().any(|p| p.id == "selection_text_set"));
    }

    #[test]
    fn excel_v1_1_backlog_loads() {
        let m = load_excel_v1_1();
        assert_eq!(m.version, "1.1");
        assert!(m.patterns.iter().any(|p| p.id == "pivot_cache"));
        assert!(m.patterns.iter().any(|p| p.id == "ambiguous_call"));
    }

    #[test]
    fn word_v1_1_backlog_loads() {
        let m = load_word_v1_1();
        assert_eq!(m.version, "1.1");
        assert!(m.patterns.iter().any(|p| p.id == "paragraphs"));
    }
}
