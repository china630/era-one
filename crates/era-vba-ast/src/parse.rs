//! Recursive-descent parser for VBA PureLang subset.

use crate::lex::{kw_eq, tokenize, Tok};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum VbaTy {
    Number,
    String,
    Bool,
    Variant,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum VbaExpr {
    LitInt(i64),
    LitFloat(f64),
    LitStr(String),
    LitBool(bool),
    Name(String),
    BinOp {
        op: String,
        left: Box<VbaExpr>,
        right: Box<VbaExpr>,
    },
    UnaryOp {
        op: String,
        expr: Box<VbaExpr>,
    },
    Call {
        callee: String,
        args: Vec<VbaExpr>,
    },
    /// `obj.Field`
    Member {
        base: Box<VbaExpr>,
        field: String,
    },
    /// `obj.Method(args)`
    Method {
        base: Box<VbaExpr>,
        method: String,
        args: Vec<VbaExpr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum CaseArm {
    /// `Case Is >= 90`
    Compare { op: String, expr: VbaExpr },
    /// `Case 1` or `Case "A"`
    Equals(VbaExpr),
    Else,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VbaStmt {
    Dim {
        name: String,
        ty: VbaTy,
        init: Option<VbaExpr>,
    },
    /// Multi-dim: `Dim i As Long, total As Double`
    DimList(Vec<(String, VbaTy, Option<VbaExpr>)>),
    Assign {
        name: String,
        value: VbaExpr,
    },
    /// `Sheets("X").Range("A1").Value = v` (Phase C)
    AssignTarget {
        target: VbaExpr,
        value: VbaExpr,
    },
    For {
        var: String,
        from: VbaExpr,
        to: VbaExpr,
        body: Vec<VbaStmt>,
    },
    If {
        cond: VbaExpr,
        then_body: Vec<VbaStmt>,
        else_body: Vec<VbaStmt>,
    },
    Select {
        expr: VbaExpr,
        arms: Vec<(CaseArm, Vec<VbaStmt>)>,
    },
    Call {
        callee: String,
        args: Vec<VbaExpr>,
    },
    Exit {
        kind: String,
    },
    /// Method/OM call as statement (Phase C), e.g. `Range(...).ClearContents`
    SideEffect(VbaExpr),
    Stub {
        reason: String,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct VbaProc {
    pub name: String,
    pub is_function: bool,
    pub params: Vec<(String, VbaTy)>,
    pub ret_ty: Option<VbaTy>,
    pub body: Vec<VbaStmt>,
    pub export: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VbaModuleAst {
    pub name: String,
    pub option_explicit: bool,
    pub procs: Vec<VbaProc>,
    pub top_stubs: Vec<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("parse error at token {at}: {msg}")]
    Msg { at: usize, msg: String },
}

pub fn parse_module(name: &str, source: &str) -> Result<VbaModuleAst, ParseError> {
    let toks = tokenize(source);
    let mut p = Parser { toks, i: 0 };
    p.parse_module(name)
}

struct Parser {
    toks: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        self.toks.get(self.i).unwrap_or(&Tok::Eof)
    }

    fn bump(&mut self) -> Tok {
        let t = self.toks.get(self.i).cloned().unwrap_or(Tok::Eof);
        if self.i < self.toks.len() {
            self.i += 1;
        }
        t
    }

    fn skip_nl(&mut self) {
        while matches!(self.peek(), Tok::Newline) {
            self.bump();
        }
    }

    fn err(&self, msg: impl Into<String>) -> ParseError {
        ParseError::Msg {
            at: self.i,
            msg: msg.into(),
        }
    }

    fn parse_module(&mut self, name: &str) -> Result<VbaModuleAst, ParseError> {
        let mut option_explicit = false;
        let mut procs = Vec::new();
        let mut top_stubs = Vec::new();
        self.skip_nl();
        while !matches!(self.peek(), Tok::Eof) {
            self.skip_nl();
            if matches!(self.peek(), Tok::Eof) {
                break;
            }
            if kw_eq(self.peek(), "Option") {
                self.bump();
                if kw_eq(self.peek(), "Explicit") {
                    self.bump();
                    option_explicit = true;
                }
                self.skip_nl();
                continue;
            }
            let mut export = true;
            if kw_eq(self.peek(), "Public") {
                self.bump();
                export = true;
            } else if kw_eq(self.peek(), "Private") {
                self.bump();
                export = false;
            }
            if kw_eq(self.peek(), "Declare") {
                while !matches!(self.peek(), Tok::Newline | Tok::Eof) {
                    self.bump();
                }
                top_stubs.push("Declare".into());
                self.skip_nl();
                continue;
            }
            if kw_eq(self.peek(), "Sub") || kw_eq(self.peek(), "Function") {
                procs.push(self.parse_proc(export)?);
                continue;
            }
            // unknown top-level line → stub
            let mut parts = Vec::new();
            while !matches!(self.peek(), Tok::Newline | Tok::Eof) {
                parts.push(format!("{:?}", self.bump()));
            }
            if !parts.is_empty() {
                top_stubs.push(parts.join(" "));
            }
            self.skip_nl();
        }
        Ok(VbaModuleAst {
            name: name.into(),
            option_explicit,
            procs,
            top_stubs,
        })
    }

    fn parse_proc(&mut self, export: bool) -> Result<VbaProc, ParseError> {
        let is_function = kw_eq(self.peek(), "Function");
        if !kw_eq(self.peek(), "Sub") && !is_function {
            return Err(self.err("expected Sub or Function"));
        }
        self.bump();
        let name = match self.bump() {
            Tok::Ident(s) => s,
            _ => return Err(self.err("expected proc name")),
        };
        let mut params = Vec::new();
        if matches!(self.peek(), Tok::LParen) {
            self.bump();
            if !matches!(self.peek(), Tok::RParen) {
                loop {
                    // optional ByVal/ByRef
                    if kw_eq(self.peek(), "ByVal") || kw_eq(self.peek(), "ByRef") {
                        self.bump();
                    }
                    let pname = match self.bump() {
                        Tok::Ident(s) => s,
                        _ => return Err(self.err("expected param name")),
                    };
                    let ty = if kw_eq(self.peek(), "As") {
                        self.bump();
                        self.parse_ty()?
                    } else {
                        VbaTy::Variant
                    };
                    params.push((pname, ty));
                    if matches!(self.peek(), Tok::Comma) {
                        self.bump();
                        continue;
                    }
                    break;
                }
            }
            if !matches!(self.peek(), Tok::RParen) {
                return Err(self.err("expected )"));
            }
            self.bump();
        }
        let ret_ty = if is_function && kw_eq(self.peek(), "As") {
            self.bump();
            Some(self.parse_ty()?)
        } else {
            None
        };
        self.skip_nl();
        let end_kw = if is_function { "Function" } else { "Sub" };
        let body = self.parse_block_until(&["End"], Some(end_kw))?;
        // consume End Sub/Function
        if kw_eq(self.peek(), "End") {
            self.bump();
            if kw_eq(self.peek(), end_kw) {
                self.bump();
            }
        }
        self.skip_nl();
        Ok(VbaProc {
            name,
            is_function,
            params,
            ret_ty,
            body,
            export,
        })
    }

    fn parse_ty(&mut self) -> Result<VbaTy, ParseError> {
        match self.bump() {
            Tok::Ident(s) => Ok(match s.to_ascii_lowercase().as_str() {
                "integer" | "long" | "double" | "single" | "byte" | "currency" => VbaTy::Number,
                "string" => VbaTy::String,
                "boolean" => VbaTy::Bool,
                "variant" => VbaTy::Variant,
                other => VbaTy::Unknown(other.into()),
            }),
            _ => Err(self.err("expected type")),
        }
    }

    /// Parse statements until `End <end_tag>` or one of stop keywords at line start.
    fn parse_block_until(
        &mut self,
        stop: &[&str],
        end_tag: Option<&str>,
    ) -> Result<Vec<VbaStmt>, ParseError> {
        let mut body = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek(), Tok::Eof) {
                break;
            }
            if kw_eq(self.peek(), "End") {
                // peek End Sub/Function/If/Select
                let save = self.i;
                self.bump();
                let tag = match self.peek() {
                    Tok::Ident(s) => s.clone(),
                    _ => String::new(),
                };
                self.i = save;
                if let Some(et) = end_tag {
                    if tag.eq_ignore_ascii_case(et) {
                        break;
                    }
                }
                if stop.iter().any(|s| tag.eq_ignore_ascii_case(s))
                    || tag.eq_ignore_ascii_case("If")
                    || tag.eq_ignore_ascii_case("Select")
                    || tag.eq_ignore_ascii_case("Sub")
                    || tag.eq_ignore_ascii_case("Function")
                {
                    // only break for matching end_tag; for If/Select handled by callers
                    if end_tag.is_some()
                        && tag.eq_ignore_ascii_case(end_tag.unwrap_or(""))
                    {
                        break;
                    }
                    if end_tag.is_none() {
                        break;
                    }
                    // if End If while parsing Sub body — shouldn't happen
                    if end_tag.is_some()
                        && (tag.eq_ignore_ascii_case("Sub") || tag.eq_ignore_ascii_case("Function"))
                    {
                        break;
                    }
                }
            }
            // stop keywords at beginning of stmt (Else, Case, Next, End)
            if stop.iter().any(|s| kw_eq(self.peek(), s)) {
                break;
            }
            if kw_eq(self.peek(), "Next") {
                break;
            }
            body.push(self.parse_stmt()?);
        }
        Ok(body)
    }

    fn parse_stmt(&mut self) -> Result<VbaStmt, ParseError> {
        self.skip_nl();
        if kw_eq(self.peek(), "Dim") {
            return self.parse_dim();
        }
        if kw_eq(self.peek(), "For") {
            return self.parse_for();
        }
        if kw_eq(self.peek(), "If") {
            return self.parse_if();
        }
        if kw_eq(self.peek(), "Select") {
            return self.parse_select();
        }
        if kw_eq(self.peek(), "Exit") {
            self.bump();
            let kind = match self.bump() {
                Tok::Ident(s) => s,
                _ => "Unknown".into(),
            };
            self.skip_nl();
            return Ok(VbaStmt::Exit { kind });
        }
        if kw_eq(self.peek(), "Call") {
            self.bump();
            let callee = match self.bump() {
                Tok::Ident(s) => s,
                _ => return Err(self.err("expected callee after Call")),
            };
            let args = if matches!(self.peek(), Tok::LParen) {
                self.parse_arg_list()?
            } else if !matches!(self.peek(), Tok::Newline | Tok::Eof) {
                // Call Foo 1, 2
                let mut args = vec![self.parse_expr()?];
                while matches!(self.peek(), Tok::Comma) {
                    self.bump();
                    args.push(self.parse_expr()?);
                }
                args
            } else {
                vec![]
            };
            self.skip_nl();
            return Ok(VbaStmt::Call { callee, args });
        }

        // Host-interop lines: Declare already top-level; CreateObject → stub
        if looks_like_host_line(&self.toks[self.i..]) {
            return Ok(self.stub_rest_of_line("host_interop"));
        }

        // LValue / call statement (use primary+postfix so `=` is assignment, not comparison)
        if matches!(self.peek(), Tok::Ident(_)) {
            let save = self.i;
            match self.parse_primary() {
                Ok(lhs) => {
                    if matches!(self.peek(), Tok::Eq) {
                        self.bump();
                        let value = self.parse_expr()?;
                        self.skip_nl();
                        if let VbaExpr::Name(name) = &lhs {
                            return Ok(VbaStmt::Assign {
                                name: name.clone(),
                                value,
                            });
                        }
                        return Ok(VbaStmt::AssignTarget {
                            target: lhs,
                            value,
                        });
                    }
                    // MsgBox "text", vbInformation  (no parentheses)
                    if let VbaExpr::Name(ref name) = lhs {
                        let name_l = name.to_ascii_lowercase();
                        if (name_l == "msgbox" || name_l == "inputbox")
                            && !matches!(self.peek(), Tok::Newline | Tok::Eof)
                        {
                            let mut args = vec![self.parse_expr()?];
                            while matches!(self.peek(), Tok::Comma) {
                                self.bump();
                                args.push(self.parse_expr()?);
                            }
                            self.skip_nl();
                            return Ok(VbaStmt::Call {
                                callee: name.clone(),
                                args,
                            });
                        }
                    }
                    // Word/Excel: obj.InsertAfter "text" / .Delete (args without parentheses)
                    if let VbaExpr::Member { base, field } = &lhs {
                        if !matches!(self.peek(), Tok::Newline | Tok::Eof) {
                            let mut args = vec![self.parse_expr()?];
                            while matches!(self.peek(), Tok::Comma) {
                                self.bump();
                                args.push(self.parse_expr()?);
                            }
                            self.skip_nl();
                            return Ok(VbaStmt::SideEffect(VbaExpr::Method {
                                base: base.clone(),
                                method: field.clone(),
                                args,
                            }));
                        }
                    }
                    self.skip_nl();
                    match lhs {
                        VbaExpr::Call { callee, args } => {
                            return Ok(VbaStmt::Call { callee, args });
                        }
                        VbaExpr::Method { .. } | VbaExpr::Member { .. } => {
                            return Ok(VbaStmt::SideEffect(lhs));
                        }
                        VbaExpr::Name(_) => {
                            // bare ident stmt
                            return Ok(VbaStmt::Stub {
                                reason: "expr_stmt".into(),
                                text: format!("{lhs:?}"),
                            });
                        }
                        other => {
                            return Ok(VbaStmt::Stub {
                                reason: "expr_stmt".into(),
                                text: format!("{other:?}"),
                            });
                        }
                    }
                }
                Err(_) => {
                    self.i = save;
                }
            }
        }
        Ok(self.stub_rest_of_line("unparsed_stmt"))
    }

    fn stub_rest_of_line(&mut self, reason: &str) -> VbaStmt {
        let mut text = String::new();
        while !matches!(self.peek(), Tok::Newline | Tok::Eof) {
            text.push_str(&format!("{:?} ", self.bump()));
        }
        self.skip_nl();
        VbaStmt::Stub {
            reason: reason.into(),
            text: text.trim().into(),
        }
    }

    fn parse_dim(&mut self) -> Result<VbaStmt, ParseError> {
        self.bump(); // Dim
        let mut items = Vec::new();
        loop {
            let name = match self.bump() {
                Tok::Ident(s) => s,
                _ => return Err(self.err("expected name after Dim")),
            };
            let ty = if kw_eq(self.peek(), "As") {
                self.bump();
                self.parse_ty()?
            } else {
                VbaTy::Variant
            };
            let init = if matches!(self.peek(), Tok::Eq) {
                self.bump();
                Some(self.parse_expr()?)
            } else {
                None
            };
            items.push((name, ty, init));
            if matches!(self.peek(), Tok::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        self.skip_nl();
        if items.len() == 1 {
            let (name, ty, init) = items.remove(0);
            Ok(VbaStmt::Dim { name, ty, init })
        } else {
            Ok(VbaStmt::DimList(items))
        }
    }

    fn parse_for(&mut self) -> Result<VbaStmt, ParseError> {
        self.bump(); // For
        let var = match self.bump() {
            Tok::Ident(s) => s,
            _ => return Err(self.err("expected For variable")),
        };
        if !matches!(self.peek(), Tok::Eq) {
            return Err(self.err("expected = in For"));
        }
        self.bump();
        let from = self.parse_expr()?;
        if !kw_eq(self.peek(), "To") {
            return Err(self.err("expected To"));
        }
        self.bump();
        let to = self.parse_expr()?;
        self.skip_nl();
        let body = self.parse_block_until(&["Next"], None)?;
        if kw_eq(self.peek(), "Next") {
            self.bump();
            if let Tok::Ident(_) = self.peek() {
                self.bump(); // optional Next i
            }
        }
        self.skip_nl();
        Ok(VbaStmt::For {
            var,
            from,
            to,
            body,
        })
    }

    fn parse_if(&mut self) -> Result<VbaStmt, ParseError> {
        self.bump(); // If
        let cond = self.parse_expr()?;
        if !kw_eq(self.peek(), "Then") {
            return Err(self.err("expected Then"));
        }
        self.bump();
        // single-line If? if more tokens before NL, parse one stmt
        if !matches!(self.peek(), Tok::Newline | Tok::Eof) {
            let then_stmt = self.parse_stmt()?;
            let else_body = if kw_eq(self.peek(), "Else") {
                self.bump();
                vec![self.parse_stmt()?]
            } else {
                vec![]
            };
            return Ok(VbaStmt::If {
                cond,
                then_body: vec![then_stmt],
                else_body,
            });
        }
        self.skip_nl();
        let then_body = self.parse_block_until(&["Else", "ElseIf", "End"], None)?;
        let mut else_body = Vec::new();
        if kw_eq(self.peek(), "ElseIf") {
            // Nested If for ElseIf chain
            let rest = self.parse_elseif_as_if()?;
            else_body.push(rest);
        } else if kw_eq(self.peek(), "Else") {
            self.bump();
            self.skip_nl();
            else_body = self.parse_block_until(&["End"], None)?;
        }
        if kw_eq(self.peek(), "End") {
            self.bump();
            if kw_eq(self.peek(), "If") {
                self.bump();
            }
        }
        self.skip_nl();
        Ok(VbaStmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    fn parse_elseif_as_if(&mut self) -> Result<VbaStmt, ParseError> {
        self.bump(); // ElseIf
        let cond = self.parse_expr()?;
        if !kw_eq(self.peek(), "Then") {
            return Err(self.err("expected Then after ElseIf"));
        }
        self.bump();
        self.skip_nl();
        let then_body = self.parse_block_until(&["Else", "ElseIf", "End"], None)?;
        let mut else_body = Vec::new();
        if kw_eq(self.peek(), "ElseIf") {
            else_body.push(self.parse_elseif_as_if()?);
        } else if kw_eq(self.peek(), "Else") {
            self.bump();
            self.skip_nl();
            else_body = self.parse_block_until(&["End"], None)?;
        }
        // End If consumed by outer parse_if
        Ok(VbaStmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    fn parse_select(&mut self) -> Result<VbaStmt, ParseError> {
        self.bump(); // Select
        if !kw_eq(self.peek(), "Case") {
            return Err(self.err("expected Case after Select"));
        }
        self.bump();
        let expr = self.parse_expr()?;
        self.skip_nl();
        let mut arms = Vec::new();
        loop {
            self.skip_nl();
            if kw_eq(self.peek(), "End") {
                break;
            }
            if !kw_eq(self.peek(), "Case") {
                break;
            }
            self.bump();
            let arm = if kw_eq(self.peek(), "Else") {
                self.bump();
                CaseArm::Else
            } else if kw_eq(self.peek(), "Is") {
                self.bump();
                let op = match self.bump() {
                    Tok::Eq => "=".into(),
                    Tok::Ne => "<>".into(),
                    Tok::Lt => "<".into(),
                    Tok::Le => "<=".into(),
                    Tok::Gt => ">".into(),
                    Tok::Ge => ">=".into(),
                    other => return Err(self.err(format!("bad Case Is op {other:?}"))),
                };
                let e = self.parse_expr()?;
                CaseArm::Compare { op, expr: e }
            } else {
                CaseArm::Equals(self.parse_expr()?)
            };
            self.skip_nl();
            let body = self.parse_block_until(&["Case", "End"], None)?;
            arms.push((arm, body));
        }
        if kw_eq(self.peek(), "End") {
            self.bump();
            if kw_eq(self.peek(), "Select") {
                self.bump();
            }
        }
        self.skip_nl();
        Ok(VbaStmt::Select { expr, arms })
    }

    fn parse_arg_list(&mut self) -> Result<Vec<VbaExpr>, ParseError> {
        if !matches!(self.peek(), Tok::LParen) {
            return Err(self.err("expected ("));
        }
        self.bump();
        let mut args = Vec::new();
        if matches!(self.peek(), Tok::RParen) {
            self.bump();
            return Ok(args);
        }
        loop {
            args.push(self.parse_expr()?);
            if matches!(self.peek(), Tok::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        if !matches!(self.peek(), Tok::RParen) {
            return Err(self.err("expected )"));
        }
        self.bump();
        Ok(args)
    }

    // Pratt-ish: or/and → cmp → add → mul → unary → primary
    fn parse_expr(&mut self) -> Result<VbaExpr, ParseError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<VbaExpr, ParseError> {
        let mut left = self.parse_and()?;
        while kw_eq(self.peek(), "Or") {
            self.bump();
            let right = self.parse_and()?;
            left = VbaExpr::BinOp {
                op: "Or".into(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<VbaExpr, ParseError> {
        let mut left = self.parse_cmp()?;
        while kw_eq(self.peek(), "And") {
            self.bump();
            let right = self.parse_cmp()?;
            left = VbaExpr::BinOp {
                op: "And".into(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<VbaExpr, ParseError> {
        let mut left = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Tok::Eq => "=",
                Tok::Ne => "<>",
                Tok::Lt => "<",
                Tok::Le => "<=",
                Tok::Gt => ">",
                Tok::Ge => ">=",
                _ => break,
            };
            self.bump();
            let right = self.parse_add()?;
            left = VbaExpr::BinOp {
                op: op.into(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<VbaExpr, ParseError> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => "+",
                Tok::Minus => "-",
                Tok::Amp => "&",
                _ => break,
            };
            self.bump();
            let right = self.parse_mul()?;
            left = VbaExpr::BinOp {
                op: op.into(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<VbaExpr, ParseError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => "*",
                Tok::Slash => "/",
                _ => break,
            };
            self.bump();
            let right = self.parse_unary()?;
            left = VbaExpr::BinOp {
                op: op.into(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<VbaExpr, ParseError> {
        if kw_eq(self.peek(), "Not") {
            self.bump();
            let e = self.parse_unary()?;
            return Ok(VbaExpr::UnaryOp {
                op: "Not".into(),
                expr: Box::new(e),
            });
        }
        if matches!(self.peek(), Tok::Minus) {
            self.bump();
            let e = self.parse_unary()?;
            return Ok(VbaExpr::UnaryOp {
                op: "-".into(),
                expr: Box::new(e),
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<VbaExpr, ParseError> {
        let mut expr = match self.bump() {
            Tok::Int(n) => VbaExpr::LitInt(n),
            Tok::Float(n) => VbaExpr::LitFloat(n),
            Tok::Str(s) => VbaExpr::LitStr(s),
            Tok::Ident(s) => {
                if s.eq_ignore_ascii_case("True") {
                    VbaExpr::LitBool(true)
                } else if s.eq_ignore_ascii_case("False") {
                    VbaExpr::LitBool(false)
                } else if matches!(self.peek(), Tok::LParen) {
                    let args = self.parse_arg_list()?;
                    VbaExpr::Call { callee: s, args }
                } else {
                    VbaExpr::Name(s)
                }
            }
            Tok::LParen => {
                let e = self.parse_expr()?;
                if !matches!(self.peek(), Tok::RParen) {
                    return Err(self.err("expected )"));
                }
                self.bump();
                e
            }
            other => return Err(self.err(format!("unexpected expr token {other:?}"))),
        };
        // Postfix: .Field / .Method(args)
        loop {
            if matches!(self.peek(), Tok::Dot) {
                self.bump();
                let field = match self.bump() {
                    Tok::Ident(s) => s,
                    _ => return Err(self.err("expected member name after .")),
                };
                if matches!(self.peek(), Tok::LParen) {
                    let args = self.parse_arg_list()?;
                    expr = VbaExpr::Method {
                        base: Box::new(expr),
                        method: field,
                        args,
                    };
                } else {
                    expr = VbaExpr::Member {
                        base: Box::new(expr),
                        field,
                    };
                }
                continue;
            }
            break;
        }
        Ok(expr)
    }
}

fn looks_like_host_line(toks: &[Tok]) -> bool {
    for t in toks {
        if matches!(t, Tok::Newline | Tok::Eof) {
            break;
        }
        if let Tok::Ident(s) = t {
            let l = s.to_ascii_lowercase();
            if matches!(
                l.as_str(),
                "createobject" | "getobject" | "declare" | "shell"
            ) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_grade_select() {
        let src = r#"
Option Explicit
Public Function Grade(score As Long) As String
    Select Case score
        Case Is >= 90
            Grade = "A"
        Case Is >= 75
            Grade = "B"
        Case Else
            Grade = "C"
    End Select
End Function
"#;
        let m = parse_module("GradeMod", src).unwrap();
        assert!(m.option_explicit);
        assert_eq!(m.procs.len(), 1);
        assert!(m.procs[0].is_function);
        assert!(matches!(m.procs[0].body[0], VbaStmt::Select { .. }));
    }

    #[test]
    fn parse_for_dim() {
        let src = r#"
Public Sub Fill()
    Dim i As Long
    For i = 1 To 10
        i = i
    Next i
End Sub
"#;
        let m = parse_module("M", src).unwrap();
        assert_eq!(m.procs[0].body.len(), 2);
    }
}
