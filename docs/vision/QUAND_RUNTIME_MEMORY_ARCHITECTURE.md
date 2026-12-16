# Quand Runtime Memory Architecture (Phase 04)

## Interpreter (actual)

Representation `interp::Value`:
- Scalars: `Int(i64) Float(f64) Bool(bool) Unit` — copy.
- `Str(String)` — full clone today (next Rc stage).
- `List(Rc<Vec<Value>>)` — shared-immutable Phase 04 (clone = refcount bump).
- `Struct{name, fields}` / `Enum{..., payload: Option<Box<Value>>}` — structural
  clone; single payload boxed.
Scope: `HashMap` stack per block; argument values copied to calling scope;
Rust-host drop at end of scope (deterministic). Limits: 10^7 steps,
call depth 512, list 100k, source 1 MiB.

Existing lifecycle validation: no raw pointers exposed to the language;
the only `unsafe` is the JIT transmute behind the IR verifier.

## IR / native (actual → target)

IR types currently only `Int/Bool/Unit`; no heap representation in IR.
Expansion target (Phase 05): heap types represented as pointers
to runtime-managed objects (layout in ABI doc), ownership follows
hybrid model (Rc bump in runtime helpers, arena bulk-free).

## Allocation & cleanup

- Interpreter: host allocator (Rust) via Rc/String/Vec.
- Future native: per-execution arena + helpers `qalloc/qfree_rc` etc.
  (see `QUAND_CRANELIFT_MEMORY_ABI.md`); no per-object free from
  lowered code other than refcount decrement at specified points.
- Error path: `Err` propagation drops temporaries in interpreter;
  in native, cleanup follows ABI contract (explicit drop points).

## What does not exist yet (honest)

Runtime arena, Arc, GC, typed resource handles (file/socket),
async cleanup. All designed in the hybrid document; not claimed to exist.
