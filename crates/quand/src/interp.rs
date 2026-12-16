use crate::ast::*;
use crate::diag::{Diag, Span};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const MAX_CALL_DEPTH: usize = 512;
const MAX_STEPS: u64 = 10_000_000;
pub const MAX_LIST_LEN: usize = 100_000;

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)] // Enum.type_name kept for diagnostics/future use
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    // Phase 04 hybrid model (step 1): shared-immutable heap data behind Rc.
    // Lists are immutable in Quand, so cloning a Value bumps the refcount
    // instead of copying elements. Semantics (value equality) unchanged.
    List(std::rc::Rc<Vec<Value>>),
    Struct {
        name: String,
        fields: Vec<(String, Value)>,
    },
    Enum {
        type_name: String,
        variant: String,
        payload: Option<Box<Value>>,
    },
    Unit,
}

#[derive(Debug, Clone, Default)]
pub struct Grants {
    pub read_roots: Vec<PathBuf>,
    pub write_roots: Vec<PathBuf>,
    pub time: bool,
    pub random: bool,
}

impl Value {
    fn display(&self) -> String {
        match self {
            Value::Int(v) => v.to_string(),
            Value::Float(v) => v.to_string(),
            Value::Bool(v) => v.to_string(),
            Value::Str(s) => s.clone(),
            Value::List(items) => {
                let inner: Vec<String> = items.iter().map(|v| v.display()).collect();
                format!("[{}]", inner.join(", "))
            }
            Value::Struct { name, fields } => {
                let inner: Vec<String> = fields
                    .iter()
                    .map(|(n, v)| format!("{}: {}", n, v.display()))
                    .collect();
                format!("{}({})", name, inner.join(", "))
            }
            Value::Enum {
                variant, payload, ..
            } => match payload {
                Some(v) => format!("{}({})", variant, v.display()),
                None => variant.clone(),
            },
            Value::Unit => String::new(),
        }
    }
    fn truthy(&self) -> bool {
        matches!(self, Value::Bool(true))
    }
}

enum Flow {
    Normal,
    Return(Value),
}

pub struct Interp<'a> {
    file: &'a str,
    funcs: HashMap<String, &'a Func>,
    scopes: Vec<HashMap<String, Value>>,
    depth: usize,
    steps: u64,
    structs: HashMap<String, Vec<String>>,
    variants: HashMap<String, String>,
    grants: Grants,
    base_dir: PathBuf,
    rng: u64,
    tmp_counter: u64,
}

fn enum_val(type_name: &str, variant: &str, payload: Option<Value>) -> Value {
    Value::Enum {
        type_name: type_name.to_string(),
        variant: variant.to_string(),
        payload: payload.map(Box::new),
    }
}

fn ok_val(v: Value) -> Value {
    enum_val("Result", "Ok", Some(v))
}

fn err_val(msg: &str) -> Value {
    enum_val("Result", "Err", Some(Value::Str(msg.to_string())))
}

pub fn make_interp<'a>(
    file: &'a str,
    prog: &'a Program,
    grants: Grants,
    base_dir: PathBuf,
) -> Interp<'a> {
    let mut funcs = HashMap::new();
    for f in &prog.funcs {
        funcs.insert(f.name.clone(), f);
    }
    let mut structs = HashMap::new();
    for s in &prog.structs {
        structs.insert(
            s.name.clone(),
            s.fields.iter().map(|(n, _, _)| n.clone()).collect(),
        );
    }
    let mut variants = HashMap::new();
    for e in &prog.enums {
        for (v, _, _) in &e.variants {
            variants.insert(v.clone(), e.name.clone());
        }
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545_F491_4F6C_DD1D)
        | 1;
    Interp {
        file,
        funcs,
        scopes: vec![HashMap::new()],
        depth: 0,
        steps: 0,
        structs,
        variants,
        grants,
        base_dir,
        rng: seed,
        tmp_counter: 0,
    }
}

pub fn run_test_functions(
    file: &str,
    prog: &Program,
    grants: Grants,
    base_dir: PathBuf,
    names: &[String],
) -> Vec<(String, bool, String)> {
    let mut out = Vec::new();
    for name in names {
        let mut it = make_interp(file, prog, grants.clone(), base_dir.clone());
        let span = prog
            .funcs
            .iter()
            .find(|f| &f.name == name)
            .map(|f| f.span)
            .unwrap_or(Span { line: 1, col: 1 });
        match it.call(name, Vec::new(), span) {
            Ok(_) => out.push((name.clone(), true, String::new())),
            Err(d) => out.push((name.clone(), false, d.msg)),
        }
    }
    out
}

