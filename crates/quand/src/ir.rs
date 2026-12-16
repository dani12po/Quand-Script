//! Shared IR between the AST interpreter, the IR interpreter, and native
//! backends (Cranelift). Deliberately free of interpreter- and
//! backend-specific types. Variables are index-based locals (params first);
//! backends map them to their own SSA/variable models.

use crate::ast::BinOp;
use crate::diag::Span;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrType {
    Int,
    Bool,
    Unit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrInstr {
    ConstInt {
        dst: u32,
        v: i64,
    },
    ConstBool {
        dst: u32,
        v: bool,
    },
    BinOp {
        dst: u32,
        op: BinOp,
        a: u32,
        b: u32,
    },
    Neg {
        dst: u32,
        a: u32,
    },
    Not {
        dst: u32,
        a: u32,
    },
    Copy {
        dst: u32,
        src: u32,
    },
    Call {
        dst: Option<u32>,
        func: String,
        args: Vec<u32>,
    },
    PrintInt {
        src: u32,
    },
    PrintBool {
        src: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrTerm {
    Br(u32),
    CondBr { cond: u32, then_b: u32, else_b: u32 },
    Ret(Option<u32>),
}

#[derive(Debug, Clone)]
pub struct IrBlock {
    pub id: u32,
    pub instrs: Vec<IrInstr>,
    pub term: Option<IrTerm>,
}

#[derive(Debug, Clone)]
pub struct IrFunc {
    pub name: String,
    pub params: Vec<(String, IrType)>,
    pub locals: Vec<(String, IrType)>,
    pub blocks: Vec<IrBlock>,
    pub ret: IrType,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct IrModule {
    pub funcs: Vec<IrFunc>,
}

impl IrFunc {
    pub fn local_type(&self, idx: u32) -> Option<IrType> {
        self.locals.get(idx as usize).map(|(_, t)| *t)
    }
}

fn instr_dst(ins: &IrInstr) -> Option<u32> {
    match ins {
        IrInstr::ConstInt { dst, .. }
        | IrInstr::ConstBool { dst, .. }
        | IrInstr::BinOp { dst, .. }
        | IrInstr::Neg { dst, .. }
        | IrInstr::Not { dst, .. }
        | IrInstr::Copy { dst, .. } => Some(*dst),
        IrInstr::Call { dst, .. } => *dst,
        IrInstr::PrintInt { .. } | IrInstr::PrintBool { .. } => None,
    }
}

fn binop_result(op: BinOp, a: IrType, b: IrType) -> Option<IrType> {
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => {
            if a == IrType::Int && b == IrType::Int {
                Some(IrType::Int)
            } else {
                None
            }
        }
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            if a == b && a != IrType::Unit {
                Some(IrType::Bool)
            } else {
                None
            }
        }
        BinOp::And | BinOp::Or => {
            if a == IrType::Bool && b == IrType::Bool {
                Some(IrType::Bool)
            } else {
                None
            }
        }
    }
}

/// Verify an IR module. Returns the first error found (deterministic order:
/// functions in declaration order, blocks in id order).
pub fn verify(module: &IrModule) -> Result<(), String> {
    let mut fn_sigs: HashMap<&str, &IrFunc> = HashMap::new();
    for f in &module.funcs {
        if fn_sigs.insert(f.name.as_str(), f).is_some() {
            return Err(format!("duplicate IR function '{}'", f.name));
        }
    }
    for f in &module.funcs {
        verify_func(f, &fn_sigs)?;
    }
    Ok(())
}

fn verify_func(f: &IrFunc, sigs: &HashMap<&str, &IrFunc>) -> Result<(), String> {
    if f.blocks.is_empty() {
        return Err(format!("function '{}' has no blocks", f.name));
    }
    let mut block_ids: HashSet<u32> = HashSet::new();
    for b in &f.blocks {
        if !block_ids.insert(b.id) {
            return Err(format!(
                "function '{}': duplicate block id {}",
                f.name, b.id
            ));
        }
    }
    // defined locals: params + anything written anywhere (locals model, not SSA)
    let mut defined: HashSet<u32> = HashSet::new();
    for i in 0..f.params.len() {
        defined.insert(i as u32);
    }
    for b in &f.blocks {
        for ins in &b.instrs {
            if let Some(d) = instr_dst(ins) {
                defined.insert(d);
            }
        }
    }
    let check_local = |idx: u32, what: &str| -> Result<IrType, String> {
        match f.local_type(idx) {
            None => Err(format!(
                "function '{}': {} references undefined local ${}",
                f.name, what, idx
            )),
            Some(t) => {
                if !defined.contains(&idx) {
                    return Err(format!(
                        "function '{}': {} uses local ${} before assignment",
                        f.name, what, idx
                    ));
                }
                Ok(t)
            }
        }
    };
    for b in &f.blocks {
        for ins in &b.instrs {
            match ins {
                IrInstr::ConstInt { dst, .. } => {
                    if f.local_type(*dst) != Some(IrType::Int) {
                        return Err(format!(
                            "function '{}': ConstInt dst ${} is not Int",
                            f.name, dst
                        ));
                    }
                }
                IrInstr::ConstBool { dst, .. } => {
                    if f.local_type(*dst) != Some(IrType::Bool) {
                        return Err(format!(
                            "function '{}': ConstBool dst ${} is not Bool",
                            f.name, dst
                        ));
                    }
                }
                IrInstr::BinOp { dst, op, a, b: bb } => {
                    let ta = check_local(*a, "BinOp operand")?;
                    let tb = check_local(*bb, "BinOp operand")?;
                    match binop_result(*op, ta, tb) {
                        Some(rt) => {
                            if f.local_type(*dst) != Some(rt) {
                                return Err(format!(
                                    "function '{}': BinOp dst ${} type mismatch",
                                    f.name, dst
                                ));
                            }
                        }
                        None => {
                            return Err(format!(
                                "function '{}': BinOp {} operands have incompatible types",
                                f.name,
                                op.sym()
                            ))
                        }
                    }
                }
                IrInstr::Neg { dst, a } => {
                    let ta = check_local(*a, "Neg operand")?;
                    if ta != IrType::Int || f.local_type(*dst) != Some(IrType::Int) {
                        return Err(format!("function '{}': Neg expects Int -> Int", f.name));
                    }
                }
                IrInstr::Not { dst, a } => {
                    let ta = check_local(*a, "Not operand")?;
                    if ta != IrType::Bool || f.local_type(*dst) != Some(IrType::Bool) {
                        return Err(format!("function '{}': Not expects Bool -> Bool", f.name));
                    }
                }
                IrInstr::Copy { dst, src } => {
                    let ts = check_local(*src, "Copy source")?;
                    if f.local_type(*dst) != Some(ts) {
                        return Err(format!(
                            "function '{}': Copy dst ${} type mismatch",
                            f.name, dst
                        ));
                    }
                }
                IrInstr::Call { dst, func, args } => {
                    let target = sigs.get(func.as_str()).ok_or_else(|| {
                        format!("function '{}': call to unknown function '{}'", f.name, func)
                    })?;
                    if target.params.len() != args.len() {
                        return Err(format!(
                            "function '{}': call to '{}' arg count mismatch",
                            f.name, func
                        ));
                    }
                    for (i, a) in args.iter().enumerate() {
                        let ta = check_local(*a, "call argument")?;
                        if ta != target.params[i].1 {
                            return Err(format!(
                                "function '{}': call to '{}' argument {} type mismatch",
                                f.name, func, i
                            ));
                        }
                    }
                    match (target.ret, dst) {
                        (IrType::Unit, Some(_)) => {
                            return Err(format!(
                                "function '{}': call to Unit function '{}' must not write a dst",
                                f.name, func
                            ))
                        }
                        (IrType::Unit, None) => {}
                        (rt, Some(d)) => {
                            if f.local_type(*d) != Some(rt) {
                                return Err(format!(
                                    "function '{}': call dst ${} type mismatch for '{}'",
                                    f.name, d, func
                                ));
                            }
                        }
                        (_, None) => {
                            return Err(format!(
                                "function '{}': call to '{}' discards its result",
                                f.name, func
                            ))
                        }
                    }
                }
                IrInstr::PrintInt { src } => {
                    if check_local(*src, "PrintInt operand")? != IrType::Int {
                        return Err(format!("function '{}': PrintInt expects Int", f.name));
                    }
                }
                IrInstr::PrintBool { src } => {
                    if check_local(*src, "PrintBool operand")? != IrType::Bool {
                        return Err(format!("function '{}': PrintBool expects Bool", f.name));
                    }
                }
            }
        }
        match &b.term {
            None => {
                return Err(format!(
                    "function '{}': block {} has no terminator",
                    f.name, b.id
                ))
            }
            Some(IrTerm::Br(t)) => {
                if !block_ids.contains(t) {
                    return Err(format!(
                        "function '{}': block {} jumps to unknown block {}",
                        f.name, b.id, t
                    ));
                }
            }
            Some(IrTerm::CondBr {
                cond,
                then_b,
                else_b,
            }) => {
                if check_local(*cond, "branch condition")? != IrType::Bool {
                    return Err(format!(
                        "function '{}': branch condition in block {} is not Bool",
                        f.name, b.id
                    ));
                }
                if !block_ids.contains(then_b) || !block_ids.contains(else_b) {
                    return Err(format!(
                        "function '{}': block {} branches to unknown block",
                        f.name, b.id
                    ));
                }
            }
            Some(IrTerm::Ret(v)) => match (f.ret, v) {
                (IrType::Unit, None) => {}
                (IrType::Unit, Some(_)) => {
                    return Err(format!(
                        "function '{}': Unit function returns a value",
                        f.name
                    ))
                }
                (_, None) => {
                    return Err(format!(
                        "function '{}': non-Unit function returns no value",
                        f.name
                    ))
                }
                (rt, Some(x)) => {
                    if check_local(*x, "return value")? != rt {
                        return Err(format!("function '{}': return type mismatch", f.name));
                    }
                }
            },
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum ConstVal {
    Int(i64),
    Bool(bool),
}

/// Constant folding + unreachable-block elimination. Semantics-preserving:
/// folding uses checked arithmetic and never folds div/rem-by-zero or
/// overflowing operations (those stay as runtime checks).
pub fn optimize(module: &mut IrModule) {
    for f in &mut module.funcs {
        fold_func(f);
        eliminate_unreachable(f);
    }
}

fn fold_func(f: &mut IrFunc) {
    for block in &mut f.blocks {
        let mut known: HashMap<u32, ConstVal> = HashMap::new();
        for ins in &mut block.instrs {
            match ins {
                IrInstr::BinOp { dst, op, a, b } => {
                    if let (Some(ConstVal::Int(x)), Some(ConstVal::Int(y))) =
                        (known.get(a), known.get(b))
                    {
                        let folded = match op {
                            BinOp::Add => x.checked_add(*y).map(Folded::Int),
                            BinOp::Sub => x.checked_sub(*y).map(Folded::Int),
                            BinOp::Mul => x.checked_mul(*y).map(Folded::Int),
                            BinOp::Div => {
                                if *y == 0 {
                                    None
                                } else {
                                    x.checked_div(*y).map(Folded::Int)
                                }
                            }
                            BinOp::Rem => {
                                if *y == 0 {
                                    None
                                } else {
                                    x.checked_rem(*y).map(Folded::Int)
                                }
                            }
                            BinOp::Eq => some_bool(x == y),
                            BinOp::Ne => some_bool(x != y),
                            BinOp::Lt => some_bool(x < y),
                            BinOp::Le => some_bool(x <= y),
                            BinOp::Gt => some_bool(x > y),
                            BinOp::Ge => some_bool(x >= y),
                            BinOp::And | BinOp::Or => None,
                        };
                        match folded {
                            Some(Folded::Int(v)) => {
                                known.insert(*dst, ConstVal::Int(v));
                                *ins = IrInstr::ConstInt { dst: *dst, v };
                            }
                            Some(Folded::Bool(v)) => {
                                known.insert(*dst, ConstVal::Bool(v));
                                *ins = IrInstr::ConstBool { dst: *dst, v };
                            }
                            None => {
                                known.remove(dst);
                            }
                        }
                    } else if let (Some(ConstVal::Bool(x)), Some(ConstVal::Bool(y))) =
                        (known.get(a), known.get(b))
                    {
                        let v = match op {
                            BinOp::And => Some((*x) && (*y)),
                            BinOp::Or => Some((*x) || (*y)),
                            BinOp::Eq => Some((*x) == (*y)),
                            BinOp::Ne => Some((*x) != (*y)),
                            _ => None,
                        };
                        match v {
                            Some(vv) => {
                                known.insert(*dst, ConstVal::Bool(vv));
                                *ins = IrInstr::ConstBool { dst: *dst, v: vv };
                            }
                            None => {
                                known.remove(dst);
                            }
                        }
                    } else if let Some(d) = instr_dst(ins) {
                        known.remove(&d);
                    }
                }
                IrInstr::Neg { dst, a } => {
                    if let Some(ConstVal::Int(x)) = known.get(a).copied() {
                        match x.checked_neg() {
                            Some(v) => {
                                known.insert(*dst, ConstVal::Int(v));
                                *ins = IrInstr::ConstInt { dst: *dst, v };
                            }
                            None => {
                                known.remove(dst);
                            }
                        }
                    } else {
                        known.remove(dst);
                    }
                }
                IrInstr::Not { dst, a } => {
                    if let Some(ConstVal::Bool(x)) = known.get(a).copied() {
                        known.insert(*dst, ConstVal::Bool(!x));
                        *ins = IrInstr::ConstBool { dst: *dst, v: !x };
                    } else {
                        known.remove(dst);
                    }
                }
                IrInstr::ConstInt { dst, v } => {
                    known.insert(*dst, ConstVal::Int(*v));
                }
                IrInstr::ConstBool { dst, v } => {
                    known.insert(*dst, ConstVal::Bool(*v));
                }
                IrInstr::Copy { dst, src } => match known.get(src).copied() {
                    Some(c) => {
                        known.insert(*dst, c);
                    }
                    None => {
                        known.remove(dst);
                    }
                },
                IrInstr::Call { dst, .. } => {
                    if let Some(d) = dst {
                        known.remove(d);
                    }
                }
                IrInstr::PrintInt { .. } | IrInstr::PrintBool { .. } => {}
            }
        }
    }
}

enum Folded {
    Int(i64),
    Bool(bool),
}

fn some_bool(b: bool) -> Option<Folded> {
    Some(Folded::Bool(b))
}

fn eliminate_unreachable(f: &mut IrFunc) {
    if f.blocks.is_empty() {
        return;
    }
    let entry = f.blocks[0].id;
    let mut reachable: HashSet<u32> = HashSet::new();
    let mut work = vec![entry];
    let by_id: HashMap<u32, &IrBlock> = f.blocks.iter().map(|b| (b.id, b)).collect();
    while let Some(id) = work.pop() {
        if !reachable.insert(id) {
            continue;
        }
        if let Some(b) = by_id.get(&id) {
            match &b.term {
                Some(IrTerm::Br(t)) => work.push(*t),
                Some(IrTerm::CondBr { then_b, else_b, .. }) => {
                    work.push(*then_b);
                    work.push(*else_b);
                }
                _ => {}
            }
        }
    }
    f.blocks.retain(|b| reachable.contains(&b.id));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple_module() -> IrModule {
        IrModule {
            funcs: vec![IrFunc {
                name: "main".to_string(),
                params: vec![],
                locals: vec![("x".to_string(), IrType::Int)],
                blocks: vec![IrBlock {
                    id: 0,
                    instrs: vec![
                        IrInstr::ConstInt { dst: 0, v: 2 },
                        IrInstr::BinOp {
                            dst: 0,
                            op: BinOp::Add,
                            a: 0,
                            b: 0,
                        },
                    ],
                    term: Some(IrTerm::Ret(None)),
                }],
                ret: IrType::Unit,
                span: Span { line: 1, col: 1 },
            }],
        }
    }

    #[test]
    fn verifier_accepts_valid_and_rejects_bad_jump() {
        assert!(verify(&simple_module()).is_ok());
        let mut bad = simple_module();
        bad.funcs[0].blocks[0].term = Some(IrTerm::Br(99));
        assert!(verify(&bad).is_err());
    }

    #[test]
    fn constant_folding_preserves_intent() {
        let mut m = simple_module();
        optimize(&mut m);
        assert!(matches!(
            m.funcs[0].blocks[0].instrs[1],
            IrInstr::ConstInt { v: 4, .. }
        ));
        assert!(verify(&m).is_ok());
    }

    #[test]
    fn verifier_rejects_duplicate_function() {
        let mut m = simple_module();
        let m2 = simple_module();
        m.funcs.push(m2.funcs.into_iter().next().unwrap());
        assert!(verify(&m).is_err());
    }

    #[test]
    fn verifier_rejects_duplicate_block_id() {
        let mut m = simple_module();
        let dup_block = m.funcs[0].blocks[0].clone();
        m.funcs[0].blocks.push(dup_block);
        assert!(verify(&m).is_err());
    }

    #[test]
    fn verifier_rejects_const_type_mismatch() {
        let mut m = simple_module();
        m.funcs[0].locals = vec![("x".to_string(), IrType::Bool)];
        assert!(verify(&m).is_err());
    }

    #[test]
    fn verifier_rejects_undefined_local_use() {
        let mut m = simple_module();
        m.funcs[0].blocks[0].instrs = vec![IrInstr::BinOp {
            dst: 0,
            op: BinOp::Add,
            a: 7,
            b: 0,
        }];
        assert!(verify(&m).is_err());
    }

    #[test]
    fn verifier_rejects_function_without_blocks() {
        let mut m = simple_module();
        m.funcs[0].blocks.clear();
        assert!(verify(&m).is_err());
    }
}
