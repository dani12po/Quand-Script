use crate::ast::*;
use crate::diag::{Diag, Span};
use std::collections::HashMap;

type VarInfo = (Type, bool); // (type, mutable)

pub struct Checker<'a> {
    file: &'a str,
    funcs: HashMap<String, (Vec<Type>, Type)>,
    scopes: Vec<HashMap<String, VarInfo>>,
    cur_ret: Type,
    structs: HashMap<String, Vec<(String, Type)>>,
    enums: HashMap<String, Vec<(String, Option<Type>)>>,
    variants: HashMap<String, (String, Option<Type>)>,
}

const RESERVED: &[&str] = &[
    "print",
    "len",
    "to_int",
    "to_float",
    "to_string",
    "contains",
    "starts_with",
    "ends_with",
    "upper",
    "lower",
    "split_once",
    "abs",
    "min",
    "max",
    "assert",
    "fs_read",
    "fs_write",
    "time_now",
    "random_int",
    "list_contains",
    "Some",
    "None",
    "Ok",
    "Err",
    "pq_kem_keygen",
    "pq_kem_encap",
    "pq_kem_decap",
];

fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

pub fn check(file: &str, prog: &Program) -> Result<(), Diag> {
    let mut c = Checker {
        file,
        funcs: HashMap::new(),
        scopes: Vec::new(),
        cur_ret: Type::Unit,
        structs: HashMap::new(),
        enums: HashMap::new(),
        variants: HashMap::new(),
    };
    for s in &prog.structs {
        if matches!(
            s.name.as_str(),
            "Bool" | "Int" | "Float" | "String" | "List" | "Option" | "Result" | "_"
        ) {
            return Err(c.diag(s.span, format!("'{}' is a reserved type name", s.name)));
        }
        if c.structs.contains_key(&s.name) || c.enums.contains_key(&s.name) {
            return Err(c.diag(s.span, format!("duplicate type '{}'", s.name)));
        }
        let mut seen = std::collections::HashSet::new();
        for (fname, _, fs) in &s.fields {
            if !seen.insert(fname.clone()) {
                return Err(c.diag(*fs, format!("duplicate field '{}'", fname)));
            }
        }
        c.structs.insert(
            s.name.clone(),
            s.fields
                .iter()
                .map(|(n, t, _)| (n.clone(), t.clone()))
                .collect(),
        );
    }
    for e in &prog.enums {
        if matches!(
            e.name.as_str(),
            "Bool" | "Int" | "Float" | "String" | "List" | "Option" | "Result" | "_"
        ) {
            return Err(c.diag(e.span, format!("'{}' is a reserved type name", e.name)));
        }
        if c.structs.contains_key(&e.name) || c.enums.contains_key(&e.name) {
            return Err(c.diag(e.span, format!("duplicate type '{}'", e.name)));
        }
        let mut vars = Vec::new();
        for (vname, payload, vs) in &e.variants {
            if matches!(vname.as_str(), "Some" | "None" | "Ok" | "Err") {
                return Err(c.diag(*vs, format!("variant name '{}' is reserved", vname)));
            }
            if c.variants.contains_key(vname) {
                return Err(c.diag(*vs, format!("duplicate variant '{}'", vname)));
            }
            c.variants
                .insert(vname.clone(), (e.name.clone(), payload.clone()));
            vars.push((vname.clone(), payload.clone()));
        }
        c.enums.insert(e.name.clone(), vars);
    }
    for s in &prog.structs {
        for (_, t, fs) in &s.fields {
            c.validate_type(t, *fs)?;
        }
    }
    for e in &prog.enums {
        for (_, p, vs) in &e.variants {
            if let Some(t) = p {
                c.validate_type(t, *vs)?;
            }
        }
    }
    for f in &prog.funcs {
        if is_reserved(&f.name)
            || c.structs.contains_key(&f.name)
            || c.enums.contains_key(&f.name)
            || c.variants.contains_key(&f.name)
        {
            return Err(c.diag(
                f.span,
                format!("'{}' is a reserved builtin and cannot be redefined", f.name),
            ));
        }
        if c.funcs.contains_key(&f.name) {
            return Err(c.diag(f.span, format!("duplicate function '{}'", f.name)));
        }
        let pt: Vec<Type> = f.params.iter().map(|p| p.1.clone()).collect();
        c.funcs.insert(f.name.clone(), (pt, f.ret.clone()));
    }
    for f in &prog.funcs {
        for (_, t, ps) in &f.params {
            c.validate_type(t, *ps)?;
        }
        c.validate_type(&f.ret, f.span)?;
        c.cur_ret = f.ret.clone();
        c.scopes.clear();
        let mut scope: HashMap<String, VarInfo> = HashMap::new();
        for (n, t, s) in &f.params {
            if scope.insert(n.clone(), (t.clone(), false)).is_some() {
                let n2 = n.clone();
                return Err(c.diag(*s, format!("duplicate parameter '{}'", n2)));
            }
        }
        c.scopes.push(scope);
        c.check_block(&f.body)?;
        c.scopes.pop();
        if f.ret != Type::Unit && !ends_with_return(&f.body) {
            return Err(c.diag(
                f.span,
                format!(
                    "function '{}' may finish without returning {}",
                    f.name,
                    f.ret.name()
                ),
            ));
        }
    }
    Ok(())
}