pub fn run_program(
    file: &str,
    prog: &Program,
    grants: Grants,
    base_dir: PathBuf,
) -> Result<(), Diag> {
    let mut funcs = HashMap::new();
    for f in &prog.funcs {
        funcs.insert(f.name.clone(), f);
    }
    let main = match funcs.get("main") {
        Some(f) => *f,
        None => {
            return Err(Diag::new(
                file,
                Span { line: 1, col: 1 },
                "no 'fn main()' defined",
            ))
        }
    };
    if !main.params.is_empty() {
        return Err(Diag::new(file, main.span, "'main' must take no parameters"));
    }
    if main.ret != Type::Unit {
        return Err(Diag::new(
            file,
            main.span,
            "'main' must not declare a return type",
        ));
    }
    let mut it = make_interp(file, prog, grants, base_dir);
    it.call("main", Vec::new(), main.span)?;
    Ok(())
}

impl<'a> Interp<'a> {
    fn diag(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::new(self.file, span, msg)
    }

    fn diag_code(&self, span: Span, code: &'static str, msg: impl Into<String>) -> Diag {
        Diag::coded(self.file, span, code, msg)
    }

    fn float_result(&self, span: Span, v: f64) -> Result<Value, Diag> {
        if v.is_finite() {
            Ok(Value::Float(v))
        } else {
            Err(self.diag(
                span,
                "non-finite float result (NaN or infinity is not allowed)",
            ))
        }
    }

