use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EraTy {
    Number,
    String,
    Bool,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EraExpr {
    LitInt {
        value: i64,
    },
    LitFloat {
        value: f64,
    },
    LitStr {
        value: String,
    },
    LitBool {
        value: bool,
    },
    Name {
        name: String,
    },
    BinOp {
        op: String,
        left: Box<EraExpr>,
        right: Box<EraExpr>,
    },
    UnaryOp {
        op: String,
        expr: Box<EraExpr>,
    },
    Call {
        callee: String,
        args: Vec<EraExpr>,
    },
    /// Placeholder for unresolved OM (should be lowered away)
    OmPending {
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EraStmt {
    Let {
        name: String,
        ty: EraTy,
        init: Option<EraExpr>,
    },
    Assign {
        name: String,
        value: EraExpr,
    },
    Return {
        value: Option<EraExpr>,
    },
    ForRange {
        var: String,
        from: EraExpr,
        to: EraExpr,
        body: Vec<EraStmt>,
    },
    If {
        cond: EraExpr,
        then_body: Vec<EraStmt>,
        else_body: Vec<EraStmt>,
    },
    Call {
        callee: String,
        args: Vec<EraExpr>,
        effectful: bool,
        async_required: bool,
    },
    Stub {
        reason: String,
        text: String,
        code: String,
    },
    OmSetValues {
        sheet: Option<EraExpr>,
        range: EraExpr,
        value: EraExpr,
        approx_active: bool,
    },
    OmGetValues {
        sheet: Option<EraExpr>,
        range: EraExpr,
        approx_active: bool,
        dest: Option<String>,
    },
    OmClear {
        sheet: Option<EraExpr>,
        range: EraExpr,
        approx_active: bool,
    },
    UiMsgBox {
        text: EraExpr,
    },
    UiInputBox {
        prompt: EraExpr,
        dest: Option<String>,
    },
    /// Phase F: open FormIR modal by name (sandbox host resolves schema).
    UiOpenModal {
        form_name: String,
    },
    /// Phase G: Word Docs EOM — set text on content/selection/range.
    DocSetText {
        /// `__doc_content__` | `__doc_selection__` | Call `__docRange`(start,end)
        target: EraExpr,
        text: EraExpr,
        approx_active: bool,
    },
    DocGetText {
        target: EraExpr,
        approx_active: bool,
        dest: Option<String>,
    },
    DocInsertAfter {
        target: EraExpr,
        text: EraExpr,
        approx_active: bool,
    },
    DocClear {
        target: EraExpr,
        approx_active: bool,
    },
    /// Phase E: post-validated LLM TypeScript snippet (allowlisted); emit verbatim.
    RawTs {
        code: String,
        /// e.g. `llm` / `mock`
        source: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProcKind {
    #[default]
    Sub,
    Udf,
    Event,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventBind {
    /// `"sheet"` or `"workbook"`
    pub source: String,
    /// Sheet name when known; `None` ⇒ `__active__` (approx)
    pub sheet: Option<String>,
    /// EOM event name: `change` | `selectionChange` | `open` | `beforeClose`
    pub event: String,
    /// Emitted TypeScript handler identifier
    pub handler: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UdfDecl {
    pub excel_name: String,
    pub export: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EraProc {
    pub name: String,
    pub is_function: bool,
    pub params: Vec<(String, EraTy)>,
    pub ret_ty: Option<EraTy>,
    pub body: Vec<EraStmt>,
    pub export: bool,
    /// Phase C: any EOM effectful op ⇒ async fn
    pub is_async: bool,
    /// Phase D: Sub / UDF / Event handler
    #[serde(default)]
    pub kind: ProcKind,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EraIrModule {
    pub name: String,
    pub procs: Vec<EraProc>,
    pub stubs: Vec<String>,
    #[serde(default)]
    pub diagnostics: Vec<String>,
    #[serde(default)]
    pub events: Vec<EventBind>,
    #[serde(default)]
    pub udfs: Vec<UdfDecl>,
}
