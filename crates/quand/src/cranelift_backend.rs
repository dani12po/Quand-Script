//! Cranelift backend: shared IR -> native code (JIT for `run`, object +
//! gcc link for `build --backend native`). Cranelift types stay in this
//! module; the shared IR (`ir.rs`) knows nothing about Cranelift.

use crate::ast::BinOp;
use crate::ir::*;
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::types::{I32, I64};
use cranelift_codegen::ir::{AbiParam, Block, FuncRef, InstBuilder, Signature};
use cranelift_codegen::{settings, Context};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{FuncId, Linkage, Module};

fn host_c_call_conv() -> cranelift_codegen::isa::CallConv {
    if cfg!(windows) {
        cranelift_codegen::isa::CallConv::WindowsFastcall
    } else {
        cranelift_codegen::isa::CallConv::SystemV
    }
}

fn ty(t: IrType) -> Option<cranelift_codegen::ir::Type> {
    match t {
        IrType::Int => Some(I64),
        IrType::Bool => Some(I32),
        IrType::Unit => None,
    }
}

fn signature(f: &IrFunc) -> Signature {
    let mut sig = Signature::new(cranelift_codegen::isa::CallConv::Fast);
    for (_, t) in &f.params {
        sig.params.push(AbiParam::new(ty(*t).unwrap()));
    }
    if let Some(r) = ty(f.ret) {
        sig.returns.push(AbiParam::new(r));
    }
    sig
}

const ERR_OVERFLOW: i32 = 11;
const ERR_DIVZERO: i32 = 12;

struct Gen<'m, M: Module> {
    module: &'m mut M,
    func_refs: std::collections::HashMap<String, FuncId>,
    print_int_ref: FuncId,
    print_bool_ref: FuncId,
    error_ref: FuncId,
}

fn declare_hooks<M: Module>(module: &mut M) -> Result<(FuncId, FuncId, FuncId), String> {
    let mut s1 = Signature::new(host_c_call_conv());
    s1.params.push(AbiParam::new(I64));
    let print_int = module
        .declare_function("quand_print_int", Linkage::Import, &s1)
        .map_err(|e| e.to_string())?;
    let mut s2 = Signature::new(host_c_call_conv());
    s2.params.push(AbiParam::new(I32));
    let print_bool = module
        .declare_function("quand_print_bool", Linkage::Import, &s2)
        .map_err(|e| e.to_string())?;
    let mut s3 = Signature::new(host_c_call_conv());
    s3.params.push(AbiParam::new(I32));
    let error = module
        .declare_function("quand_rt_error", Linkage::Import, &s3)
        .map_err(|e| e.to_string())?;
    Ok((print_int, print_bool, error))
}

fn compile_module<M: Module>(
    module: &IrModule,
    m: &mut M,
) -> Result<std::collections::HashMap<String, FuncId>, String> {
    let (pi, pb, er) = declare_hooks(m)?;
    let mut gen = Gen {
        module: m,
        func_refs: std::collections::HashMap::new(),
        print_int_ref: pi,
        print_bool_ref: pb,
        error_ref: er,
    };
    // declare all user functions first
    let mut ids = Vec::new();
    for f in &module.funcs {
        let sig = if f.name == "main" {
            let mut s = Signature::new(host_c_call_conv());
            s.params.push(AbiParam::new(I32));
            s.params.push(AbiParam::new(I64));
            s.returns.push(AbiParam::new(I32));
            s
        } else {
            signature(f)
        };
        let name = if f.name == "main" {
            "main".to_string()
        } else {
            format!("quand__{}", f.name)
        };
        let id = gen
            .module
            .declare_function(&name, Linkage::Export, &sig)
            .map_err(|e| e.to_string())?;
        gen.func_refs.insert(f.name.clone(), id);
        ids.push(id);
    }
    for (f, id) in module.funcs.iter().zip(ids.iter()) {
        gen.compile_func(f, *id)?;
    }
    Ok(gen.func_refs.clone())
}

