# Shared IR Design

IR module: `crates/quand/src/ir.rs`. Independent of AST interpreter and Cranelift types.

## Model
Block-based, variable-based (not SSA at IR level; backends map locals to SSA). Assumption-indexed locals, params first. Instructions assign to a destination local. Terminators: `Br`, `CondBr{cond}`, `Ret`. Types: `Int`, `Bool`, `Unit` only in v1.

Instructions: `ConstInt`, `ConstBool`, `BinOp` (shared `BinOp` enum from AST), `Neg`, `Not`, `Copy`, `Call{dst?}`, `PrintInt`, `PrintBool`.

Short-circuit `and`/`or` are lowered by AST->IR to branches, so they never appear as runtime BinOps in practice (the op exists in IR for completeness/folding).

## Verifier (`ir::verify`, run before any backend)
Checks: unique function names and block ids; block references exist; every block terminated; local indices in range and (flow-insensitively) assigned somewhere; operand/result types per instruction; call target exists with matching arg count/types and dst rules (Unit calls have no dst, non-Unit calls must write one); `CondBr` condition is Bool; return type matches function signature. Dominance/SSA rules are the Cranelift verifier's job (v1 IR is not SSA).

Invalid IR is rejected before code generation; backends also run Cranelift's own verifier in debug paths (`verify_function` in `cranelift_backend.rs`). Note: our verifier accepts an unreachable unterminated-padding pattern only after lowering finalizes it to a constant return — lowering guarantees every block ends with a terminator.

## Optimizations (`ir::optimize`)
- Constant folding per block (checked arithmetic; div/rem-by-zero and overflow are *not* folded — they stay runtime checks). Knowledge resets at block boundaries.
- Unreachable block elimination from the entry block.
Toggle: `--no-opt` on `run --backend native` / `build --backend native` skips the pass for parity diagnosis.

## Feature support matrix (native v1)
| Feature | IR interpreter | Cranelift native |
|---|---|---|
| Int/Bool consts, arithmetic, comparisons, logic | yes | yes |
| Functions, recursion, calls | yes | yes |
| if/elif/else, while, return | yes | yes |
| print(Int/Bool) | yes | yes (runtime hooks) |
| Float, String | checker/interp only | **unsupported -> explicit error** |
| List, for, indexing | interp only | unsupported -> error |
| Option/Result, struct/enum/match | interp only | unsupported -> error |
| fs/time/random, conversions, text builtins | interp only | unsupported -> error (calls resolve only to user functions) |
| Modules/imports | merged before lowering | merged before lowering (build/run) |

Semantics preserved on the supported subset: checked integer overflow and division-by-zero are errors (native: runtime error exit 1 via `quand_rt_error`, code 11; note division-by-zero currently also reports code 11 because the single error block uses the overflow code — documented difference in message only, exit behavior identical).

## Backends
`run --backend interpreter|irinterp|native` (native = JIT in-process). `build --backend interpreter|native` (native = AOT object + gcc link). Existing AST interpreter remains the compatibility reference and default.
