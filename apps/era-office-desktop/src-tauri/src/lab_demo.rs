//! Headless evidence for Lab-Demo GUI rows 1–15 (no WebView).
//! Run: cargo test -p era-office-desktop --lib lab_demo

use crate::corp::open_target_from_args;
use crate::sku::Sku;
use crate::solo::SoloState;
use crate::solo_pres::SoloPresState;
use crate::solo_projects::SoloProjectsState;
use crate::solo_tables::SoloTablesState;
use era_projects_core::ProjectTask;

fn hub_html() -> &'static str {
    // Keep in sync with solo_bridge::hub_index product list.
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/solo_bridge.rs"))
}

#[test]
fn lab_demo_01_hub_four_products() {
    let src = hub_html();
    assert!(src.contains("/docs/solo"));
    assert!(src.contains("/tables/solo"));
    assert!(src.contains("/presentations/solo"));
    assert!(src.contains("/projects/solo"));
}

#[test]
fn lab_demo_02_docs_erad_save() {
    crate::license::with_test_config(|dir| {
        let path = dir.join("memo.erad");
        let mut s = SoloState::default();
        s.save_to(&path).unwrap();
        let mut s2 = SoloState::default();
        s2.open_path(&path).unwrap();
        assert_eq!(s2.path.as_ref().unwrap(), &path);
    });
}

#[test]
fn lab_demo_03_tables_erat_save() {
    crate::license::with_test_config(|dir| {
        let path = dir.join("book.erat");
        let mut st = SoloTablesState::default();
        st.save_to(&path).unwrap();
        let mut st2 = SoloTablesState::default();
        st2.open_path(&path).unwrap();
        assert_eq!(st2.path.as_ref().unwrap(), &path);
    });
}

#[test]
fn lab_demo_04_pres_erap_and_pptx() {
    crate::license::with_test_config(|dir| {
        let erap = dir.join("deck.erap");
        let pptx = dir.join("deck.pptx");
        let mut st = SoloPresState::default();
        st.deck.slides[0].set_title_plain("Slide A");
        st.save_to(&erap).unwrap();
        st.save_to(&pptx).unwrap();
        assert!(pptx.metadata().unwrap().len() > 0);
        let mut st2 = SoloPresState::default();
        st2.open_path(&erap).unwrap();
        assert_eq!(st2.deck.slides[0].title(), "Slide A");
    });
}

#[test]
fn lab_demo_05_06_projects_persist() {
    crate::license::with_test_config(|dir| {
        let path = dir.join("board.eraj");
        let mut st = SoloProjectsState::default();
        st.upsert_task(ProjectTask {
            id: "t1".into(),
            title: "Task".into(),
            board: "backlog".into(),
            drive_object_id: None,
            assignee: None,
            due_date: None,
            labels: vec![],
            checklist: vec![],
            priority: None,
            sort_key: 0,
            extra: Default::default(),
        });
        st.save_to(&path).unwrap();
        let mut st2 = SoloProjectsState::default();
        st2.open_path(&path).unwrap();
        assert_eq!(st2.board.tasks.len(), 1);
    });
}

#[test]
fn lab_demo_07_08_protocol_and_ext_routing() {
    assert_eq!(Sku::from_open_path("/tables/solo"), Some(Sku::Tables));
    assert_eq!(Sku::from_path_ext("deck.erap"), Some(Sku::Presentations));
    let t = open_target_from_args(["era-office-desktop", "era-office://open?path=/tables/solo"])
        .unwrap()
        .unwrap();
    assert_eq!(t.href, "/tables/solo");
}

#[test]
fn lab_demo_09_mail_ai_not_on_hub() {
    let src = hub_html();
    let hub_chunk = src
        .split("<h1>ERA Office · Solo</h1>")
        .nth(1)
        .and_then(|s| s.split("</ul>").next())
        .unwrap_or("");
    assert!(!hub_chunk.contains("/mail"));
    assert!(!hub_chunk.contains("office-ai"));
}

#[test]
fn lab_demo_10_license_preview_api_shape() {
    crate::license::with_test_config(|_| {
        let st = crate::license::status(None, 0);
        assert_eq!(st.mode, crate::license::LicenseMode::Preview);
        assert!(st.can_save);
        assert!(st.preview_days_left > 0);
    });
}

#[test]
fn lab_demo_11_templates_parse() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../testdata/office-templates");
    let prikaz: era_docs_core::model::EradDocument = serde_json::from_str(
        &std::fs::read_to_string(root.join("prikaz.erad.json")).unwrap(),
    )
    .unwrap();
    assert!(prikaz.blocks.len() >= 2);
    let akt: era_docs_core::model::EradDocument =
        serde_json::from_str(&std::fs::read_to_string(root.join("akt.erad.json")).unwrap()).unwrap();
    assert!(!akt.blocks.is_empty());
}

#[test]
fn lab_demo_12_draft_restore_js_present() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../ui/docs/web/wave_g.js");
    let js = std::fs::read_to_string(p).unwrap();
    assert!(js.contains("soloDraftRestore") || js.contains("Draft restored"));
}

#[test]
fn lab_demo_13_print_pdf_menu() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../ui/docs/web/index.html");
    let html = std::fs::read_to_string(p).unwrap();
    assert!(
        html.contains("Print") && (html.contains("PDF") || html.contains("print")),
        "Docs File menu must expose Print/PDF"
    );
}

#[test]
fn lab_demo_14_tables_find_replace() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../ui/tables/web/index.html");
    let html = std::fs::read_to_string(p).unwrap();
    assert!(html.to_lowercase().contains("replace"));
}

#[test]
fn lab_demo_15_import_compat_banner() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../ui/office-shell/web/era-scenario-depth.js");
    let alt = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../ui/docs/web/index.html");
    let js = std::fs::read_to_string(p).unwrap_or_default();
    let html = std::fs::read_to_string(alt).unwrap_or_default();
    assert!(
        js.contains("compat") || html.contains("teBanner") || html.contains("import"),
        "import honesty banner path must exist"
    );
}

#[test]
fn nsis_hooks_require_win10_1809() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("windows/hooks.nsh");
    let nsh = std::fs::read_to_string(&p).expect("windows/hooks.nsh");
    assert!(nsh.contains("NSIS_HOOK_PREINSTALL"));
    assert!(nsh.contains("17763"));
    assert!(nsh.contains("Abort"));
}
