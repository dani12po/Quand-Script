//! AST -> shared IR lowering for the native v1 subset (Int/Bool).
//! Anything outside the subset is a hard error here, never a silent fallback.

use crate::ast::*;
use crate::ir::*;
use std::collections::HashMap;

type Scope = HashMap<String, (u32, IrType, bool)>;

struct FuncLowerer<'a> {
    funcs: HashMap<String, &'a Func>,
    locals: Vec<(String, IrType)>,
    scopes: Vec<Scope>,
    blocks: Vec<IrBlock>,
    cur: u32,
    ret_ty: IrType,
}

fn ir_type(t: &Type, span: crate::diag::Span) -> Result<IrType, String> {
    match t {
        Type::Int => Ok(IrType::Int),
        Type::Bool => Ok(IrType::Bool),
        Type::Unit => Ok(IrType::Unit),
        other => Err(format!(
            "unsupported in native backend v1: type {} at {}:{} (supported: Int, Bool)",
            other.name(),
            span.line,
            span.col
        )),
    }
}

pub fn lower_program(prog: &Program) -> Result<IrModule, String> {
    if let Some(s) = prog.structs.first() {
        return Err(format!(
            "unsupported in native backend v1: struct '{}' at {}:{}",
            s.name, s.span.line, s.span.col
        ));
    }
    if let Some(e) = prog.enums.first() {
        return Err(format!(
            "unsupported in native backend v1: enum '{}' at {}:{}",
            e.name, e.span.line, e.span.col
        ));
    }
    let mut map: HashMap<String, &Func> = HashMap::new();
    for f in &prog.funcs {
        map.insert(f.name.clone(), f);
    }
    let mut funcs = Vec::new();
    for f in &prog.funcs {
        funcs.push(lower_func(f, &map)?);
    }
    Ok(IrModule { funcs })
}

fn lower_func(f: &Func, funcs: &HashMap<String, &Func>) -> Result<IrFunc, String> {
    let ret_ty = ir_type(&f.ret, f.span)?;
    let mut lw = FuncLowerer {
        funcs: funcs.clone(),
        locals: Vec::new(),
        scopes: vec![HashMap::new()],
        blocks: Vec::new(),
        cur: 0,
        ret_ty,
    };
    for (pname, pty, pspan) in &f.params {
        let t = ir_type(pty, *pspan)?;
        if t == IrType::Unit {
            return Err(format!(
                "unsupported: Unit parameter '{}' at {}:{}",
                pname, pspan.line, pspan.col
            ));
        }
        let idx = lw.alloc(pname.clone(), t, false);
        lw.scopes[0].insert(pname.clone(), (idx, t, false));
    }
    lw.new_block();
    lw.lower_block(&f.body)?;
    // Finalize: any unterminated block gets a terminator. The checker has
    // already proven typed functions return on all reachable paths, so a
    // non-Unit fallthrough here is only reachable-join/unreachable padding
    // (e.g. the join after an if whose arms all return); give it a dummy
    // constant return to keep the IR well-formed.
    let unterminated: Vec<u32> = lw
        .blocks
        .iter()
        .filter(|b| b.term.is_none())
        .map(|b| b.id)
        .collect();
    for id in unterminated {
        lw.start(id);
        match lw.ret_ty {
            IrType::Unit => lw.terminate(IrTerm::Ret(None)),
            IrType::Int => {
                let d = lw.alloc(String::new(), IrType::Int, false);
                lw.emit(IrInstr::ConstInt { dst: d, v: 0 });
                lw.terminate(IrTerm::Ret(Some(d)));
            }
            IrType::Bool => {
                let d = lw.alloc(String::new(), IrType::Bool, false);
                lw.emit(IrInstr::ConstBool { dst: d, v: false });
                lw.terminate(IrTerm::Ret(Some(d)));
            }
        }
    }
    Ok(IrFunc {
        name: f.name.clone(),
        params: lw.locals.iter().take(f.params.len()).cloned().collect(),
        locals: lw.locals,
        blocks: lw.blocks,
        ret: ret_ty,
        span: f.span,
    })
}