impl<'m, M: Module> Gen<'m, M> {
    fn compile_func(&mut self, f: &IrFunc, id: FuncId) -> Result<(), String> {
        let mut ctx = Context::new();
        ctx.func.name =
            cranelift_codegen::ir::UserFuncName::user(0, if f.name == "main" { 0 } else { 1 });
        ctx.func.signature = if f.name == "main" {
            let mut s = Signature::new(host_c_call_conv());
            s.params.push(AbiParam::new(I32));
            s.params.push(AbiParam::new(I64));
            s.returns.push(AbiParam::new(I32));
            s
        } else {
            signature(f)
        };
        let mut fb_ctx = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
        let mut vars: Vec<Variable> = Vec::with_capacity(f.locals.len());
        for (_, t) in &f.locals {
            vars.push(builder.declare_var(ty(*t).unwrap_or(I32)));
        }
        // Entry block first (Cranelift treats the first-created block as
        // entry and requires its params to match the signature immediately).
        let entry = builder.create_block();
        let mut entry_param_vals: Vec<cranelift_codegen::ir::Value> = Vec::new();
        if f.name == "main" {
            entry_param_vals.push(builder.append_block_param(entry, I32));
            entry_param_vals.push(builder.append_block_param(entry, I64));
        } else {
            for p in &f.params {
                entry_param_vals.push(builder.append_block_param(entry, ty(p.1).unwrap()));
            }
        }
        builder.switch_to_block(entry);
        if f.name != "main" {
            for (i, v) in entry_param_vals.into_iter().enumerate() {
                builder.def_var(vars[i], v);
            }
        }
        // create cranelift blocks in IR block order
        let mut blocks: std::collections::HashMap<u32, Block> =
            std::collections::HashMap::with_capacity(f.blocks.len());
        blocks.insert(f.blocks[0].id, entry);
        for b in &f.blocks[1..] {
            blocks.insert(b.id, builder.create_block());
        }
        let blk = |id: u32| *blocks.get(&id).expect("IR block exists (verified)");
        // error block (calls runtime error then traps; unreachable after call in practice)
        let err_block = builder.create_block();
        // declare func refs usable in this function
        let mut refs: std::collections::HashMap<String, FuncRef> = std::collections::HashMap::new();
        for (name, fid) in &self.func_refs {
            refs.insert(
                name.clone(),
                self.module.declare_func_in_func(*fid, builder.func),
            );
        }
        let print_int_ref = self
            .module
            .declare_func_in_func(self.print_int_ref, builder.func);
        let print_bool_ref = self
            .module
            .declare_func_in_func(self.print_bool_ref, builder.func);
        let error_ref = self
            .module
            .declare_func_in_func(self.error_ref, builder.func);
        // Error block is filled at the end (after IR blocks) so that sealing
        // order keeps the entry block first in layout.
        builder.switch_to_block(entry);

        let zero64 = builder.ins().iconst(I64, 0);
        let mut vals: std::collections::HashMap<u32, cranelift_codegen::ir::Value> =
            std::collections::HashMap::new();
        let _ = (zero64, &mut vals);
        let mut err_code_for_op = ERR_OVERFLOW;

        // Process blocks in topological order so every predecessor of a
        // block is sealed (and its variable definitions recorded) before
        // the block itself is sealed. Unreachable leftovers go last.
        let mut preds: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        for b in &f.blocks {
            match &b.term {
                Some(IrTerm::Br(t)) => preds.entry(*t).or_default().push(b.id),
                Some(IrTerm::CondBr { then_b, else_b, .. }) => {
                    preds.entry(*then_b).or_default().push(b.id);
                    preds.entry(*else_b).or_default().push(b.id);
                }
                _ => {}
            }
        }
        let mut ordered: Vec<&IrBlock> = Vec::with_capacity(f.blocks.len());
        let mut done: std::collections::HashSet<u32> = std::collections::HashSet::new();
        loop {
            let mut progressed = false;
            for b in &f.blocks {
                if done.contains(&b.id) {
                    continue;
                }
                let ps = preds.get(&b.id);
                let ready = b.id == f.blocks[0].id
                    || ps
                        .map(|v| v.iter().all(|p| done.contains(p)))
                        .unwrap_or(true);
                if ready {
                    done.insert(b.id);
                    ordered.push(b);
                    progressed = true;
                }
            }
            if !progressed {
                break;
            }
        }
        for b in &f.blocks {
            if !done.contains(&b.id) {
                ordered.push(b);
            }
        }

        let mut first_block = true;
        for b in ordered {
            let cb = blk(b.id);
            // Already positioned in entry (with params appended) for the
            // first block; switching to it again trips the frontend's
            // filled/pristine assertion in debug builds.
            if !(first_block && cb == entry) {
                builder.switch_to_block(cb);
            }
            first_block = false;
            // params were defined in entry; locals are variables, reads via use_var.
            for ins in &b.instrs {
                self.emit_instr(
                    &mut builder,
                    ins,
                    &vars,
                    &refs,
                    print_int_ref,
                    print_bool_ref,
                    err_block,
                    &mut err_code_for_op,
                );
            }
            match &b.term {
                Some(IrTerm::Br(t)) => {
                    let tb = blk(*t);
                    builder.ins().jump(tb, &[]);
                }
                Some(IrTerm::CondBr {
                    cond,
                    then_b,
                    else_b,
                }) => {
                    let cv = builder.use_var(vars[*cond as usize]);
                    let zero = builder.ins().iconst(I32, 0);
                    let c = builder.ins().icmp(IntCC::NotEqual, cv, zero);
                    builder.ins().brif(c, blk(*then_b), &[], blk(*else_b), &[]);
                }
                Some(IrTerm::Ret(v)) => {
                    if f.name == "main" {
                        let z = builder.ins().iconst(I32, 0);
                        builder.ins().return_(&[z]);
                    } else {
                        match v {
                            Some(x) => {
                                let val = builder.use_var(vars[*x as usize]);
                                builder.ins().return_(&[val]);
                            }
                            None => {
                                builder.ins().return_(&[]);
                            }
                        }
                    }
                }
                None => {
                    return Err(format!(
                        "IR block {} in '{}' has no terminator",
                        b.id, f.name
                    ))
                }
            }
            // NOTE: do not seal IR blocks here. Loop headers have back-edge
            // predecessors processed later; sealing is deferred to
            // seal_all_blocks() after every block (incl. err_block) is filled.
        }
        builder.switch_to_block(err_block);
        let code_default = builder.ins().iconst(I32, ERR_OVERFLOW as i64);
        builder.ins().call(error_ref, &[code_default]);
        builder
            .ins()
            .trap(cranelift_codegen::ir::TrapCode::INTEGER_OVERFLOW);
        builder.seal_all_blocks();
        builder.finalize();
        cranelift_codegen::verify_function(&ctx.func, self.module.isa())
            .map_err(|e| format!("cranelift verify {}: {}", f.name, e))?;
        self.module
            .define_function(id, &mut ctx)
            .map_err(|e| e.to_string())?;
        self.module.clear_context(&mut ctx);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_instr(
        &self,
        builder: &mut FunctionBuilder,
        ins: &IrInstr,
        vars: &[Variable],
        refs: &std::collections::HashMap<String, FuncRef>,
        print_int_ref: FuncRef,
        print_bool_ref: FuncRef,
        err_block: Block,
        err_code_for_op: &mut i32,
    ) {
        let usev = |b: &mut FunctionBuilder, idx: u32| b.use_var(vars[idx as usize]);
        match ins {
            IrInstr::ConstInt { dst, v } => {
                let c = builder.ins().iconst(I64, *v);
                builder.def_var(vars[*dst as usize], c);
            }
            IrInstr::ConstBool { dst, v } => {
                let c = builder.ins().iconst(I32, if *v { 1 } else { 0 });
                builder.def_var(vars[*dst as usize], c);
            }
            IrInstr::Copy { dst, src } => {
                let c = usev(builder, *src);
                builder.def_var(vars[*dst as usize], c);
            }
            IrInstr::Neg { dst, a } => {
                let x = usev(builder, *a);
                let minv = builder.ins().iconst(I64, i64::MIN);
                let is_min = builder.ins().icmp(IntCC::Equal, x, minv);
                let ok_block = builder.create_block();
                builder.ins().brif(is_min, err_block, &[], ok_block, &[]);
                builder.switch_to_block(ok_block);
                builder.seal_block(ok_block);
                let r = builder.ins().ineg(x);
                builder.def_var(vars[*dst as usize], r);
                *err_code_for_op = ERR_OVERFLOW;
            }
            IrInstr::Not { dst, a } => {
                let x = usev(builder, *a);
                let one = builder.ins().iconst(I32, 1);
                let r = builder.ins().bxor(x, one);
                builder.def_var(vars[*dst as usize], r);
            }
            IrInstr::PrintInt { src } => {
                let v = usev(builder, *src);
                builder.ins().call(print_int_ref, &[v]);
            }
            IrInstr::PrintBool { src } => {
                let v = usev(builder, *src);
                builder.ins().call(print_bool_ref, &[v]);
            }
            IrInstr::Call { dst, func, args } => {
                let fr = refs[func.as_str()];
                let argv: Vec<_> = args.iter().map(|a| usev(builder, *a)).collect();
                let call = builder.ins().call(fr, &argv);
                if let Some(d) = dst {
                    let res = builder.func.dfg.inst_results(call)[0];
                    builder.def_var(vars[*d as usize], res);
                }
            }
            IrInstr::BinOp { dst, op, a, b } => {
                let x = usev(builder, *a);
                let y = usev(builder, *b);
                let d = vars[*dst as usize];
                match op {
                    BinOp::Add => {
                        let r = builder.ins().iadd(x, y);
                        self.check_add_overflow(builder, x, y, r, err_block);
                        builder.def_var(d, r);
                    }
                    BinOp::Sub => {
                        let r = builder.ins().isub(x, y);
                        self.check_sub_overflow(builder, x, y, r, err_block);
                        builder.def_var(d, r);
                    }
                    BinOp::Mul => {
                        let r = builder.ins().imul(x, y);
                        self.check_mul_overflow(builder, x, y, r, err_block);
                        builder.def_var(d, r);
                    }
                    BinOp::Div => {
                        self.check_divisor(builder, y, x, err_block, ERR_DIVZERO);
                        let r = builder.ins().sdiv(x, y);
                        builder.def_var(d, r);
                    }
                    BinOp::Rem => {
                        self.check_divisor(builder, y, x, err_block, ERR_DIVZERO);
                        let r = builder.ins().srem(x, y);
                        builder.def_var(d, r);
                    }
                    BinOp::And => {
                        let r = builder.ins().band(x, y);
                        builder.def_var(d, r);
                    }
                    BinOp::Or => {
                        let r = builder.ins().bor(x, y);
                        builder.def_var(d, r);
                    }
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        // operand types: I64 for Int, I32 for Bool; cranelift icmp needs same types (x,y already same by verifier)
                        let cc = match op {
                            BinOp::Eq => IntCC::Equal,
                            BinOp::Ne => IntCC::NotEqual,
                            BinOp::Lt => IntCC::SignedLessThan,
                            BinOp::Le => IntCC::SignedLessThanOrEqual,
                            BinOp::Gt => IntCC::SignedGreaterThan,
                            BinOp::Ge => IntCC::SignedGreaterThanOrEqual,
                            _ => unreachable!(),
                        };
                        let c = builder.ins().icmp(cc, x, y);
                        let r = builder.ins().uextend(I32, c);
                        builder.def_var(d, r);
                    }
                }
            }
        }
    }

