//! Simple VBA tokenizer for PureLang subset.

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    Amp,
    LParen,
    RParen,
    Comma,
    Dot,
    Newline,
    Eof,
}

pub fn tokenize(src: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '\r' {
            i += 1;
            continue;
        }
        if c == '\n' {
            out.push(Tok::Newline);
            i += 1;
            continue;
        }
        if c == ' ' || c == '\t' {
            i += 1;
            continue;
        }
        if c == '\'' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == '"' {
            i += 1;
            let mut s = String::new();
            while i < bytes.len() {
                if bytes[i] == b'"' {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                        s.push('"');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                s.push(bytes[i] as char);
                i += 1;
            }
            out.push(Tok::Str(s));
            continue;
        }
        if c == '&' {
            out.push(Tok::Amp);
            i += 1;
            continue;
        }
        if c == '=' {
            out.push(Tok::Eq);
            i += 1;
            continue;
        }
        if c == '<' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                out.push(Tok::Ne);
                i += 2;
            } else if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                out.push(Tok::Le);
                i += 2;
            } else {
                out.push(Tok::Lt);
                i += 1;
            }
            continue;
        }
        if c == '>' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                out.push(Tok::Ge);
                i += 2;
            } else {
                out.push(Tok::Gt);
                i += 1;
            }
            continue;
        }
        if c == '+' {
            out.push(Tok::Plus);
            i += 1;
            continue;
        }
        if c == '-' {
            out.push(Tok::Minus);
            i += 1;
            continue;
        }
        if c == '*' {
            out.push(Tok::Star);
            i += 1;
            continue;
        }
        if c == '/' {
            out.push(Tok::Slash);
            i += 1;
            continue;
        }
        if c == '(' {
            out.push(Tok::LParen);
            i += 1;
            continue;
        }
        if c == ')' {
            out.push(Tok::RParen);
            i += 1;
            continue;
        }
        if c == ',' {
            out.push(Tok::Comma);
            i += 1;
            continue;
        }
        if c == '.' {
            out.push(Tok::Dot);
            i += 1;
            continue;
        }
        if c == '_' && i + 1 < bytes.len() && (bytes[i + 1] == b'\r' || bytes[i + 1] == b'\n') {
            // line continuation
            i += 1;
            while i < bytes.len() && (bytes[i] == b'\r' || bytes[i] == b'\n' || bytes[i] == b' ') {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            let ident = src[start..i].to_string();
            out.push(Tok::Ident(ident));
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            i += 1;
            let mut is_float = false;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !is_float {
                    is_float = true;
                    i += 1;
                } else {
                    break;
                }
            }
            let num = &src[start..i];
            if is_float {
                out.push(Tok::Float(num.parse().unwrap_or(0.0)));
            } else {
                out.push(Tok::Int(num.parse().unwrap_or(0)));
            }
            continue;
        }
        // skip unknown char
        i += 1;
    }
    out.push(Tok::Eof);
    out
}

pub fn kw_eq(tok: &Tok, word: &str) -> bool {
    match tok {
        Tok::Ident(s) => s.eq_ignore_ascii_case(word),
        _ => false,
    }
}
