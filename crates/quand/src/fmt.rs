use crate::ast::*;

/// Canonical source formatting. Idempotent: format(format(x)) == format(x)
/// for any parseable input, because output grammar is a subset the parser
/// reads back into an equivalent AST (match arms always use block form).
pub fn format_program(prog: &Program) -> String {
    let mut out = String::new();
    for (name, _) in &prog.imports {
        out.push_str(&format!("import {}\n", name));
    }
    if !prog.imports.is_empty() {
        out.push('\n');
    }
    for s in &prog.structs {
        out.push_str(&format!("struct {}:\n", s.name));
        for (n, t, _) in &s.fields {
            out.push_str(&format!("    {}: {}\n", n, type_str(t)));
        }
        out.push('\n');
    }
    for e in &prog.enums {
        out.push_str(&format!("enum {}:\n", e.name));
        for (n, p, _) in &e.variants {
            match p {
                Some(t) => out.push_str(&format!("    {}({})\n", n, type_str(t))),
                None => out.push_str(&format!("    {}\n", n)),
            }
        }
        out.push('\n');
    }
    for (i, f) in prog.funcs.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let params: Vec<String> = f
            .params
            .iter()
            .map(|(n, t, _)| format!("{}: {}", n, type_str(t)))
            .collect();
        match f.ret {
            Type::Unit => out.push_str(&format!("fn {}({}):\n", f.name, params.join(", "))),
            ref r => out.push_str(&format!(
                "fn {}({}) -> {}:\n",
                f.name,
                params.join(", "),
                type_str(r)
            )),
        }
        out.push_str(&block(&f.body, 1));
    }
    out
}

fn type_str(t: &Type) -> String {
    t.name()
}

fn block(stmts: &[Stmt], level: usize) -> String {
    let mut s = String::new();
    for stmt in stmts {
        s.push_str(&stmt_str(stmt, level));
    }
    s
}

fn indent(level: usize) -> String {
    "    ".repeat(level)
}

fn stmt_str(s: &Stmt, level: usize) -> String {
    let pad = indent(level);
    match s {
        Stmt::Let {
            name,
            mutable,
            ty,
            expr,
            ..
        } => {
            let kw = if *mutable { "mut" } else { "let" };
            match ty {
                Some(t) => format!(
                    "{}{} {}: {} = {}\n",
                    pad,
                    kw,
                    name,
                    type_str(t),
                    expr_str(expr, 0)
                ),
                None => format!("{}{} {} = {}\n", pad, kw, name, expr_str(expr, 0)),
            }
        }
        Stmt::Assign { name, expr, .. } => {
            format!("{}{} = {}\n", pad, name, expr_str(expr, 0))
        }
        Stmt::Return { expr, .. } => match expr {
            Some(e) => format!("{}return {}\n", pad, expr_str(e, 0)),
            None => format!("{}return\n", pad),
        },
        Stmt::Expr { expr } => format!("{}{}\n", pad, expr_str(expr, 0)),
        Stmt::If { arms, else_, .. } => {
            let mut out = String::new();
            for (i, (cond, body)) in arms.iter().enumerate() {
                let kw = if i == 0 { "if" } else { "elif" };
                out.push_str(&format!("{}{} {}:\n", pad, kw, expr_str(cond, 0)));
                out.push_str(&block(body, level + 1));
            }
            if let Some(body) = else_ {
                out.push_str(&format!("{}else:\n", pad));
                out.push_str(&block(body, level + 1));
            }
            out
        }
        Stmt::While { cond, body, .. } => {
            format!(
                "{}while {}:\n{}",
                pad,
                expr_str(cond, 0),
                block(body, level + 1)
            )
        }
        Stmt::For {
            var, iter, body, ..
        } => {
            format!(
                "{}for {} in {}:\n{}",
                pad,
                var,
                expr_str(iter, 0),
                block(body, level + 1)
            )
        }
        Stmt::Match {
            scrutinee, arms, ..
        } => {
            let mut out = format!("{}match {}:\n", pad, expr_str(scrutinee, 0));
            for (pat, body) in arms {
                out.push_str(&format!("{}{}:\n", indent(level + 1), pattern_str(pat)));
                out.push_str(&block(body, level + 2));
            }
            out
        }
    }
}

fn pattern_str(p: &Pattern) -> String {
    match p {
        Pattern::Wildcard(_) => "_".to_string(),
        Pattern::Variant { name, binding, .. } => match binding {
            Some(b) => format!("{}({})", name, b),
            None => name.clone(),
        },
    }
}

fn prec(op: BinOp) -> u8 {
    match op {
        BinOp::Or => 1,
        BinOp::And => 2,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 4,
        BinOp::Add | BinOp::Sub => 5,
        BinOp::Mul | BinOp::Div | BinOp::Rem => 6,
    }
}

fn expr_str(e: &Expr, ctx: u8) -> String {
    let (s, p): (String, u8) = match e {
        Expr::Int(v, _) => (v.to_string(), 9),
        Expr::Float(v, _) => {
            if v.fract() == 0.0 && v.is_finite() {
                (format!("{:.1}", v), 9)
            } else {
                (v.to_string(), 9)
            }
        }
        Expr::Bool(v, _) => (v.to_string(), 9),
        Expr::Str(v, _) => (quote(v), 9),
        Expr::Var(n, _) => (n.clone(), 9),
        Expr::ListLit(elems, _) => {
            let inner: Vec<String> = elems.iter().map(|x| expr_str(x, 0)).collect();
            (format!("[{}]", inner.join(", ")), 9)
        }
        Expr::Index { base, index, .. } => {
            (format!("{}[{}]", expr_str(base, 8), expr_str(index, 0)), 8)
        }
        Expr::Field { base, name, .. } => (format!("{}.{}", expr_str(base, 8), name), 8),
        Expr::Call { name, args, .. } => {
            let inner: Vec<String> = args.iter().map(|x| expr_str(x, 0)).collect();
            (format!("{}({})", name, inner.join(", ")), 8)
        }
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => (format!("-{}", expr_str(expr, 7)), 7),
        Expr::Unary {
            op: UnOp::Not,
            expr,
            ..
        } => (format!("not {}", expr_str(expr, 3)), 3),
        Expr::BinOp { op, lhs, rhs, .. } => {
            let p = prec(*op);
            (
                format!("{} {} {}", expr_str(lhs, p), op.sym(), expr_str(rhs, p + 1)),
                p,
            )
        }
    };
    if p < ctx {
        format!("({})", s)
    } else {
        s
    }
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