    fn br_if_ne_zero(
        &self,
        builder: &mut FunctionBuilder,
        cond_i32: cranelift_codegen::ir::Value,
        then_b: Block,
        else_b: Block,
    ) {
        let z = builder.ins().iconst(I32, 0);
        let c = builder.ins().icmp(IntCC::NotEqual, cond_i32, z);
        builder.ins().brif(c, then_b, &[], else_b, &[]);
    }

    fn check_add_overflow(
        &self,
        b: &mut FunctionBuilder,
        x: cranelift_codegen::ir::Value,
        y: cranelift_codegen::ir::Value,
        r: cranelift_codegen::ir::Value,
        err_block: Block,
    ) {
        // overflow iff (y>0 && r<x) || (y<0 && r>x)
        let zero = b.ins().iconst(I64, 0);
        let y_pos = b.ins().icmp(IntCC::SignedGreaterThan, y, zero);
        let r_lt_x = b.ins().icmp(IntCC::SignedLessThan, r, x);
        let c1 = b.ins().band(y_pos, r_lt_x);
        let tmp = b.create_block();
        let c1x = b.ins().uextend(I32, c1);
        self.br_if_ne_zero(b, c1x, err_block, tmp);
        b.switch_to_block(tmp);
        b.seal_block(tmp);
        let y_neg = b.ins().icmp(IntCC::SignedLessThan, y, zero);
        let r_gt_x = b.ins().icmp(IntCC::SignedGreaterThan, r, x);
        let c2 = b.ins().band(y_neg, r_gt_x);
        let ok = b.create_block();
        let c2x = b.ins().uextend(I32, c2);
        self.br_if_ne_zero(b, c2x, err_block, ok);
        b.switch_to_block(ok);
        b.seal_block(ok);
    }