fn ends_with_return(block: &[Stmt]) -> bool {
    match block.last() {
        Some(Stmt::Return { .. }) => true,
        Some(Stmt::If {
            arms,
            else_: Some(e),
            ..
        }) => arms.iter().all(|(_, b)| ends_with_return(b)) && ends_with_return(e),
        Some(Stmt::Match { arms, .. }) => arms.iter().all(|(_, b)| ends_with_return(b)),
        _ => false,
    }
}

impl<'a> Checker<'a> {
    fn diag(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::new(self.file, span, msg)
    }

    fn diag_code(&self, span: Span, code: &'static str, msg: impl Into<String>) -> Diag {
        Diag::coded(self.file, span, code, msg)
    }

    fn validate_type(&self, t: &Type, span: Span) -> Result<(), Diag> {
        match t {
            Type::List(i) | Type::Option(i) => self.validate_type(i, span),
            Type::Result(a, b) => {
                self.validate_type(a, span)?;
                self.validate_type(b, span)
            }
            Type::Named(n) => {
                if self.structs.contains_key(n) || self.enums.contains_key(n) {
                    Ok(())
                } else {
                    Err(self.diag_code(span, "E002", format!("unknown type '{}'", n)))
                }
            }
            _ => Ok(()),
        }
    }

    fn arg_count(&self, name: &str, args: &[Expr], n: usize, span: Span) -> Result<(), Diag> {
        if args.len() == n {
            Ok(())
        } else {
            Err(self.diag(
                span,
                format!("'{}' expects {} argument(s), found {}", name, n, args.len()),
            ))
        }
    }

