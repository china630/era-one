//! VBA PureLang subset → VbaAst → EraIr (Phase B).
//! Office OM / host interop lines become stubs until Phase C.

pub mod ir;
pub mod lex;
pub mod lower;
pub mod parse;

pub use ir::{
    EraExpr, EraIrModule, EraProc, EraStmt, EraTy, EventBind, ProcKind, UdfDecl,
};
pub use lower::lower_module;
pub use parse::{
    parse_module, CaseArm, ParseError, VbaExpr, VbaModuleAst, VbaProc, VbaStmt, VbaTy,
};