    fn check_sub_overflow(
        &self,
        b: &mut FunctionBuilder,
        x: cranelift_codegen::ir::Value,
        y: cranelift_codegen::ir::Value,
        r: cranelift_codegen::ir::Value,
        err_block: Block,
    ) {
        // overflow iff (x>=0 && y<0 && r<0) || (x<0 && y>=0 && r>=0), r = x-y
        let zero = b.ins().iconst(I64, 0);
        let x_nonneg = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, x, zero);
        let y_neg = b.ins().icmp(IntCC::SignedLessThan, y, zero);
        let r_neg = b.ins().icmp(IntCC::SignedLessThan, r, zero);
        let t1a = b.ins().band(x_nonneg, y_neg);
        let c1 = b.ins().band(t1a, r_neg);
        let tmp = b.create_block();
        let c1x = b.ins().uextend(I32, c1);
        self.br_if_ne_zero(b, c1x, err_block, tmp);
        b.switch_to_block(tmp);
        b.seal_block(tmp);
        let x_neg = b.ins().icmp(IntCC::SignedLessThan, x, zero);
        let y_nonneg = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, y, zero);
        let r_nonneg = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, r, zero);
        let t2a = b.ins().band(x_neg, y_nonneg);
        let c2 = b.ins().band(t2a, r_nonneg);
        let ok = b.create_block();
        let c2x = b.ins().uextend(I32, c2);
        self.br_if_ne_zero(b, c2x, err_block, ok);
        b.switch_to_block(ok);
        b.seal_block(ok);
    }

    fn check_mul_overflow(
        &self,
        b: &mut FunctionBuilder,
        x: cranelift_codegen::ir::Value,
        y: cranelift_codegen::ir::Value,
        r: cranelift_codegen::ir::Value,
        err_block: Block,
    ) {
        // overflow iff x!=0 && r/x != y, guarded so the check itself cannot
        // trap: x==0 skips, and the (x==-1 && y==i64::MIN) pair is errors out
        // before any division (r/x would be i64::MIN / -1 there).
        let zero = b.ins().iconst(I64, 0);
        let minus_one = b.ins().iconst(I64, -1);
        let minv = b.ins().iconst(I64, i64::MIN);
        let x_is_m1 = b.ins().icmp(IntCC::Equal, x, minus_one);
        let min_b = b.create_block();
        let zero_b = b.create_block();
        let check_b = b.create_block();
        let ok_b = b.create_block();
        b.ins().brif(x_is_m1, min_b, &[], zero_b, &[]);
        b.switch_to_block(min_b);
        b.seal_block(min_b);
        let y_is_min = b.ins().icmp(IntCC::Equal, y, minv);
        b.ins().brif(y_is_min, err_block, &[], zero_b, &[]);
        b.switch_to_block(zero_b);
        b.seal_block(zero_b);
        let x_zero = b.ins().icmp(IntCC::Equal, x, zero);
        b.ins().brif(x_zero, ok_b, &[], check_b, &[]);
        b.switch_to_block(check_b);
        b.seal_block(check_b);
        let q = b.ins().sdiv(r, x);
        let ne = b.ins().icmp(IntCC::NotEqual, q, y);
        b.ins().brif(ne, err_block, &[], ok_b, &[]);
        b.switch_to_block(ok_b);
        b.seal_block(ok_b);
    }

    fn check_divisor(
        &self,
        b: &mut FunctionBuilder,
        y: cranelift_codegen::ir::Value,
        x: cranelift_codegen::ir::Value,
        err_block: Block,
        _code: i32,
    ) {
        // y==0 -> error; also guard i64::MIN / -1 hardware-trap case via err block.
        let zero = b.ins().iconst(I64, 0);
        let minus_one = b.ins().iconst(I64, -1);
        let y_neg1 = b.ins().icmp(IntCC::Equal, y, minus_one);
        let tmp = b.create_block();
        let y_zero = b.ins().icmp(IntCC::Equal, y, zero);
        b.ins().brif(y_zero, err_block, &[], tmp, &[]);
        b.switch_to_block(tmp);
        b.seal_block(tmp);
        let minv = b.ins().iconst(I64, i64::MIN);
        let x_min = b.ins().icmp(IntCC::Equal, x, minv);
        let both = b.ins().band(y_neg1, x_min);
        let ok = b.create_block();
        b.ins().brif(both, err_block, &[], ok, &[]);
        b.switch_to_block(ok);
        b.seal_block(ok);
    }
}