    /// Constructors and builtin calls that are not user functions.
    /// Returns Ok(None) when `name` is not one of them.
    fn check_ctor_or_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        hint: Option<Type>,
    ) -> Result<Option<Type>, Diag> {
        let str2str = |c: &mut Checker<'a>, a: &Expr| -> Result<Type, Diag> {
            let t = c.check_expr(a)?;
            c.expect_type(a.span(), Type::String, t)?;
            Ok(Type::String)
        };
        let result_s = || Type::Result(Box::new(Type::Int), Box::new(Type::String));
        match name {
            "Some" => {
                self.arg_count(name, args, 1, span)?;
                let ih = match &hint {
                    Some(Type::Option(i)) => Some((**i).clone()),
                    _ => None,
                };
                let t = self.check_expr_hint(&args[0], ih)?;
                Ok(Some(Type::Option(Box::new(t))))
            }
            "None" => {
                self.arg_count(name, args, 0, span)?;
                match hint {
                    Some(h @ Type::Option(_)) => Ok(Some(h)),
                    _ => Err(self.diag(span, "cannot infer type of None; annotate Option[T]")),
                }
            }
            "Ok" => {
                self.arg_count(name, args, 1, span)?;
                match hint {
                    Some(Type::Result(ok, err)) => {
                        let t = self.check_expr_hint(&args[0], Some((*ok).clone()))?;
                        self.expect_type(args[0].span(), (*ok).clone(), t)?;
                        Ok(Some(Type::Result(ok, err)))
                    }
                    _ => {
                        Err(self.diag(span, "cannot infer error type of Ok; annotate Result[T, E]"))
                    }
                }
            }
            "Err" => {
                self.arg_count(name, args, 1, span)?;
                match hint {
                    Some(Type::Result(ok, err)) => {
                        let t = self.check_expr_hint(&args[0], Some((*err).clone()))?;
                        self.expect_type(args[0].span(), (*err).clone(), t)?;
                        Ok(Some(Type::Result(ok, err)))
                    }
                    _ => Err(self.diag(span, "cannot infer ok type of Err; annotate Result[T, E]")),
                }
            }
            "to_int" => {
                self.arg_count(name, args, 1, span)?;
                let t = self.check_expr(&args[0])?;
                self.expect_type(args[0].span(), Type::String, t)?;
                Ok(Some(result_s()))
            }
            "to_float" => {
                self.arg_count(name, args, 1, span)?;
                let t = self.check_expr(&args[0])?;
                self.expect_type(args[0].span(), Type::String, t)?;
                Ok(Some(Type::Result(
                    Box::new(Type::Float),
                    Box::new(Type::String),
                )))
            }
            "to_string" => {
                self.arg_count(name, args, 1, span)?;
                let t = self.check_expr(&args[0])?;
                match t {
                    Type::Int | Type::Float | Type::Bool => Ok(Some(Type::String)),
                    other => Err(self.diag(
                        args[0].span(),
                        format!(
                            "to_string expects Int, Float, or Bool, found {}",
                            other.name()
                        ),
                    )),
                }
            }
            "contains" | "starts_with" | "ends_with" => {
                self.arg_count(name, args, 2, span)?;
                let _ = str2str(self, &args[0])?;
                let _ = str2str(self, &args[1])?;
                Ok(Some(Type::Bool))
            }
            "split_once" => {
                self.arg_count(name, args, 2, span)?;
                let _ = str2str(self, &args[0])?;
                let _ = str2str(self, &args[1])?;
                Ok(Some(Type::Result(
                    Box::new(Type::List(Box::new(Type::String))),
                    Box::new(Type::String),
                )))
            }
            "upper" | "lower" => {
                self.arg_count(name, args, 1, span)?;
                let _ = str2str(self, &args[0])?;
                Ok(Some(Type::String))
            }
            "abs" => {
                self.arg_count(name, args, 1, span)?;
                let t = self.check_expr(&args[0])?;
                match t {
                    Type::Int | Type::Float => Ok(Some(t)),
                    other => Err(self.diag(
                        args[0].span(),
                        format!("abs expects Int or Float, found {}", other.name()),
                    )),
                }
            }
            "min" | "max" => {
                self.arg_count(name, args, 2, span)?;
                let lt = self.check_expr(&args[0])?;
                let rt = self.check_expr_hint(&args[1], Some(lt.clone()))?;
                if lt == rt && matches!(lt, Type::Int | Type::Float | Type::String) {
                    Ok(Some(lt))
                } else {
                    Err(self.diag(
                        span,
                        format!(
                            "'{}' requires same Int/Float/String types, found {} and {}",
                            name,
                            lt.name(),
                            rt.name()
                        ),
                    ))
                }
            }
            "list_contains" => {
                self.arg_count(name, args, 2, span)?;
                let bt = self.check_expr(&args[0])?;
                let inner = match bt {
                    Type::List(i) => *i,
                    other => {
                        return Err(self.diag(
                            args[0].span(),
                            format!("list_contains expects List[T], found {}", other.name()),
                        ))
                    }
                };
                let et = self.check_expr_hint(&args[1], Some(inner.clone()))?;
                self.expect_type(args[1].span(), inner, et)?;
                Ok(Some(Type::Bool))
            }
            "assert" => {
                self.arg_count(name, args, 2, span)?;
                let ct = self.check_expr(&args[0])?;
                self.expect_type(args[0].span(), Type::Bool, ct)?;
                let mt = self.check_expr(&args[1])?;
                self.expect_type(args[1].span(), Type::String, mt)?;
                Ok(Some(Type::Unit))
            }
            "fs_read" => {
                self.arg_count(name, args, 1, span)?;
                let _ = str2str(self, &args[0])?;
                Ok(Some(Type::Result(
                    Box::new(Type::String),
                    Box::new(Type::String),
                )))
            }
            "fs_write" => {
                self.arg_count(name, args, 2, span)?;
                let _ = str2str(self, &args[0])?;
                let _ = str2str(self, &args[1])?;
                Ok(Some(Type::Result(
                    Box::new(Type::Bool),
                    Box::new(Type::String),
                )))
            }
            "time_now" => {
                self.arg_count(name, args, 0, span)?;
                Ok(Some(result_s()))
            }
            "random_int" => {
                self.arg_count(name, args, 1, span)?;
                let t = self.check_expr(&args[0])?;
                self.expect_type(args[0].span(), Type::Int, t)?;
                Ok(Some(result_s()))
            }
            "pq_kem_keygen" => {
                self.arg_count(name, args, 0, span)?;
                Ok(Some(Type::Result(
                    Box::new(Type::String),
                    Box::new(Type::String),
                )))
            }
            "pq_kem_encap" => {
                self.arg_count(name, args, 1, span)?;
                let _ = str2str(self, &args[0])?;
                Ok(Some(Type::Result(
                    Box::new(Type::String),
                    Box::new(Type::String),
                )))
            }
            "pq_kem_decap" => {
                self.arg_count(name, args, 2, span)?;
                let _ = str2str(self, &args[0])?;
                let _ = str2str(self, &args[1])?;
                Ok(Some(Type::Result(
                    Box::new(Type::String),
                    Box::new(Type::String),
                )))
            }
            _ => {
                if let Some(fields) = self.structs.get(name).cloned() {
                    if args.len() != fields.len() {
                        return Err(self.diag(
                            span,
                            format!(
                                "struct '{}' expects {} argument(s), found {}",
                                name,
                                fields.len(),
                                args.len()
                            ),
                        ));
                    }
                    for (a, (_, ft)) in args.iter().zip(fields.iter()) {
                        let at = self.check_expr_hint(a, Some(ft.clone()))?;
                        self.expect_type(a.span(), ft.clone(), at)?;
                    }
                    return Ok(Some(Type::Named(name.to_string())));
                }
                if let Some((enum_name, payload)) = self.variants.get(name).cloned() {
                    match (&payload, args.len()) {
                        (None, 0) => Ok(Some(Type::Named(enum_name))),
                        (Some(pt), 1) => {
                            let at = self.check_expr_hint(&args[0], Some(pt.clone()))?;
                            self.expect_type(args[0].span(), pt.clone(), at)?;
                            Ok(Some(Type::Named(enum_name)))
                        }
                        (Some(_), _) => Err(self.diag(
                            span,
                            format!(
                                "variant '{}' expects 1 argument, found {}",
                                name,
                                args.len()
                            ),
                        )),
                        (None, _) => Err(self.diag(
                            span,
                            format!(
                                "variant '{}' takes no arguments, found {}",
                                name,
                                args.len()
                            ),
                        )),
                    }
                } else {
                    Ok(None)
                }
            }
        }
    }

    fn lookup(&self, name: &str) -> Option<VarInfo> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn check_block(&mut self, block: &[Stmt]) -> Result<(), Diag> {
        let mut returned = false;
        for s in block {
            if returned {
                return Err(self
                    .diag_code(s.span(), "E004", "unreachable code after return")
                    .with_help("remove the unreachable statement"));
            }
            if matches!(s, Stmt::Return { .. }) {
                returned = true;
            }
            self.check_stmt(s)?;
        }
        Ok(())
    }

    fn check_scoped(&mut self, block: &[Stmt]) -> Result<(), Diag> {
        self.scopes.push(HashMap::new());
        let r = self.check_block(block);
        self.scopes.pop();
        r
    }

    fn expect_type(&self, span: Span, expected: Type, found: Type) -> Result<(), Diag> {
        if expected == found {
            Ok(())
        } else {
            Err(self.diag(
                span,
                format!(
                    "type mismatch: expected {}, found {}",
                    expected.name(),
                    found.name()
                ),
            ))
        }
    }

    fn check_stmt(&mut self, s: &Stmt) -> Result<(), Diag> {
        match s {
            Stmt::Let {
                name,
                mutable,
                ty,
                expr,
                span,
            } => {
                let et = self.check_expr_hint(expr, ty.clone())?;
                let vt = match ty {
                    Some(a) => {
                        self.expect_type(expr.span(), a.clone(), et)?;
                        a.clone()
                    }
                    None => et,
                };
                if vt == Type::Unit {
                    return Err(self.diag(*span, format!("cannot bind Unit value to '{}'", name)));
                }
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.clone(), (vt, *mutable));
                }
                Ok(())
            }
            Stmt::Assign { name, expr, span } => {
                let (vt, mutable) = match self.lookup(name) {
                    Some(v) => v,
                    None => {
                        let s2 = *span;
                        return Err(self.diag_code(
                            s2,
                            "E002",
                            format!("unknown identifier '{}'", name),
                        ));
                    }
                };
                if !mutable {
                    return Err(self.diag(
                        *span,
                        format!(
                            "cannot assign to immutable variable '{}' (declare it with 'mut')",
                            name
                        ),
                    ));
                }
                let et = self.check_expr_hint(expr, Some(vt.clone()))?;
                self.expect_type(expr.span(), vt, et)
            }
            Stmt::Return { expr, span } => match (self.cur_ret.clone(), expr) {
                (Type::Unit, None) => Ok(()),
                (Type::Unit, Some(e)) => {
                    let _ = self.check_expr(e)?;
                    Err(self.diag(
                        *span,
                        "function declared no return type but returns a value",
                    ))
                }
                (_, None) => Err(self.diag(
                    *span,
                    format!(
                        "expected return value of type {}, found none",
                        self.cur_ret.name()
                    ),
                )),
                (rt, Some(e)) => {
                    let et = self.check_expr_hint(e, Some(rt.clone()))?;
                    self.expect_type(e.span(), rt, et)
                }
            },
            Stmt::Expr { expr } => {
                let _ = self.check_expr(expr)?;
                Ok(())
            }
            Stmt::If { arms, else_, .. } => {
                for (cond, body) in arms {
                    let ct = self.check_expr(cond)?;
                    self.expect_type(cond.span(), Type::Bool, ct)?;
                    self.check_scoped(body)?;
                }
                if let Some(b) = else_ {
                    self.check_scoped(b)?;
                }
                Ok(())
            }
            Stmt::While { cond, body, .. } => {
                let ct = self.check_expr(cond)?;
                self.expect_type(cond.span(), Type::Bool, ct)?;
                self.check_scoped(body)
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                let st = self.check_expr(scrutinee)?;
                let variants: Vec<(String, Option<Type>)> = match &st {
                    Type::Named(n) => match self.enums.get(n) {
                        Some(v) => v.clone(),
                        None => {
                            return Err(self.diag(
                                scrutinee.span(),
                                format!("match expects an enum type, found {}", st.name()),
                            ))
                        }
                    },
                    Type::Option(i) => {
                        vec![
                            ("Some".to_string(), Some((**i).clone())),
                            ("None".to_string(), None),
                        ]
                    }
                    Type::Result(ok, err) => {
                        vec![
                            ("Ok".to_string(), Some((**ok).clone())),
                            ("Err".to_string(), Some((**err).clone())),
                        ]
                    }
                    other => {
                        return Err(self.diag(
                            scrutinee.span(),
                            format!(
                                "match expects enum, Option, or Result, found {}",
                                other.name()
                            ),
                        ))
                    }
                };
                let mut covered: Vec<String> = Vec::new();
                let mut wildcard = false;
                for (pat, body) in arms {
                    self.scopes.push(HashMap::new());
                    if let Pattern::Variant {
                        name,
                        binding,
                        span: ps,
                    } = pat
                    {
                        let payload = match variants.iter().find(|(n, _)| n == name) {
                            Some((_, p)) => p.clone(),
                            None => {
                                self.scopes.pop();
                                return Err(self.diag(
                                    *ps,
                                    format!("unknown variant '{}' for {}", name, st.name()),
                                ));
                            }
                        };
                        if covered.contains(name) {
                            self.scopes.pop();
                            return Err(
                                self.diag(*ps, format!("duplicate match arm for '{}'", name))
                            );
                        }
                        covered.push(name.clone());
                        match (&payload, binding) {
                            (Some(pt), Some(b)) => {
                                if let Some(scope) = self.scopes.last_mut() {
                                    scope.insert(b.clone(), (pt.clone(), false));
                                }
                            }
                            (Some(_), None) => {
                                self.scopes.pop();
                                return Err(self.diag(
                                    *ps,
                                    format!(
                                        "variant '{}' has a payload; bind it as {}(v)",
                                        name, name
                                    ),
                                ));
                            }
                            (None, Some(_)) => {
                                self.scopes.pop();
                                return Err(self.diag(
                                    *ps,
                                    format!("variant '{}' has no payload to bind", name),
                                ));
                            }
                            (None, None) => {}
                        }
                    } else {
                        if wildcard {
                            self.scopes.pop();
                            return Err(self.diag(pat.span(), "duplicate wildcard match arm"));
                        }
                        wildcard = true;
                    }
                    let r = self.check_block(body);
                    self.scopes.pop();
                    r?;
                }
                if !wildcard {
                    let missing: Vec<String> = variants
                        .iter()
                        .map(|(n, _)| n.clone())
                        .filter(|n| !covered.contains(n))
                        .collect();
                    if !missing.is_empty() {
                        return Err(self.diag(
                            *span,
                            format!(
                                "non-exhaustive match: missing variant(s) {}",
                                missing.join(", ")
                            ),
                        ));
                    }
                }
                Ok(())
            }
            Stmt::For {
                var,
                iter,
                body,
                span,
            } => {
                let it = self.check_expr(iter)?;
                let elem = match it {
                    Type::List(inner) => *inner,
                    other => {
                        return Err(self.diag(
                            iter.span(),
                            format!("for loop expects List[T], found {}", other.name()),
                        ))
                    }
                };
                let _ = span;
                self.scopes.push({
                    let mut m = HashMap::new();
                    m.insert(var.clone(), (elem, false));
                    m
                });
                let r = self.check_block(body);
                self.scopes.pop();
                r
            }
        }
    }

    fn check_expr(&mut self, e: &Expr) -> Result<Type, Diag> {
        self.check_expr_hint(e, None)
    }

    fn check_expr_hint(&mut self, e: &Expr, hint: Option<Type>) -> Result<Type, Diag> {
        match e {
            Expr::Int(_, _) => Ok(Type::Int),
            Expr::Float(_, _) => Ok(Type::Float),
            Expr::Bool(_, _) => Ok(Type::Bool),
            Expr::Str(_, _) => Ok(Type::String),
            Expr::Var(name, span) => match self.lookup(name) {
                Some((t, _)) => Ok(t),
                None => {
                    if name == "None" {
                        match hint.clone() {
                            Some(h @ Type::Option(_)) => Ok(h),
                            _ => {
                                Err(self
                                    .diag(*span, "cannot infer type of None; annotate Option[T]"))
                            }
                        }
                    } else if let Some((enum_name, payload)) = self.variants.get(name).cloned() {
                        match payload {
                            None => Ok(Type::Named(enum_name)),
                            Some(_) => Err(self.diag(
                                *span,
                                format!(
                                    "variant '{}' expects a payload; write {}(value)",
                                    name, name
                                ),
                            )),
                        }
                    } else {
                        Err(self.diag_code(*span, "E002", format!("unknown identifier '{}'", name)))
                    }
                }
            },
            Expr::Field { base, name, span } => {
                let bt = self.check_expr(base)?;
                match bt {
                    Type::Named(n) => {
                        let fields = match self.structs.get(&n) {
                            Some(f) => f.clone(),
                            None => {
                                return Err(self.diag(
                                    base.span(),
                                    format!(
                                        "field access expects a struct, found {}",
                                        Type::Named(n).name()
                                    ),
                                ))
                            }
                        };
                        match fields.iter().find(|(fn_, _)| fn_ == name) {
                            Some((_, ft)) => Ok(ft.clone()),
                            None => {
                                Err(self
                                    .diag(*span, format!("struct '{}' has no field '{}'", n, name)))
                            }
                        }
                    }
                    other => Err(self.diag(
                        base.span(),
                        format!("field access expects a struct, found {}", other.name()),
                    )),
                }
            }
            Expr::ListLit(elems, span) => {
                let elem_hint = match &hint {
                    Some(Type::List(inner)) => Some((**inner).clone()),
                    _ => None,
                };
                if elems.is_empty() {
                    return match elem_hint {
                        Some(t) => Ok(Type::List(Box::new(t))),
                        None => Err(self.diag(
                            *span,
                            "cannot infer element type of empty list; add a type annotation such as List[Int]",
                        )),
                    };
                }
                let mut elem_ty: Option<Type> = None;
                for el in elems {
                    let et = self.check_expr_hint(el, elem_hint.clone())?;
                    match &elem_ty {
                        None => elem_ty = Some(et),
                        Some(prev) => {
                            self.expect_type(el.span(), prev.clone(), et)?;
                        }
                    }
                }
                Ok(Type::List(Box::new(elem_ty.unwrap())))
            }
            Expr::Index { base, index, span } => {
                let bt = self.check_expr(base)?;
                let inner = match bt {
                    Type::List(inner) => *inner,
                    other => {
                        return Err(self.diag(
                            base.span(),
                            format!("indexing expects List[T], found {}", other.name()),
                        ))
                    }
                };
                let it = self.check_expr(index)?;
                self.expect_type(index.span(), Type::Int, it)?;
                let _ = span;
                Ok(inner)
            }
            Expr::Call { name, args, span } => {
                if name == "len" {
                    if args.len() != 1 {
                        return Err(self.diag(*span, "len expects exactly 1 argument"));
                    }
                    let at = self.check_expr(&args[0])?;
                    return match at {
                        Type::List(_) | Type::String => Ok(Type::Int),
                        other => Err(self.diag(
                            args[0].span(),
                            format!("len expects List[T] or String, found {}", other.name()),
                        )),
                    };
                }
                if name == "print" {
                    if args.len() != 1 {
                        return Err(self.diag(*span, "print expects exactly 1 argument"));
                    }
                    let at = self.check_expr(&args[0])?;
                    if at == Type::Unit {
                        return Err(self.diag(args[0].span(), "print cannot print a Unit value"));
                    }
                    return Ok(Type::Unit);
                }
                if let Some(t) = self.check_ctor_or_builtin(name, args, *span, hint.clone())? {
                    return Ok(t);
                }
                let (params, ret) = match self.funcs.get(name).cloned() {
                    Some(v) => v,
                    None => {
                        return Err(self.diag_code(
                            *span,
                            "E002",
                            format!("unknown function '{}'", name),
                        ))
                    }
                };
                if params.len() != args.len() {
                    return Err(self.diag(
                        *span,
                        format!(
                            "function '{}' expects {} argument(s), found {}",
                            name,
                            params.len(),
                            args.len()
                        ),
                    ));
                }
                for (a, pt) in args.iter().zip(params.iter()) {
                    let at = self.check_expr_hint(a, Some(pt.clone()))?;
                    self.expect_type(a.span(), pt.clone(), at)?;
                }
                Ok(ret)
            }
            Expr::Unary { op, expr, span } => {
                let t = self.check_expr(expr)?;
                match op {
                    UnOp::Neg => match t {
                        Type::Int | Type::Float => Ok(t),
                        _ => Err(self.diag(
                            *span,
                            format!("unary '-' expects Int or Float, found {}", t.name()),
                        )),
                    },
                    UnOp::Not => {
                        if t == Type::Bool {
                            Ok(Type::Bool)
                        } else {
                            Err(self.diag(*span, format!("'not' expects Bool, found {}", t.name())))
                        }
                    }
                }
            }
            Expr::BinOp { op, lhs, rhs, span } => {
                let lt = self.check_expr(lhs)?;
                let rt = self.check_expr(rhs)?;
                let s = *span;
                match op {
                    BinOp::Add => {
                        if lt == rt && matches!(lt, Type::Int | Type::Float | Type::String) {
                            Ok(lt)
                        } else {
                            Err(self.diag(s, format!("operator '+' requires same operand types (Int, Float, or String), found {} and {}", lt.name(), rt.name())))
                        }
                    }
                    BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        if lt == rt && matches!(lt, Type::Int | Type::Float) {
                            Ok(lt)
                        } else {
                            Err(self.diag(s, format!("operator '{}' requires same numeric operand types, found {} and {}", op.sym(), lt.name(), rt.name())))
                        }
                    }
                    BinOp::Rem => {
                        if lt == Type::Int && rt == Type::Int {
                            Ok(Type::Int)
                        } else {
                            Err(self.diag(
                                s,
                                format!(
                                    "operator '%' requires Int operands, found {} and {}",
                                    lt.name(),
                                    rt.name()
                                ),
                            ))
                        }
                    }
                    BinOp::Eq | BinOp::Ne => {
                        if lt == rt && lt != Type::Unit {
                            Ok(Type::Bool)
                        } else {
                            Err(self.diag(
                                s,
                                format!(
                                    "operator '{}' requires same operand types, found {} and {}",
                                    op.sym(),
                                    lt.name(),
                                    rt.name()
                                ),
                            ))
                        }
                    }
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        if lt == rt && matches!(lt, Type::Int | Type::Float | Type::String) {
                            Ok(Type::Bool)
                        } else {
                            Err(self.diag(s, format!("operator '{}' requires same comparable operand types (Int, Float, String), found {} and {}", op.sym(), lt.name(), rt.name())))
                        }
                    }
                    BinOp::And | BinOp::Or => {
                        if lt == Type::Bool && rt == Type::Bool {
                            Ok(Type::Bool)
                        } else {
                            Err(self.diag(
                                s,
                                format!(
                                    "operator '{}' requires Bool operands, found {} and {}",
                                    op.sym(),
                                    lt.name(),
                                    rt.name()
                                ),
                            ))
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_src(src: &str) -> Result<(), Diag> {
        let toks = crate::lexer::lex("t.qd", src)?;
        let prog = crate::parser::parse("t.qd", &toks)?;
        check("t.qd", &prog)
    }

    #[test]
    fn valid_program_checks() {
        assert!(check_src("fn main():\n    let x: Int = 1\n    print(x)\n").is_ok());
    }

    #[test]
    fn type_mismatch_is_e003() {
        let d = check_src("fn main():\n    let x: String = 42\n").unwrap_err();
        assert_eq!(d.code, "E003", "msg: {}", d.msg);
    }

    #[test]
    fn unknown_identifier_is_e002() {
        let d = check_src("fn main():\n    print(nope)\n").unwrap_err();
        assert_eq!(d.code, "E002", "msg: {}", d.msg);
    }

    #[test]
    fn unknown_function_is_e002() {
        let d = check_src("fn main():\n    nope_fn(1)\n").unwrap_err();
        assert_eq!(d.code, "E002", "msg: {}", d.msg);
    }

    #[test]
    fn immutable_assignment_is_e008() {
        let d = check_src("fn main():\n    let x: Int = 1\n    x = 2\n").unwrap_err();
        assert_eq!(d.code, "E008", "msg: {}", d.msg);
    }

    #[test]
    fn inner_shadowing_is_allowed() {
        let src = "fn main():\n    let x: Int = 1\n    if true:\n        let x: Int = 2\n        print(x)\n    print(x)\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn unreachable_after_return_is_rejected() {
        let src = "fn f() -> Int:\n    return 1\n    print(2)\n\nfn main():\n    print(f())\n";
        let d = check_src(src).unwrap_err();
        assert_eq!(d.code, "E004", "msg: {}", d.msg);
        assert!(d.msg.contains("unreachable"), "msg: {}", d.msg);
        assert!(d.help.is_some());
    }

    #[test]
    fn return_as_last_statement_is_allowed() {
        let src = "fn f() -> Int:\n    return 1\n\nfn main():\n    print(f())\n";
        assert!(check_src(src).is_ok());
    }
}