impl<'a> FuncLowerer<'a> {
    fn alloc(&mut self, name: String, ty: IrType, _mutable: bool) -> u32 {
        let idx = self.locals.len() as u32;
        self.locals.push((name, ty));
        idx
    }

    fn new_block(&mut self) -> u32 {
        let id = self.alloc_block();
        self.cur = id;
        id
    }

    /// Allocate a block without switching the current block.
    fn alloc_block(&mut self) -> u32 {
        let id = self.blocks.len() as u32;
        self.blocks.push(IrBlock {
            id,
            instrs: Vec::new(),
            term: None,
        });
        id
    }

    fn start(&mut self, id: u32) {
        self.cur = id;
    }

    fn emit(&mut self, ins: IrInstr) {
        if self.blocks[self.cur as usize].term.is_some() {
            self.new_block();
        }
        self.blocks[self.cur as usize].instrs.push(ins);
    }

    fn terminate(&mut self, t: IrTerm) {
        self.blocks[self.cur as usize].term = Some(t);
    }

    fn terminated(&self) -> bool {
        self.blocks[self.cur as usize].term.is_some()
    }

    fn lookup(&self, name: &str, span: crate::diag::Span) -> Result<(u32, IrType, bool), String> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Ok(*v);
            }
        }
        Err(format!(
            "unknown identifier '{}' at {}:{}",
            name, span.line, span.col
        ))
    }

    fn lower_block(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for s in stmts {
            self.lower_stmt(s)?;
        }
        Ok(())
    }

    fn lower_scoped(&mut self, body: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let r = self.lower_block(body);
        self.scopes.pop();
        r
    }

    fn lower_stmt(&mut self, s: &Stmt) -> Result<(), String> {
        match s {
            Stmt::Let {
                name,
                mutable,
                ty,
                expr,
                span,
            } => {
                if let Some(t) = ty {
                    let _ = ir_type(t, *span)?;
                }
                let (tmp, tyt) = self.lower_expr(expr)?;
                let tmp = tmp.ok_or_else(|| {
                    format!("cannot bind Unit value at {}:{}", span.line, span.col)
                })?;
                let idx = self.alloc(name.clone(), tyt, *mutable);
                self.emit(IrInstr::Copy { dst: idx, src: tmp });
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.clone(), (idx, tyt, *mutable));
                }
                Ok(())
            }
            Stmt::Assign { name, expr, span } => {
                let (idx, _t, mutable) = self.lookup(name, *span)?;
                if !mutable {
                    return Err(format!(
                        "assignment to immutable '{}' at {}:{}",
                        name, span.line, span.col
                    ));
                }
                let (tmp, _) = self.lower_expr(expr)?;
                let tmp = tmp.ok_or_else(|| "assignment of Unit value".to_string())?;
                self.emit(IrInstr::Copy { dst: idx, src: tmp });
                Ok(())
            }
            Stmt::Return { expr, span } => {
                match (self.ret_ty, expr) {
                    (IrType::Unit, None) => self.terminate(IrTerm::Ret(None)),
                    (_, Some(e)) => {
                        let (tmp, _t) = self.lower_expr(e)?;
                        let tmp = tmp.ok_or_else(|| "returning Unit value".to_string())?;
                        self.terminate(IrTerm::Ret(Some(tmp)));
                    }
                    _ => {
                        return Err(format!(
                            "return statement mismatch at {}:{}",
                            span.line, span.col
                        ))
                    }
                }
                Ok(())
            }
            Stmt::Expr { expr } => {
                let _ = self.lower_expr(expr)?;
                Ok(())
            }
            Stmt::If { arms, else_, .. } => {
                let join = self.alloc_block();
                self.lower_if_arms(arms, else_, join)
            }
            Stmt::While { cond, body, .. } => {
                let loop_b = self.alloc_block();
                let body_b = self.alloc_block();
                let exit_b = self.alloc_block();
                self.terminate(IrTerm::Br(loop_b));
                self.start(loop_b);
                let (cv, ct) = self.lower_expr(cond)?;
                if ct != IrType::Bool {
                    return Err("while condition must be Bool".to_string());
                }
                self.terminate(IrTerm::CondBr {
                    cond: cv.unwrap(),
                    then_b: body_b,
                    else_b: exit_b,
                });
                self.start(body_b);
                self.lower_scoped(body)?;
                if !self.terminated() {
                    self.terminate(IrTerm::Br(loop_b));
                }
                self.start(exit_b);
                Ok(())
            }
            Stmt::For { span, .. } => Err(format!(
                "unsupported in native backend v1: for loop at {}:{}",
                span.line, span.col
            )),
            Stmt::Match { span, .. } => Err(format!(
                "unsupported in native backend v1: match at {}:{}",
                span.line, span.col
            )),
        }
    }

    fn lower_if_arms(
        &mut self,
        arms: &[(Expr, Vec<Stmt>)],
        else_: &Option<Vec<Stmt>>,
        join: u32,
    ) -> Result<(), String> {
        if arms.is_empty() {
            if let Some(body) = else_ {
                self.lower_scoped(body)?;
                if !self.terminated() {
                    self.terminate(IrTerm::Br(join));
                }
            } else {
                self.terminate(IrTerm::Br(join));
            }
            self.start(join);
            return Ok(());
        }
        let (cond, body) = &arms[0];
        let (cv, ct) = self.lower_expr(cond)?;
        if ct != IrType::Bool {
            return Err("if condition must be Bool".to_string());
        }
        let then_b = self.alloc_block();
        let else_b = self.alloc_block();
        self.terminate(IrTerm::CondBr {
            cond: cv.unwrap(),
            then_b,
            else_b,
        });
        self.start(then_b);
        self.lower_scoped(body)?;
        if !self.terminated() {
            self.terminate(IrTerm::Br(join));
        }
        self.start(else_b);
        self.lower_if_arms(&arms[1..], else_, join)
    }

    fn lower_expr(&mut self, e: &Expr) -> Result<(Option<u32>, IrType), String> {
        match e {
            Expr::Int(v, _) => {
                let d = self.alloc(String::new(), IrType::Int, false);
                self.emit(IrInstr::ConstInt { dst: d, v: *v });
                Ok((Some(d), IrType::Int))
            }
            Expr::Bool(v, _) => {
                let d = self.alloc(String::new(), IrType::Bool, false);
                self.emit(IrInstr::ConstBool { dst: d, v: *v });
                Ok((Some(d), IrType::Bool))
            }
            Expr::Var(name, span) => {
                let (idx, t, _) = self.lookup(name, *span)?;
                Ok((Some(idx), t))
            }
            Expr::BinOp { op, lhs, rhs, .. } if *op == BinOp::And || *op == BinOp::Or => {
                let is_and = *op == BinOp::And;
                let result = self.alloc(String::new(), IrType::Bool, false);
                let (lv, _lt) = self.lower_expr(lhs)?;
                let rhs_b = self.alloc_block();
                let shortcut_b = self.alloc_block();
                let join_b = self.alloc_block();
                self.terminate(IrTerm::CondBr {
                    cond: lv.unwrap(),
                    then_b: if is_and { rhs_b } else { shortcut_b },
                    else_b: if is_and { shortcut_b } else { rhs_b },
                });
                self.start(rhs_b);
                let (rv, _) = self.lower_expr(rhs)?;
                self.emit(IrInstr::Copy {
                    dst: result,
                    src: rv.unwrap(),
                });
                if !self.terminated() {
                    self.terminate(IrTerm::Br(join_b));
                }
                self.start(shortcut_b);
                let d = self.alloc(String::new(), IrType::Bool, false);
                self.emit(IrInstr::ConstBool { dst: d, v: !is_and });
                self.emit(IrInstr::Copy {
                    dst: result,
                    src: d,
                });
                self.terminate(IrTerm::Br(join_b));
                self.start(join_b);
                Ok((Some(result), IrType::Bool))
            }
            Expr::BinOp { op, lhs, rhs, .. } => {
                let (lv, lt) = self.lower_expr(lhs)?;
                let (rv, rt) = self.lower_expr(rhs)?;
                let result_ty = match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => {
                        if lt != IrType::Int || rt != IrType::Int {
                            return Err(format!(
                                "unsupported native binary op {} on non-Int at {}:{}",
                                op.sym(),
                                e.span().line,
                                e.span().col
                            ));
                        }
                        IrType::Int
                    }
                    _ => IrType::Bool,
                };
                let d = self.alloc(String::new(), result_ty, false);
                self.emit(IrInstr::BinOp {
                    dst: d,
                    op: *op,
                    a: lv.unwrap(),
                    b: rv.unwrap(),
                });
                Ok((Some(d), result_ty))
            }
            Expr::Unary { op, expr, span } => match op {
                UnOp::Neg => {
                    let (v, t) = self.lower_expr(expr)?;
                    if t != IrType::Int {
                        return Err(format!(
                            "unsupported native unary '-' on non-Int at {}:{}",
                            span.line, span.col
                        ));
                    }
                    let d = self.alloc(String::new(), IrType::Int, false);
                    self.emit(IrInstr::Neg {
                        dst: d,
                        a: v.unwrap(),
                    });
                    Ok((Some(d), IrType::Int))
                }
                UnOp::Not => {
                    let (v, t) = self.lower_expr(expr)?;
                    if t != IrType::Bool {
                        return Err(format!(
                            "unsupported native 'not' on non-Bool at {}:{}",
                            span.line, span.col
                        ));
                    }
                    let d = self.alloc(String::new(), IrType::Bool, false);
                    self.emit(IrInstr::Not {
                        dst: d,
                        a: v.unwrap(),
                    });
                    Ok((Some(d), IrType::Bool))
                }
            },
            Expr::Call { name, args, span } => {
                if name == "print" {
                    if args.len() != 1 {
                        return Err(format!(
                            "print expects 1 argument at {}:{}",
                            span.line, span.col
                        ));
                    }
                    let (v, t) = self.lower_expr(&args[0])?;
                    match t {
                        IrType::Int => self.emit(IrInstr::PrintInt { src: v.unwrap() }),
                        IrType::Bool => self.emit(IrInstr::PrintBool { src: v.unwrap() }),
                        _ => {
                            return Err(format!(
                                "unsupported in native backend v1: print of non-Int/Bool at {}:{}",
                                span.line, span.col
                            ))
                        }
                    }
                    return Ok((None, IrType::Unit));
                }
                let target = self.funcs.get(name).ok_or_else(|| {
                    format!(
                        "unsupported in native backend v1: call to '{}' at {}:{}",
                        name, span.line, span.col
                    )
                })?;
                let target_ret = ir_type(&target.ret, target.span)?;
                let mut arg_vals = Vec::new();
                for a in args {
                    let (v, _t) = self.lower_expr(a)?;
                    arg_vals.push(v.unwrap());
                }
                let dst = if target_ret == IrType::Unit {
                    None
                } else {
                    Some(self.alloc(String::new(), target_ret, false))
                };
                self.emit(IrInstr::Call {
                    dst,
                    func: name.clone(),
                    args: arg_vals,
                });
                Ok((dst, target_ret))
            }
            other => Err(format!(
                "unsupported in native backend v1: expression at {}:{}",
                other.span().line,
                other.span().col
            )),
        }
    }
}
