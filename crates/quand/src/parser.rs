use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::lexer::{Tok, Token};

const MAX_EXPR_DEPTH: usize = 100;

pub struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    file: &'a str,
    expr_depth: usize,
}

pub fn parse(file: &str, toks: &[Token]) -> Result<Program, Diag> {
    let mut p = Parser {
        toks,
        pos: 0,
        file,
        expr_depth: 0,
    };
    p.parse_program()
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }
    fn peek2(&self) -> &Token {
        let i = (self.pos + 1).min(self.toks.len() - 1);
        &self.toks[i]
    }
    fn bump(&mut self) -> Token {
        let t = self.toks[self.pos.min(self.toks.len() - 1)].clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    fn at(&self, t: &Tok) -> bool {
        &self.peek().tok == t
    }
    fn err<T>(&self, tok: &Token, msg: &str) -> Result<T, Diag> {
        Err(Diag::coded(self.file, tok.span, "E004", msg.to_string()))
    }
    fn expect(&mut self, t: &Tok, what: &str) -> Result<Token, Diag> {
        if self.at(t) {
            Ok(self.bump())
        } else {
            let tok = self.peek().clone();
            self.err(
                &tok,
                &format!("expected {}, found {}", what, describe(&tok.tok)),
            )
        }
    }
    fn ident(&mut self) -> Result<(String, Span), Diag> {
        match self.peek().tok.clone() {
            Tok::Ident(n) => {
                let s = self.peek().span;
                self.bump();
                Ok((n, s))
            }
            _ => {
                let tok = self.peek().clone();
                self.err(&tok, "expected identifier")
            }
        }
    }
    fn expect_newline(&mut self) -> Result<(), Diag> {
        if self.at(&Tok::Newline) {
            self.bump();
            Ok(())
        } else if self.at(&Tok::Eof) || self.at(&Tok::Dedent) {
            Ok(())
        } else {
            let tok = self.peek().clone();
            self.err(&tok, "expected end of line")
        }
    }

    fn parse_program(&mut self) -> Result<Program, Diag> {
        let mut funcs = Vec::new();
        let mut structs = Vec::new();
        let mut enums = Vec::new();
        let mut imports = Vec::new();
        while !self.at(&Tok::Eof) {
            match self.peek().tok {
                Tok::Import => {
                    self.bump();
                    let (name, s) = self.ident()?;
                    imports.push((name, s));
                    self.expect_newline()?;
                }
                Tok::Struct => structs.push(self.parse_struct()?),
                Tok::Enum => enums.push(self.parse_enum()?),
                _ => funcs.push(self.parse_func()?),
            }
        }
        Ok(Program {
            funcs,
            structs,
            enums,
            imports,
        })
    }

    fn parse_struct(&mut self) -> Result<StructDef, Diag> {
        let kw = self.expect(&Tok::Struct, "'struct'")?;
        let (name, _) = self.ident()?;
        self.expect(&Tok::Colon, "':'")?;
        self.expect(&Tok::Newline, "newline after ':'")?;
        self.expect(&Tok::Indent, "indented block")?;
        let mut fields = Vec::new();
        while !self.at(&Tok::Dedent) && !self.at(&Tok::Eof) {
            let (fname, fs) = self.ident()?;
            self.expect(&Tok::Colon, "':'")?;
            let fty = self.parse_type()?;
            fields.push((fname, fty, fs));
            self.expect_newline()?;
        }
        self.expect(&Tok::Dedent, "end of block")?;
        Ok(StructDef {
            name,
            fields,
            span: kw.span,
        })
    }

    fn parse_enum(&mut self) -> Result<EnumDef, Diag> {
        let kw = self.expect(&Tok::Enum, "'enum'")?;
        let (name, _) = self.ident()?;
        self.expect(&Tok::Colon, "':'")?;
        self.expect(&Tok::Newline, "newline after ':'")?;
        self.expect(&Tok::Indent, "indented block")?;
        let mut variants = Vec::new();
        while !self.at(&Tok::Dedent) && !self.at(&Tok::Eof) {
            let (vname, vs) = self.ident()?;
            let payload = if self.at(&Tok::LParen) {
                self.bump();
                let t = self.parse_type()?;
                self.expect(&Tok::RParen, "')'")?;
                Some(t)
            } else {
                None
            };
            variants.push((vname, payload, vs));
            self.expect_newline()?;
        }
        self.expect(&Tok::Dedent, "end of block")?;
        Ok(EnumDef {
            name,
            variants,
            span: kw.span,
        })
    }

    fn parse_type(&mut self) -> Result<Type, Diag> {
        match self.peek().tok.clone() {
            Tok::Ident(n) => {
                self.bump();
                let t = match n.as_str() {
                    "Bool" => Type::Bool,
                    "Int" => Type::Int,
                    "Float" => Type::Float,
                    "String" => Type::String,
                    "List" => {
                        self.expect(&Tok::LBracket, "'[' after List")?;
                        let inner = self.parse_type()?;
                        self.expect(&Tok::RBracket, "']'")?;
                        Type::List(Box::new(inner))
                    }
                    "Option" => {
                        self.expect(&Tok::LBracket, "'[' after Option")?;
                        let inner = self.parse_type()?;
                        self.expect(&Tok::RBracket, "']'")?;
                        Type::Option(Box::new(inner))
                    }
                    "Result" => {
                        self.expect(&Tok::LBracket, "'[' after Result")?;
                        let ok = self.parse_type()?;
                        self.expect(&Tok::Comma, "','")?;
                        let err = self.parse_type()?;
                        self.expect(&Tok::RBracket, "']'")?;
                        Type::Result(Box::new(ok), Box::new(err))
                    }
                    _ => Type::Named(n),
                };
                Ok(t)
            }
            _ => {
                let tok = self.peek().clone();
                self.err(&tok, "expected type")
            }
        }
    }

    fn parse_func(&mut self) -> Result<Func, Diag> {
        let kw = self.expect(&Tok::Fn, "'fn'")?;
        let (name, name_span) = self.ident()?;
        self.expect(&Tok::LParen, "'('")?;
        let mut params = Vec::new();
        if !self.at(&Tok::RParen) {
            loop {
                let (pn, ps) = self.ident()?;
                self.expect(&Tok::Colon, "':'")?;
                let pt = self.parse_type()?;
                params.push((pn, pt, ps));
                if self.at(&Tok::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RParen, "')'")?;
        let ret = if self.at(&Tok::Arrow) {
            self.bump();
            self.parse_type()?
        } else {
            Type::Unit
        };
        let body = self.parse_suite()?;
        Ok(Func {
            name,
            params,
            ret,
            body,
            span: Span {
                line: kw.span.line,
                col: name_span.col,
            },
        })
    }

    fn parse_suite(&mut self) -> Result<Vec<Stmt>, Diag> {
        self.expect(&Tok::Colon, "':'")?;
        self.expect(&Tok::Newline, "newline after ':'")?;
        self.expect(&Tok::Indent, "indented block")?;
        let mut stmts = Vec::new();
        while !self.at(&Tok::Dedent) && !self.at(&Tok::Eof) {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(&Tok::Dedent, "end of block")?;
        Ok(stmts)
    }

    fn parse_pattern(&mut self) -> Result<Pattern, Diag> {
        let tok = self.peek().clone();
        match tok.tok.clone() {
            Tok::Ident(name) => {
                self.bump();
                if name == "_" {
                    return Ok(Pattern::Wildcard(tok.span));
                }
                let binding = if self.at(&Tok::LParen) {
                    self.bump();
                    let (b, _) = self.ident()?;
                    self.expect(&Tok::RParen, "')'")?;
                    Some(b)
                } else {
                    None
                };
                Ok(Pattern::Variant {
                    name,
                    binding,
                    span: tok.span,
                })
            }
            _ => self.err(&tok, "expected match pattern (variant name or '_')"),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diag> {
        match self.peek().tok.clone() {
            Tok::Let | Tok::Mut => {
                let kw = self.bump();
                let mutable = kw.tok == Tok::Mut;
                let (name, _) = self.ident()?;
                let ty = if self.at(&Tok::Colon) {
                    self.bump();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(&Tok::Assign, "'='")?;
                let expr = self.parse_expr()?;
                self.expect_newline()?;
                Ok(Stmt::Let {
                    name,
                    mutable,
                    ty,
                    expr,
                    span: kw.span,
                })
            }
            Tok::Return => {
                let kw = self.bump();
                let expr = if self.at(&Tok::Newline) || self.at(&Tok::Eof) || self.at(&Tok::Dedent)
                {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect_newline()?;
                Ok(Stmt::Return {
                    expr,
                    span: kw.span,
                })
            }
            Tok::If => {
                let kw = self.bump();
                let cond = self.parse_expr()?;
                let body = self.parse_suite()?;
                let mut arms = vec![(cond, body)];
                let mut else_ = None;
                while self.at(&Tok::Elif) {
                    self.bump();
                    let c = self.parse_expr()?;
                    let b = self.parse_suite()?;
                    arms.push((c, b));
                }
                if self.at(&Tok::Else) {
                    self.bump();
                    else_ = Some(self.parse_suite()?);
                }
                Ok(Stmt::If {
                    arms,
                    else_,
                    span: kw.span,
                })
            }
            Tok::While => {
                let kw = self.bump();
                let cond = self.parse_expr()?;
                let body = self.parse_suite()?;
                Ok(Stmt::While {
                    cond,
                    body,
                    span: kw.span,
                })
            }
            Tok::For => {
                let kw = self.bump();
                let (var, _) = self.ident()?;
                self.expect(&Tok::In, "'in'")?;
                let iter = self.parse_expr()?;
                let body = self.parse_suite()?;
                Ok(Stmt::For {
                    var,
                    iter,
                    body,
                    span: kw.span,
                })
            }
            Tok::Match => {
                let kw = self.bump();
                let scrutinee = self.parse_expr()?;
                self.expect(&Tok::Colon, "':'")?;
                self.expect(&Tok::Newline, "newline after ':'")?;
                self.expect(&Tok::Indent, "indented match arms")?;
                let mut arms = Vec::new();
                while !self.at(&Tok::Dedent) && !self.at(&Tok::Eof) {
                    let pat = self.parse_pattern()?;
                    self.expect(&Tok::Colon, "':' after match pattern")?;
                    let body = if self.at(&Tok::Newline) {
                        self.bump();
                        self.expect(&Tok::Indent, "indented arm body")?;
                        let mut stmts = Vec::new();
                        while !self.at(&Tok::Dedent) && !self.at(&Tok::Eof) {
                            stmts.push(self.parse_stmt()?);
                        }
                        self.expect(&Tok::Dedent, "end of arm body")?;
                        stmts
                    } else {
                        vec![self.parse_stmt()?]
                    };
                    arms.push((pat, body));
                }
                self.expect(&Tok::Dedent, "end of match")?;
                if arms.is_empty() {
                    return Err(Diag::coded(
                        self.file,
                        kw.span,
                        "E004",
                        "match statement has no arms",
                    ));
                }
                Ok(Stmt::Match {
                    scrutinee,
                    arms,
                    span: kw.span,
                })
            }
            Tok::Ident(_) if matches!(self.peek2().tok, Tok::Assign) => {
                let (name, s) = self.ident()?;
                self.expect(&Tok::Assign, "'='")?;
                let expr = self.parse_expr()?;
                self.expect_newline()?;
                Ok(Stmt::Assign {
                    name,
                    expr,
                    span: s,
                })
            }
            _ => {
                let e = self.parse_expr()?;
                self.expect_newline()?;
                Ok(Stmt::Expr { expr: e })
            }
        }
    }

    fn enter(&mut self, span: Span) -> Result<(), Diag> {
        self.expr_depth += 1;
        if self.expr_depth > MAX_EXPR_DEPTH {
            return Err(Diag::coded(
                self.file,
                span,
                "E001",
                "expression nesting too deep (possible denial-of-service input)",
            )
            .with_help("simplify deeply nested expressions"));
        }
        Ok(())
    }

    fn parse_expr(&mut self) -> Result<Expr, Diag> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, Diag> {
        let mut lhs = self.parse_and()?;
        while self.at(&Tok::Or) {
            let s = self.bump().span;
            let rhs = self.parse_and()?;
            lhs = Expr::BinOp {
                op: BinOp::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: s,
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, Diag> {
        let mut lhs = self.parse_not()?;
        while self.at(&Tok::And) {
            let s = self.bump().span;
            let rhs = self.parse_not()?;
            lhs = Expr::BinOp {
                op: BinOp::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: s,
            };
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Expr, Diag> {
        if self.at(&Tok::Not) {
            let s = self.bump().span;
            self.enter(s)?;
            let e = self.parse_not()?;
            self.expr_depth -= 1;
            Ok(Expr::Unary {
                op: UnOp::Not,
                expr: Box::new(e),
                span: s,
            })
        } else {
            self.parse_cmp()
        }
    }

    fn parse_cmp(&mut self) -> Result<Expr, Diag> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek().tok {
                Tok::EqEq => BinOp::Eq,
                Tok::NotEq => BinOp::Ne,
                Tok::Lt => BinOp::Lt,
                Tok::LtEq => BinOp::Le,
                Tok::Gt => BinOp::Gt,
                Tok::GtEq => BinOp::Ge,
                _ => break,
            };
            let s = self.bump().span;
            let rhs = self.parse_add()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: s,
            };
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Expr, Diag> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek().tok {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            let s = self.bump().span;
            let rhs = self.parse_mul()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: s,
            };
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, Diag> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek().tok {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Rem,
                _ => break,
            };
            let s = self.bump().span;
            let rhs = self.parse_unary()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: s,
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diag> {
        if self.at(&Tok::Minus) {
            let s = self.bump().span;
            self.enter(s)?;
            let e = self.parse_unary()?;
            self.expr_depth -= 1;
            Ok(Expr::Unary {
                op: UnOp::Neg,
                expr: Box::new(e),
                span: s,
            })
        } else {
            let mut e = self.parse_primary()?;
            loop {
                if self.at(&Tok::LBracket) {
                    let s = self.bump().span;
                    self.enter(s)?;
                    let idx = self.parse_expr()?;
                    self.expr_depth -= 1;
                    self.expect(&Tok::RBracket, "']'")?;
                    e = Expr::Index {
                        base: Box::new(e),
                        index: Box::new(idx),
                        span: s,
                    };
                } else if self.at(&Tok::Dot) {
                    let s = self.bump().span;
                    let (fname, _) = self.ident()?;
                    e = Expr::Field {
                        base: Box::new(e),
                        name: fname,
                        span: s,
                    };
                } else {
                    break;
                }
            }
            Ok(e)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, Diag> {
        let tok = self.peek().clone();
        match tok.tok.clone() {
            Tok::Int(v) => {
                self.bump();
                Ok(Expr::Int(v, tok.span))
            }
            Tok::Float(v) => {
                self.bump();
                Ok(Expr::Float(v, tok.span))
            }
            Tok::Str(s) => {
                self.bump();
                Ok(Expr::Str(s, tok.span))
            }
            Tok::True => {
                self.bump();
                Ok(Expr::Bool(true, tok.span))
            }
            Tok::False => {
                self.bump();
                Ok(Expr::Bool(false, tok.span))
            }
            Tok::LParen => {
                self.bump();
                self.enter(tok.span)?;
                let e = self.parse_expr()?;
                self.expr_depth -= 1;
                self.expect(&Tok::RParen, "')'")?;
                Ok(e)
            }
            Tok::LBracket => {
                self.bump();
                self.enter(tok.span)?;
                let mut elems = Vec::new();
                if !self.at(&Tok::RBracket) {
                    loop {
                        elems.push(self.parse_expr()?);
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                self.expr_depth -= 1;
                self.expect(&Tok::RBracket, "']'")?;
                Ok(Expr::ListLit(elems, tok.span))
            }
            Tok::Ident(name) => {
                self.bump();
                if self.at(&Tok::LParen) {
                    self.bump();
                    self.enter(tok.span)?;
                    let mut args = Vec::new();
                    if !self.at(&Tok::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.at(&Tok::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expr_depth -= 1;
                    self.expect(&Tok::RParen, "')'")?;
                    Ok(Expr::Call {
                        name,
                        args,
                        span: tok.span,
                    })
                } else {
                    Ok(Expr::Var(name, tok.span))
                }
            }
            _ => {
                let t = self.peek().clone();
                self.err(
                    &t,
                    &format!("expected expression, found {}", describe(&t.tok)),
                )
            }
        }
    }
}

fn describe(t: &Tok) -> String {
    match t {
        Tok::Int(v) => format!("integer '{}'", v),
        Tok::Float(v) => format!("float '{}'", v),
        Tok::Str(_) => "string literal".to_string(),
        Tok::Ident(n) => format!("identifier '{}'", n),
        Tok::Eof => "end of file".to_string(),
        Tok::Newline => "end of line".to_string(),
        Tok::Indent => "indented block".to_string(),
        Tok::Dedent => "end of block".to_string(),
        _ => format!("{:?}", t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{BinOp, Expr, Stmt, Type};

    fn parse_src(src: &str) -> Result<crate::ast::Program, Diag> {
        let toks = crate::lexer::lex("t.qd", src)?;
        parse("t.qd", &toks)
    }

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        let prog = parse_src("fn main():\n    print(2 + 3 * 4)\n").unwrap();
        let stmt = &prog.funcs[0].body[0];
        let Stmt::Expr { expr } = stmt else {
            panic!("expected expression statement")
        };
        let Expr::Call { args, .. } = expr else {
            panic!("expected print call, got {:?}", expr);
        };
        let Expr::BinOp {
            op: BinOp::Add,
            rhs,
            ..
        } = &args[0]
        else {
            panic!("expected top-level addition argument");
        };
        assert!(
            matches!(&**rhs, Expr::BinOp { op: BinOp::Mul, .. }),
            "expected right operand to be multiplication"
        );
    }

    #[test]
    fn function_signature_parses_params_and_return() {
        let prog = parse_src(
            "fn add(a: Int, b: Int) -> Int:\n    return a + b\n\nfn main():\n    print(add(1, 2))\n",
        )
        .unwrap();
        assert_eq!(prog.funcs.len(), 2);
        assert_eq!(prog.funcs[0].params.len(), 2);
        assert_eq!(prog.funcs[0].ret, Type::Int);
    }

    #[test]
    fn import_is_recorded_with_name() {
        let prog = parse_src("import util\n\nfn main():\n    print(1)\n").unwrap();
        assert_eq!(prog.imports.len(), 1);
        assert_eq!(prog.imports[0].0, "util");
    }

    #[test]
    fn missing_colon_is_e004() {
        let d = parse_src("fn main()\n    print(1)\n").unwrap_err();
        assert_eq!(d.code, "E004");
    }

    #[test]
    fn excessive_nesting_is_e001_not_crash() {
        let src = format!(
            "fn main():\n    print({}1{})\n",
            "(".repeat(500),
            ")".repeat(500)
        );
        let d = parse_src(&src).unwrap_err();
        assert_eq!(d.code, "E001");
    }
}