    fn step(&mut self, span: Span) -> Result<(), Diag> {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            return Err(self.diag(
                span,
                "execution step limit exceeded (possible infinite loop)",
            ));
        }
        Ok(())
    }

    fn lookup(&self, name: &str) -> Option<Value> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn call(&mut self, name: &str, args: Vec<Value>, span: Span) -> Result<Value, Diag> {
        if self.depth >= MAX_CALL_DEPTH {
            return Err(self.diag(
                span,
                format!(
                    "call depth limit ({}) exceeded (possible infinite recursion)",
                    MAX_CALL_DEPTH
                ),
            ));
        }
        let f = self.funcs.get(name).copied();
        let f = match f {
            Some(f) => f,
            None => {
                return Err(self.diag_code(span, "E002", format!("unknown function '{}'", name)))
            }
        };
        let saved = std::mem::take(&mut self.scopes);
        let mut scope = HashMap::new();
        for ((pname, _, _), v) in f.params.iter().zip(args) {
            scope.insert(pname.clone(), v);
        }
        self.scopes = vec![scope];
        self.depth += 1;
        let result = self.exec_block(&f.body);
        self.depth -= 1;
        self.scopes = saved;
        match result? {
            Flow::Return(v) => Ok(v),
            Flow::Normal => {
                if f.ret == Type::Unit {
                    Ok(Value::Unit)
                } else {
                    Err(self.diag(
                        span,
                        format!("function '{}' ended without returning a value", name),
                    ))
                }
            }
        }
    }

    fn exec_block(&mut self, block: &[Stmt]) -> Result<Flow, Diag> {
        for s in block {
            match self.exec_stmt(s)? {
                Flow::Normal => {}
                r => return Ok(r),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_scoped(&mut self, block: &[Stmt]) -> Result<Flow, Diag> {
        self.scopes.push(HashMap::new());
        let r = self.exec_block(block);
        self.scopes.pop();
        r
    }

    fn exec_stmt(&mut self, s: &Stmt) -> Result<Flow, Diag> {
        self.step(s.span())?;
        match s {
            Stmt::Let { name, expr, .. } => {
                let v = self.eval(expr)?;
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.clone(), v);
                }
                Ok(Flow::Normal)
            }
            Stmt::Assign { name, expr, span } => {
                let v = self.eval(expr)?;
                for scope in self.scopes.iter_mut().rev() {
                    if scope.contains_key(name) {
                        scope.insert(name.clone(), v);
                        return Ok(Flow::Normal);
                    }
                }
                Err(self.diag_code(*span, "E002", format!("unknown identifier '{}'", name)))
            }
            Stmt::Return { expr, .. } => {
                let v = match expr {
                    Some(e) => self.eval(e)?,
                    None => Value::Unit,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Expr { expr } => {
                let _ = self.eval(expr)?;
                Ok(Flow::Normal)
            }
            Stmt::If { arms, else_, .. } => {
                for (cond, body) in arms {
                    let cv = self.eval(cond)?;
                    if cv.truthy() {
                        return self.exec_scoped(body);
                    }
                }
                match else_ {
                    Some(b) => self.exec_scoped(b),
                    None => Ok(Flow::Normal),
                }
            }
            Stmt::For {
                var,
                iter,
                body,
                span,
            } => {
                let items = match self.eval(iter)? {
                    Value::List(items) => items,
                    _ => {
                        return Err(self.diag(*span, "for loop expects a List value"));
                    }
                };
                for item in items.iter() {
                    self.step(*span)?;
                    self.scopes.push({
                        let mut m = HashMap::new();
                        m.insert(var.clone(), item.clone());
                        m
                    });
                    let r = self.exec_block(body);
                    self.scopes.pop();
                    match r? {
                        Flow::Normal => {}
                        flow => return Ok(flow),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                let v = self.eval(scrutinee)?;
                let (variant, payload) = match &v {
                    Value::Enum {
                        variant, payload, ..
                    } => (variant.clone(), payload.as_ref().map(|p| (**p).clone())),
                    _ => {
                        return Err(self.diag(*span, "match expects an enum value"));
                    }
                };
                for (pat, body) in arms {
                    let hit = match pat {
                        Pattern::Wildcard(_) => Some(None),
                        Pattern::Variant { name, binding, .. } => {
                            if *name == variant {
                                Some(binding.clone())
                            } else {
                                None
                            }
                        }
                    };
                    // hit: Some(binding-name-or-None); distinguish no-match via sentinel below
                    let is_wildcard = matches!(pat, Pattern::Wildcard(_));
                    if is_wildcard
                        || matches!(pat, Pattern::Variant { name, .. } if *name == variant)
                    {
                        let _ = hit;
                        self.scopes.push(HashMap::new());
                        if let Pattern::Variant {
                            binding: Some(b), ..
                        } = pat
                        {
                            if let Some(scope) = self.scopes.last_mut() {
                                scope.insert(b.clone(), payload.clone().unwrap_or(Value::Unit));
                            }
                        }
                        let r = self.exec_block(body);
                        self.scopes.pop();
                        return r;
                    }
                }
                Err(self.diag(*span, "non-exhaustive match at runtime"))
            }
            Stmt::While { cond, body, span } => {
                loop {
                    self.step(*span)?;
                    let cv = self.eval(cond)?;
                    if !cv.truthy() {
                        break;
                    }
                    match self.exec_scoped(body)? {
                        Flow::Normal => {}
                        r => return Ok(r),
                    }
                }
                Ok(Flow::Normal)
            }
        }
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, Diag> {
        self.step(e.span())?;
        match e {
            Expr::Int(v, _) => Ok(Value::Int(*v)),
            Expr::Float(v, _) => Ok(Value::Float(*v)),
            Expr::Bool(v, _) => Ok(Value::Bool(*v)),
            Expr::Str(s, _) => Ok(Value::Str(s.clone())),
            Expr::Var(name, span) => match self.lookup(name) {
                Some(v) => Ok(v),
                None => {
                    if name == "None" {
                        Ok(enum_val("Option", "None", None))
                    } else if let Some(type_name) = self.variants.get(name).cloned() {
                        Ok(enum_val(&type_name, name, None))
                    } else {
                        Err(self.diag_code(*span, "E002", format!("unknown identifier '{}'", name)))
                    }
                }
            },
            Expr::ListLit(elems, span) => {
                if elems.len() > MAX_LIST_LEN {
                    return Err(self.diag(
                        *span,
                        format!("list literal exceeds maximum length ({})", MAX_LIST_LEN),
                    ));
                }
                let mut vals = Vec::with_capacity(elems.len());
                for el in elems {
                    vals.push(self.eval(el)?);
                }
                Ok(Value::List(std::rc::Rc::new(vals)))
            }
            Expr::Index { base, index, span } => {
                let b = self.eval(base)?;
                let items = match b {
                    Value::List(items) => items,
                    _ => return Err(self.diag(*span, "indexing expects a List value")),
                };
                let iv = self.eval(index)?;
                let i = match iv {
                    Value::Int(i) => i,
                    _ => return Err(self.diag(*span, "list index must be Int")),
                };
                if i < 0 || i as usize >= items.len() {
                    return Err(self.diag(
                        *span,
                        format!("index out of bounds: {} (list length {})", i, items.len()),
                    ));
                }
                Ok(items[i as usize].clone())
            }
            Expr::Call { name, args, span } => {
                if name == "len" {
                    let v = self.eval(&args[0])?;
                    return Ok(Value::Int(match &v {
                        Value::List(items) => items.len() as i64,
                        Value::Str(s) => s.chars().count() as i64,
                        _ => return Err(self.diag(*span, "len expects List[T] or String")),
                    }));
                }
                if let Some(v) = self.eval_builtin(name, args, *span)? {
                    return Ok(v);
                }
                if name == "print" {
                    let v = self.eval(&args[0])?;
                    println!("{}", v.display());
                    return Ok(Value::Unit);
                }
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval(a)?);
                }
                self.call(name, vals, *span)
            }
            Expr::Unary { op, expr, span } => {
                let v = self.eval(expr)?;
                match (op, v) {
                    (UnOp::Neg, Value::Int(x)) => x
                        .checked_neg()
                        .map(Value::Int)
                        .ok_or_else(|| self.diag(*span, "integer overflow")),
                    (UnOp::Neg, Value::Float(x)) => Ok(Value::Float(-x)),
                    (UnOp::Not, Value::Bool(x)) => Ok(Value::Bool(!x)),
                    _ => Err(self.diag(*span, "runtime type mismatch in unary operator")),
                }
            }
            Expr::Field { base, name, span } => {
                let b = self.eval(base)?;
                match b {
                    Value::Struct { fields, .. } => match fields.iter().find(|(n, _)| n == name) {
                        Some((_, v)) => Ok(v.clone()),
                        None => Err(self.diag(*span, format!("no field '{}'", name))),
                    },
                    _ => Err(self.diag(*span, "field access expects a struct value")),
                }
            }
            Expr::BinOp { op, lhs, rhs, span } => self.eval_binop(*op, lhs, rhs, *span),
        }
    }

    fn grant_resolve(&self, raw: &str, write: bool, span: Span) -> Result<PathBuf, String> {
        let _ = span;
        let roots = if write {
            &self.grants.write_roots
        } else {
            &self.grants.read_roots
        };
        let kind = if write { "write" } else { "read" };
        let p = Path::new(raw);
        let candidate = if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.base_dir.join(p)
        };
        let resolved: PathBuf = if write {
            let fname = candidate
                .file_name()
                .ok_or_else(|| format!("permission denied: '{}' is not a file path", raw))?;
            // Canonicalize the nearest existing ancestor, then re-join the
            // remaining components. Nonexistent parents under a granted root
            // are created by the write itself after the grant check passes.
            let mut ancestor = candidate.parent().map(|p| p.to_path_buf());
            let mut suffix: Vec<std::ffi::OsString> = vec![fname.to_os_string()];
            let canon_ancestor = loop {
                let a = ancestor.clone().ok_or_else(|| {
                    format!("permission denied: '{}' has no parent directory", raw)
                })?;
                match std::fs::canonicalize(&a) {
                    Ok(c) => break c,
                    Err(_) => {
                        if let Some(name) = a.file_name() {
                            suffix.push(name.to_os_string());
                        }
                        ancestor = a.parent().map(|p| p.to_path_buf());
                    }
                }
            };
            let mut out = canon_ancestor;
            suffix.reverse();
            for part in suffix {
                out.push(part);
            }
            out
        } else {
            std::fs::canonicalize(&candidate).map_err(|_| {
                format!(
                    "cannot read '{}': file does not exist or is not accessible",
                    raw
                )
            })?
        };
        if roots.iter().any(|r| resolved.starts_with(r)) {
            eprintln!("quand: permission granted ({}): {}", kind, raw);
            Ok(resolved)
        } else {
            eprintln!("quand: permission denied ({}): {}", kind, raw);
            Err(format!(
                "permission denied: no {} grant covering '{}'",
                kind, raw
            ))
        }
    }

    fn eval_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<Option<Value>, Diag> {
        let ev = |it: &mut Interp<'a>, e: &Expr| it.eval(e);
        match name {
            "Some" => {
                let v = ev(self, &args[0])?;
                Ok(Some(enum_val("Option", "Some", Some(v))))
            }
            "None" => Ok(Some(enum_val("Option", "None", None))),
            "Ok" => {
                let v = ev(self, &args[0])?;
                Ok(Some(ok_val(v)))
            }
            "Err" => {
                let v = ev(self, &args[0])?;
                Ok(Some(enum_val("Result", "Err", Some(v))))
            }
            "to_int" => {
                let s = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "to_int expects String")),
                };
                Ok(Some(match s.parse::<i64>() {
                    Ok(v) => ok_val(Value::Int(v)),
                    Err(_) => err_val("invalid integer"),
                }))
            }
            "to_float" => {
                let s = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "to_float expects String")),
                };
                Ok(Some(match s.parse::<f64>() {
                    Ok(v) if v.is_finite() => ok_val(Value::Float(v)),
                    _ => err_val("invalid float"),
                }))
            }
            "to_string" => {
                let v = ev(self, &args[0])?;
                match v {
                    Value::Int(_) | Value::Float(_) | Value::Bool(_) => {
                        Ok(Some(Value::Str(v.display())))
                    }
                    _ => Err(self.diag(span, "to_string expects Int, Float, or Bool")),
                }
            }
            "contains" | "starts_with" | "ends_with" => {
                let a = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "text builtin expects String arguments")),
                };
                let b = match ev(self, &args[1])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "text builtin expects String arguments")),
                };
                let r = match name {
                    "contains" => a.contains(&b),
                    "starts_with" => a.starts_with(&b),
                    _ => a.ends_with(&b),
                };
                Ok(Some(Value::Bool(r)))
            }
            "split_once" => {
                let a = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "split_once expects String arguments")),
                };
                let b = match ev(self, &args[1])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "split_once expects String arguments")),
                };
                if b.is_empty() {
                    return Ok(Some(err_val("split_once expects a non-empty separator")));
                }
                match a.split_once(&b) {
                    Some((l, r)) => Ok(Some(ok_val(Value::List(std::rc::Rc::new(vec![
                        Value::Str(l.to_string()),
                        Value::Str(r.to_string()),
                    ]))))),
                    None => Ok(Some(err_val("separator not found"))),
                }
            }
            "upper" | "lower" => {
                let a = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "text builtin expects String")),
                };
                Ok(Some(Value::Str(if name == "upper" {
                    a.to_uppercase()
                } else {
                    a.to_lowercase()
                })))
            }
            "abs" => {
                let v = ev(self, &args[0])?;
                match v {
                    Value::Int(x) => match x.checked_abs() {
                        Some(v) => Ok(Some(Value::Int(v))),
                        None => Err(self.diag(span, "integer overflow in 'abs'")),
                    },
                    Value::Float(x) => Ok(Some(self.float_result(span, x.abs())?)),
                    _ => Err(self.diag(span, "abs expects Int or Float")),
                }
            }
            "min" | "max" => {
                let a = ev(self, &args[0])?;
                let b = ev(self, &args[1])?;
                let ord = match (&a, &b) {
                    (Value::Int(x), Value::Int(y)) => x.cmp(y),
                    (Value::Float(x), Value::Float(y)) => {
                        x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    (Value::Str(x), Value::Str(y)) => x.cmp(y),
                    _ => {
                        return Err(
                            self.diag(span, "min/max expects matching Int, Float, or String")
                        )
                    }
                };
                let pick_a = if name == "min" {
                    ord != std::cmp::Ordering::Greater
                } else {
                    ord == std::cmp::Ordering::Greater
                };
                Ok(Some(if pick_a { a } else { b }))
            }
            "list_contains" => {
                let a = ev(self, &args[0])?;
                let b = ev(self, &args[1])?;
                match a {
                    Value::List(items) => Ok(Some(Value::Bool(items.contains(&b)))),
                    _ => Err(self.diag(span, "list_contains expects List[T]")),
                }
            }
            "assert" => {
                let c = ev(self, &args[0])?;
                let m = ev(self, &args[1])?;
                match (c, m) {
                    (Value::Bool(true), _) => Ok(Some(Value::Unit)),
                    (Value::Bool(false), Value::Str(s)) => {
                        Err(self.diag(span, format!("assertion failed: {}", s)))
                    }
                    _ => Err(self.diag(span, "assert expects (Bool, String)")),
                }
            }
            "fs_read" => {
                let p = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "fs_read expects String path")),
                };
                Ok(Some(match self.grant_resolve(&p, false, span) {
                    Err(e) => err_val(&e),
                    Ok(full) => {
                        let meta = std::fs::metadata(&full).ok();
                        if let Some(m) = meta {
                            if !m.is_file() {
                                return Ok(Some(err_val("permission denied: not a regular file")));
                            }
                            if m.len() > 1_048_576 {
                                return Ok(Some(err_val("file too large (maximum 1048576 bytes)")));
                            }
                        }
                        match std::fs::read_to_string(&full) {
                            Ok(s) => ok_val(Value::Str(s)),
                            Err(_) => err_val("cannot read file (not valid UTF-8 or unreadable)"),
                        }
                    }
                }))
            }
            "fs_write" => {
                let p = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "fs_write expects String path")),
                };
                let content = match ev(self, &args[1])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "fs_write expects String content")),
                };
                if content.len() > 1_048_576 {
                    return Ok(Some(err_val("content too large (maximum 1048576 bytes)")));
                }
                Ok(Some(match self.grant_resolve(&p, true, span) {
                    Err(e) => err_val(&e),
                    Ok(full) => {
                        self.tmp_counter += 1;
                        let parent = full.parent().unwrap_or_else(|| Path::new("."));
                        let _ = std::fs::create_dir_all(parent);
                        let tmp = parent.join(format!(
                            ".quand-tmp-{}-{}",
                            std::process::id(),
                            self.tmp_counter
                        ));
                        let write_res = std::fs::write(&tmp, &content).and_then(|_| {
                            if full.exists() {
                                std::fs::remove_file(&full)?;
                            }
                            std::fs::rename(&tmp, &full)
                        });
                        match write_res {
                            Ok(()) => ok_val(Value::Bool(true)),
                            Err(_) => {
                                let _ = std::fs::remove_file(&tmp);
                                err_val("cannot write file")
                            }
                        }
                    }
                }))
            }
            "time_now" => {
                if !self.grants.time {
                    eprintln!("quand: permission denied (time)");
                    return Ok(Some(err_val("permission denied: no time grant")));
                }
                eprintln!("quand: permission granted (time)");
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                Ok(Some(ok_val(Value::Int(secs))))
            }
            "random_int" => {
                if !self.grants.random {
                    eprintln!("quand: permission denied (random)");
                    return Ok(Some(err_val("permission denied: no random grant")));
                }
                let bound = match ev(self, &args[0])? {
                    Value::Int(x) => x,
                    _ => return Err(self.diag(span, "random_int expects Int bound")),
                };
                if bound <= 0 {
                    return Ok(Some(err_val("random_int expects a positive bound")));
                }
                // xorshift64*: deterministic-test RNG, NOT cryptographic (see spec).
                let mut x = self.rng;
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                self.rng = x;
                let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
                Ok(Some(ok_val(Value::Int((v % bound as u64) as i64))))
            }
            "pq_kem_keygen" => Ok(Some(match crate::pq::kem_keygen() {
                Ok(s) => ok_val(Value::Str(s)),
                Err(e) => err_val(&e),
            })),
            "pq_kem_encap" => {
                let pk_hex = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "pq_kem_encap expects String hex key")),
                };
                Ok(Some(match crate::pq::kem_encap(&pk_hex) {
                    Ok(s) => ok_val(Value::Str(s)),
                    Err(e) => err_val(&e),
                }))
            }
            "pq_kem_decap" => {
                let sk_hex = match ev(self, &args[0])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "pq_kem_decap expects String hex keys")),
                };
                let ct_hex = match ev(self, &args[1])? {
                    Value::Str(s) => s,
                    _ => return Err(self.diag(span, "pq_kem_decap expects String hex keys")),
                };
                Ok(Some(match crate::pq::kem_decap(&sk_hex, &ct_hex) {
                    Ok(s) => ok_val(Value::Str(s)),
                    Err(e) => err_val(&e),
                }))
            }
            _ => {
                if let Some(field_names) = self.structs.get(name).cloned() {
                    let mut fields = Vec::new();
                    for (i, fname) in field_names.iter().enumerate() {
                        let v = if i < args.len() {
                            ev(self, &args[i])?
                        } else {
                            return Err(
                                self.diag(span, format!("struct '{}' missing argument", name))
                            );
                        };
                        fields.push((fname.clone(), v));
                    }
                    return Ok(Some(Value::Struct {
                        name: name.to_string(),
                        fields,
                    }));
                }
                if let Some(type_name) = self.variants.get(name).cloned() {
                    let payload = if args.is_empty() {
                        None
                    } else {
                        Some(Box::new(ev(self, &args[0])?))
                    };
                    return Ok(Some(enum_val(&type_name, name, payload.map(|b| *b))));
                }
                Ok(None)
            }
        }
    }

    fn eval_binop(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, span: Span) -> Result<Value, Diag> {
        // Short-circuit boolean operators.
        if op == BinOp::And {
            let l = self.eval(lhs)?;
            if !l.truthy() {
                return Ok(Value::Bool(false));
            }
            let r = self.eval(rhs)?;
            return Ok(Value::Bool(r.truthy()));
        }
        if op == BinOp::Or {
            let l = self.eval(lhs)?;
            if l.truthy() {
                return Ok(Value::Bool(true));
            }
            let r = self.eval(rhs)?;
            return Ok(Value::Bool(r.truthy()));
        }
        let l = self.eval(lhs)?;
        let r = self.eval(rhs)?;
        match (op, &l, &r) {
            (BinOp::Add, Value::Int(a), Value::Int(b)) => a
                .checked_add(*b)
                .map(Value::Int)
                .ok_or_else(|| self.diag(span, "integer overflow in '+'")),
            (BinOp::Add, Value::Float(a), Value::Float(b)) => self.float_result(span, a + b),
            (BinOp::Add, Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
            (BinOp::Sub, Value::Int(a), Value::Int(b)) => a
                .checked_sub(*b)
                .map(Value::Int)
                .ok_or_else(|| self.diag(span, "integer overflow in '-'")),
            (BinOp::Sub, Value::Float(a), Value::Float(b)) => self.float_result(span, a - b),
            (BinOp::Mul, Value::Int(a), Value::Int(b)) => a
                .checked_mul(*b)
                .map(Value::Int)
                .ok_or_else(|| self.diag(span, "integer overflow in '*'")),
            (BinOp::Mul, Value::Float(a), Value::Float(b)) => self.float_result(span, a * b),
            (BinOp::Div, Value::Int(a), Value::Int(b)) => {
                if *b == 0 {
                    Err(self.diag(span, "division by zero"))
                } else {
                    a.checked_div(*b)
                        .map(Value::Int)
                        .ok_or_else(|| self.diag(span, "integer overflow in '/'"))
                }
            }
            (BinOp::Div, Value::Float(a), Value::Float(b)) => self.float_result(span, a / b),
            (BinOp::Rem, Value::Int(a), Value::Int(b)) => {
                if *b == 0 {
                    Err(self.diag(span, "division by zero in '%'"))
                } else {
                    a.checked_rem(*b)
                        .map(Value::Int)
                        .ok_or_else(|| self.diag(span, "integer overflow in '%'"))
                }
            }
            (BinOp::Eq, _, _) => Ok(Value::Bool(l == r)),
            (BinOp::Ne, _, _) => Ok(Value::Bool(l != r)),
            (BinOp::Lt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
            (BinOp::Lt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
            (BinOp::Lt, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a < b)),
            (BinOp::Le, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
            (BinOp::Le, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
            (BinOp::Le, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a <= b)),
            (BinOp::Gt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
            (BinOp::Gt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
            (BinOp::Gt, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a > b)),
            (BinOp::Ge, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
            (BinOp::Ge, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
            (BinOp::Ge, Value::Str(a), Value::Str(b)) => Ok(Value::Bool(a >= b)),
            _ => Err(self.diag(
                span,
                format!("runtime type mismatch for operator '{}'", op.sym()),
            )),
        }
    }
}