extern "C" fn rt_print_int(x: i64) {
    println!("{}", x);
}
extern "C" fn rt_print_bool(x: i32) {
    println!("{}", x != 0);
}
extern "C" fn rt_error(code: i32) -> ! {
    eprintln!("quand runtime error {}", code);
    std::process::exit(1);
}

pub fn compile_to_object(module: &IrModule) -> Result<Vec<u8>, String> {
    let _ = settings::builder();
    let isa = cranelift_native::builder()
        .map_err(|e| e.to_string())?
        .finish(settings::Flags::new(settings::builder()))
        .map_err(|e| e.to_string())?;
    let mut builder = cranelift_object::ObjectModule::new(
        cranelift_object::ObjectBuilder::new(
            isa,
            "quand_prog",
            cranelift_module::default_libcall_names(),
        )
        .map_err(|e| e.to_string())?,
    );
    compile_module(module, &mut builder)?;
    let product = builder.finish();
    product.emit().map_err(|e| e.to_string())
}

pub fn run_jit(module: &IrModule) -> Result<(), String> {
    let mut jb = cranelift_jit::JITBuilder::new(cranelift_module::default_libcall_names())
        .map_err(|e| e.to_string())?;
    jb.symbol("quand_print_int", rt_print_int as *const u8);
    jb.symbol("quand_print_bool", rt_print_bool as *const u8);
    jb.symbol("quand_rt_error", rt_error as *const u8);
    let mut m = cranelift_jit::JITModule::new(jb);
    let ids = compile_module(module, &mut m)?;
    m.finalize_definitions().map_err(|e| e.to_string())?;
    let main_id = ids
        .get("main")
        .ok_or_else(|| "native main not found".to_string())?;
    let main_ptr = m.get_finalized_function(*main_id);
    let main_fn: unsafe extern "C" fn(i32, *const u8) -> i32 =
        unsafe { std::mem::transmute(main_ptr) };
    unsafe {
        main_fn(0, std::ptr::null());
    }
    Ok(())
}
