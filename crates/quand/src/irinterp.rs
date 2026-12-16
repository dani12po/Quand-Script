//! Interpreter for the shared IR. Semantics mirror `interp.rs` for the
//! supported subset: checked integer arithmetic, division-by-zero errors,
//! short-circuit already lowered to branches, same step/call limits.

use crate::ast::BinOp;
use crate::diag::{Diag, Span};
use crate::ir::*;
use std::collections::HashMap;

const MAX_CALL_DEPTH: usize = 512;
const MAX_STEPS: u64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum V {
    Int(i64),
    Bool(bool),
    Unit,
}

pub fn run_ir_program(file: &str, module: &IrModule) -> Result<(), Diag> {
    let mut it = IrInterp {
        file,
        funcs: HashMap::new(),
        depth: 0,
        steps: 0,
    };
    for f in &module.funcs {
        it.funcs.insert(f.name.clone(), f);
    }
    let main = it
        .funcs
        .get("main")
        .ok_or_else(|| Diag::new(file, Span { line: 1, col: 1 }, "no 'fn main()' defined"))?;
    it.call(main, Vec::new())?;
    Ok(())
}

struct IrInterp<'a> {
    file: &'a str,
    funcs: HashMap<String, &'a IrFunc>,
    depth: usize,
    steps: u64,
}

impl<'a> IrInterp<'a> {
    fn diag(&self, span: Span, msg: impl Into<String>) -> Diag {
        Diag::new(self.file, span, msg)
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

    fn call(&mut self, f: &IrFunc, args: Vec<V>) -> Result<V, Diag> {
        if self.depth >= MAX_CALL_DEPTH {
            return Err(self.diag(
                f.span,
                format!("call depth limit ({}) exceeded", MAX_CALL_DEPTH),
            ));
        }
        let mut locals = vec![V::Unit; f.locals.len()];
        for (i, a) in args.into_iter().enumerate() {
            locals[i] = a;
        }
        self.depth += 1;
        let result = self.exec_func(f, &mut locals);
        self.depth -= 1;
        result
    }

    fn exec_func(&mut self, f: &IrFunc, locals: &mut [V]) -> Result<V, Diag> {
        let mut block_id = f.blocks[0].id;
        loop {
            let block = f
                .blocks
                .iter()
                .find(|b| b.id == block_id)
                .ok_or_else(|| self.diag(f.span, "invalid IR block reference"))?;
            for ins in &block.instrs {
                self.step(f.span)?;
                self.exec_instr(f, ins, locals)?;
            }
            match &block.term {
                Some(IrTerm::Br(t)) => block_id = *t,
                Some(IrTerm::CondBr {
                    cond,
                    then_b,
                    else_b,
                }) => {
                    block_id = if matches!(locals[*cond as usize], V::Bool(true)) {
                        *then_b
                    } else {
                        *else_b
                    };
                }
                Some(IrTerm::Ret(v)) => {
                    return Ok(match v {
                        Some(x) => locals[*x as usize],
                        None => V::Unit,
                    })
                }
                None => return Err(self.diag(f.span, "IR block without terminator")),
            }
        }
    }

    fn exec_instr(&mut self, f: &IrFunc, ins: &IrInstr, locals: &mut [V]) -> Result<(), Diag> {
        let span = f.span;
        match ins {
            IrInstr::ConstInt { dst, v } => locals[*dst as usize] = V::Int(*v),
            IrInstr::ConstBool { dst, v } => locals[*dst as usize] = V::Bool(*v),
            IrInstr::Copy { dst, src } => locals[*dst as usize] = locals[*src as usize],
            IrInstr::Neg { dst, a } => {
                if let V::Int(x) = locals[*a as usize] {
                    locals[*dst as usize] = V::Int(
                        x.checked_neg()
                            .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)"))?,
                    );
                }
            }
            IrInstr::Not { dst, a } => {
                if let V::Bool(x) = locals[*a as usize] {
                    locals[*dst as usize] = V::Bool(!x);
                }
            }
            IrInstr::BinOp { dst, op, a, b } => {
                let x = locals[*a as usize];
                let y = locals[*b as usize];
                let r = self.eval_binop(span, *op, x, y)?;
                locals[*dst as usize] = r;
            }
            IrInstr::Call { dst, func, args } => {
                let target = self
                    .funcs
                    .get(func)
                    .ok_or_else(|| self.diag(span, format!("unknown IR function '{}'", func)))?;
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(locals[*a as usize]);
                }
                let name = target.name.clone();
                let target = self.funcs.get(&name).copied().unwrap();
                let r = self.call(target, vals)?;
                if let Some(d) = dst {
                    locals[*d as usize] = r;
                }
            }
            IrInstr::PrintInt { src } => {
                if let V::Int(x) = locals[*src as usize] {
                    println!("{}", x);
                }
            }
            IrInstr::PrintBool { src } => {
                if let V::Bool(x) = locals[*src as usize] {
                    println!("{}", x);
                }
            }
        }
        Ok(())
    }

    fn eval_binop(&self, span: Span, op: BinOp, x: V, y: V) -> Result<V, Diag> {
        match (op, x, y) {
            (BinOp::Add, V::Int(a), V::Int(b)) => a
                .checked_add(b)
                .map(V::Int)
                .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)")),
            (BinOp::Sub, V::Int(a), V::Int(b)) => a
                .checked_sub(b)
                .map(V::Int)
                .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)")),
            (BinOp::Mul, V::Int(a), V::Int(b)) => a
                .checked_mul(b)
                .map(V::Int)
                .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)")),
            (BinOp::Div, V::Int(a), V::Int(b)) => {
                if b == 0 {
                    Err(self.diag(span, "division by zero (IR interpreter)"))
                } else {
                    a.checked_div(b)
                        .map(V::Int)
                        .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)"))
                }
            }
            (BinOp::Rem, V::Int(a), V::Int(b)) => {
                if b == 0 {
                    Err(self.diag(span, "division by zero (IR interpreter)"))
                } else {
                    a.checked_rem(b)
                        .map(V::Int)
                        .ok_or_else(|| self.diag(span, "integer overflow (IR interpreter)"))
                }
            }
            (BinOp::Eq, a, b) => Ok(V::Bool(a == b)),
            (BinOp::Ne, a, b) => Ok(V::Bool(a != b)),
            (BinOp::Lt, V::Int(a), V::Int(b)) => Ok(V::Bool(a < b)),
            (BinOp::Le, V::Int(a), V::Int(b)) => Ok(V::Bool(a <= b)),
            (BinOp::Gt, V::Int(a), V::Int(b)) => Ok(V::Bool(a > b)),
            (BinOp::Ge, V::Int(a), V::Int(b)) => Ok(V::Bool(a >= b)),
            (BinOp::And, V::Bool(a), V::Bool(b)) => Ok(V::Bool(a && b)),
            (BinOp::Or, V::Bool(a), V::Bool(b)) => Ok(V::Bool(a || b)),
            _ => Err(self.diag(span, "runtime type mismatch (IR interpreter)")),
        }
    }
}
