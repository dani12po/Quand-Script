use crate::diag::{Diag, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(i64),
    Float(f64),
    Str(String),
    Ident(String),
    Fn,
    Let,
    Mut,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Match,
    Struct,
    Enum,
    Import,
    Return,
    True,
    False,
    And,
    Or,
    Not,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Assign,
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

fn err(file: &str, line: usize, col: usize, msg: &str) -> Diag {
    Diag::coded(file, Span { line, col }, "E004", msg.to_string())
}

fn err_code(file: &str, line: usize, col: usize, code: &'static str, msg: &str) -> Diag {
    Diag::coded(file, Span { line, col }, code, msg.to_string())
}

pub const MAX_TOKENS: usize = 200_000;
pub const MAX_LINE_BYTES: usize = 65_536;

pub fn lex(file: &str, src: &str) -> Result<Vec<Token>, Diag> {
    let mut toks = Vec::new();
    let mut indents: Vec<usize> = vec![0];
    let lines: Vec<&str> = src.lines().collect();
    for (idx, raw) in lines.iter().enumerate() {
        let line = idx + 1;
        if raw.len() > MAX_LINE_BYTES {
            return Err(err_code(
                file,
                line,
                1,
                "E001",
                &format!("line exceeds maximum length ({} bytes)", MAX_LINE_BYTES),
            ));
        }
        let bytes = raw.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            if bytes[i] == b'\t' {
                return Err(err(
                    file,
                    line,
                    i + 1,
                    "tab character in indentation is not allowed; use spaces",
                ));
            }
            i += 1;
        }
        let indent = i;
        let rest = &raw[i..];
        if rest.trim().is_empty() || rest.starts_with('#') {
            continue; // blank / comment-only line
        }
        let top = *indents.last().unwrap();
        if indent > top {
            indents.push(indent);
            toks.push(Token {
                tok: Tok::Indent,
                span: Span {
                    line,
                    col: indent + 1,
                },
            });
        } else if indent < top {
            while *indents.last().unwrap() > indent {
                indents.pop();
                toks.push(Token {
                    tok: Tok::Dedent,
                    span: Span {
                        line,
                        col: indent + 1,
                    },
                });
            }
            if *indents.last().unwrap() != indent {
                return Err(err(file, line, indent + 1, "inconsistent indentation"));
            }
        }
        let line_start = toks.len();
        let chars: Vec<char> = raw.chars().collect();
        // byte index -> col (1-based) via char index; sources are expected ASCII in strings/indents MVP
        let mut ci = raw[..i].chars().count();
        while ci < chars.len() {
            let c = chars[ci];
            let col = ci + 1;
            let span = Span { line, col };
            match c {
                ' ' | '\r' => {
                    ci += 1;
                }
                '#' => break,
                '.' => {
                    toks.push(Token {
                        tok: Tok::Dot,
                        span,
                    });
                    ci += 1;
                }
                '[' => {
                    toks.push(Token {
                        tok: Tok::LBracket,
                        span,
                    });
                    ci += 1;
                }
                ']' => {
                    toks.push(Token {
                        tok: Tok::RBracket,
                        span,
                    });
                    ci += 1;
                }
                '(' => {
                    toks.push(Token {
                        tok: Tok::LParen,
                        span,
                    });
                    ci += 1;
                }
                ')' => {
                    toks.push(Token {
                        tok: Tok::RParen,
                        span,
                    });
                    ci += 1;
                }
                ',' => {
                    toks.push(Token {
                        tok: Tok::Comma,
                        span,
                    });
                    ci += 1;
                }
                ':' => {
                    toks.push(Token {
                        tok: Tok::Colon,
                        span,
                    });
                    ci += 1;
                }
                '+' => {
                    toks.push(Token {
                        tok: Tok::Plus,
                        span,
                    });
                    ci += 1;
                }
                '*' => {
                    toks.push(Token {
                        tok: Tok::Star,
                        span,
                    });
                    ci += 1;
                }
                '/' => {
                    toks.push(Token {
                        tok: Tok::Slash,
                        span,
                    });
                    ci += 1;
                }
                '%' => {
                    toks.push(Token {
                        tok: Tok::Percent,
                        span,
                    });
                    ci += 1;
                }
                '-' => {
                    if ci + 1 < chars.len() && chars[ci + 1] == '>' {
                        toks.push(Token {
                            tok: Tok::Arrow,
                            span,
                        });
                        ci += 2;
                    } else {
                        toks.push(Token {
                            tok: Tok::Minus,
                            span,
                        });
                        ci += 1;
                    }
                }
                '=' => {
                    if ci + 1 < chars.len() && chars[ci + 1] == '=' {
                        toks.push(Token {
                            tok: Tok::EqEq,
                            span,
                        });
                        ci += 2;
                    } else {
                        toks.push(Token {
                            tok: Tok::Assign,
                            span,
                        });
                        ci += 1;
                    }
                }
                '!' => {
                    if ci + 1 < chars.len() && chars[ci + 1] == '=' {
                        toks.push(Token {
                            tok: Tok::NotEq,
                            span,
                        });
                        ci += 2;
                    } else {
                        return Err(err(
                            file,
                            line,
                            col,
                            "unexpected character '!' (use '!=' or 'not')",
                        ));
                    }
                }
                '<' => {
                    if ci + 1 < chars.len() && chars[ci + 1] == '=' {
                        toks.push(Token {
                            tok: Tok::LtEq,
                            span,
                        });
                        ci += 2;
                    } else {
                        toks.push(Token { tok: Tok::Lt, span });
                        ci += 1;
                    }
                }
                '>' => {
                    if ci + 1 < chars.len() && chars[ci + 1] == '=' {
                        toks.push(Token {
                            tok: Tok::GtEq,
                            span,
                        });
                        ci += 2;
                    } else {
                        toks.push(Token { tok: Tok::Gt, span });
                        ci += 1;
                    }
                }
                '"' => {
                    ci += 1;
                    let mut s = String::new();
                    let mut closed = false;
                    while ci < chars.len() {
                        match chars[ci] {
                            '"' => {
                                closed = true;
                                ci += 1;
                                break;
                            }
                            '\\' => {
                                ci += 1;
                                if ci >= chars.len() {
                                    break;
                                }
                                match chars[ci] {
                                    'n' => s.push('\n'),
                                    't' => s.push('\t'),
                                    '"' => s.push('"'),
                                    '\\' => s.push('\\'),
                                    other => {
                                        return Err(err(
                                            file,
                                            line,
                                            ci + 1,
                                            &format!("invalid escape '\\{}'", other),
                                        ))
                                    }
                                }
                                ci += 1;
                            }
                            ch => {
                                s.push(ch);
                                ci += 1;
                            }
                        }
                    }
                    if !closed {
                        return Err(err(file, line, col, "unterminated string literal"));
                    }
                    toks.push(Token {
                        tok: Tok::Str(s),
                        span,
                    });
                }
                _ if c.is_ascii_digit() => {
                    let start = ci;
                    while ci < chars.len() && chars[ci].is_ascii_digit() {
                        ci += 1;
                    }
                    let mut is_float = false;
                    if ci + 1 < chars.len() && chars[ci] == '.' && chars[ci + 1].is_ascii_digit() {
                        is_float = true;
                        ci += 1;
                        while ci < chars.len() && chars[ci].is_ascii_digit() {
                            ci += 1;
                        }
                    }
                    let text: String = chars[start..ci].iter().collect();
                    if is_float {
                        match text.parse::<f64>() {
                            Ok(v) => toks.push(Token {
                                tok: Tok::Float(v),
                                span,
                            }),
                            Err(_) => return Err(err(file, line, col, "invalid float literal")),
                        }
                    } else {
                        match text.parse::<i64>() {
                            Ok(v) => toks.push(Token {
                                tok: Tok::Int(v),
                                span,
                            }),
                            Err(_) => {
                                return Err(err(
                                    file,
                                    line,
                                    col,
                                    "integer literal out of range (i64)",
                                ))
                            }
                        }
                    }
                }
                _ if c.is_alphabetic() || c == '_' => {
                    let start = ci;
                    while ci < chars.len() && (chars[ci].is_alphanumeric() || chars[ci] == '_') {
                        ci += 1;
                    }
                    let text: String = chars[start..ci].iter().collect();
                    let tok = match text.as_str() {
                        "fn" => Tok::Fn,
                        "let" => Tok::Let,
                        "mut" => Tok::Mut,
                        "if" => Tok::If,
                        "elif" => Tok::Elif,
                        "else" => Tok::Else,
                        "while" => Tok::While,
                        "for" => Tok::For,
                        "in" => Tok::In,
                        "match" => Tok::Match,
                        "struct" => Tok::Struct,
                        "enum" => Tok::Enum,
                        "import" => Tok::Import,
                        "return" => Tok::Return,
                        "true" => Tok::True,
                        "false" => Tok::False,
                        "and" => Tok::And,
                        "or" => Tok::Or,
                        "not" => Tok::Not,
                        _ => Tok::Ident(text),
                    };
                    toks.push(Token { tok, span });
                }
                _ => {
                    return Err(err(
                        file,
                        line,
                        col,
                        &format!("unexpected character '{}'", c),
                    ))
                }
            }
        }
        if toks.len() > line_start {
            toks.push(Token {
                tok: Tok::Newline,
                span: Span {
                    line,
                    col: raw.chars().count() + 1,
                },
            });
        }
    }
    while indents.len() > 1 {
        indents.pop();
        let l = lines.len().max(1);
        toks.push(Token {
            tok: Tok::Dedent,
            span: Span { line: l, col: 1 },
        });
    }
    toks.push(Token {
        tok: Tok::Eof,
        span: Span {
            line: lines.len().max(1),
            col: 1,
        },
    });
    if toks.len() > MAX_TOKENS {
        let t = &toks[MAX_TOKENS];
        return Err(err_code(
            file,
            t.span.line,
            t.span.col,
            "E001",
            &format!("too many tokens (maximum {})", MAX_TOKENS),
        ));
    }
    Ok(toks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_source_yields_eof() {
        let toks = lex("t.qd", "").unwrap();
        assert!(toks.iter().any(|t| matches!(t.tok, Tok::Eof)));
    }

    #[test]
    fn spans_track_line_and_column() {
        let toks = lex("t.qd", "fn main():\n    print(1)\n").unwrap();
        assert_eq!(toks[0].span, Span { line: 1, col: 1 });
        let int_tok = toks
            .iter()
            .find(|t| matches!(t.tok, Tok::Int(1)))
            .expect("int token");
        assert_eq!(int_tok.span.line, 2);
    }

    #[test]
    fn unterminated_string_is_e004() {
        let d = lex("t.qd", "\"abc").unwrap_err();
        assert_eq!(d.code, "E004");
    }

    #[test]
    fn tab_indentation_is_e004() {
        let d = lex("t.qd", "fn main():\n\tprint(1)\n").unwrap_err();
        assert_eq!(d.code, "E004");
    }

    #[test]
    fn invalid_escape_is_e004() {
        let d = lex("t.qd", "print(\"a\\q\")\n").unwrap_err();
        assert_eq!(d.code, "E004");
    }

    #[test]
    fn overlong_line_is_e001() {
        let src = "x".repeat(70_000);
        let d = lex("t.qd", &src).unwrap_err();
        assert_eq!(d.code, "E001");
    }

    #[test]
    fn unicode_inside_string_literal_lexes() {
        let toks = lex("t.qd", "print(\"HÉLLO\")\n").unwrap();
        assert!(toks.iter().any(|t| matches!(t.tok, Tok::Str(_))));
    }
}
