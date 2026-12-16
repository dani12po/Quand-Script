# Cranelift Backend (0.122.0)

Module: `crates/quand/src/cranelift_backend.rs`. Cranelift types never leak into `ir.rs` or the checker.

## Mapping
- IR `Int` -> I64, `Bool` -> I32 (0/1), `Unit` -> no value.
- Locals -> Cranelift `Variable`s (declared in local order); blocks processed in topological (Kahn) order and sealed via `seal_all_blocks()` at the end (loop headers have back-edge predecessors, so per-block sealing during processing would be wrong).
- Entry block params appended immediately after creation, before creating other blocks (Cranelift treats first-created/sealed layout carefully).
- Calls: user functions declared first (`quand__<name>`, linkage Export); `main` is exported as C `main(argc: i32, argv: ptr) -> i32` returning 0.
- Overflow: explicit branches (add/sub sign analysis, mul via guarded division check incl. i64::MIN/-1 guard, neg == MIN check, div/rem zero + MIN/-1 checks) to an error block calling `quand_rt_error(11)` then trapping. No signed-overflow Cranelift op is used (none in 0.122 frontend surface we rely on).
- `and`/`or` short-circuit is already branches in IR; generic `band`/`bor` also supported if folding produces them.

## JIT vs AOT
- JIT (`run --backend native`): `cranelift-jit` with Rust hook symbols `quand_print_int/bool`, `quand_rt_error` registered in-process.
- AOT (`build --backend native`): `cranelift-object` emits a COFF object for the host triple; linked with `gcc` (MinGW) + `crates/quand/runtime/native_rt.c`. If gcc is unavailable the build fails BLOCKED with the object path (no silent fallback to interpreter).

## Platform honesty
Only the host platform used in tests (Windows x86_64, MinGW gcc) is verified. Other OS/arch combos are NOT TESTED. `main`'s C declaration assumes the Windows x64 / SysV C calling convention selection in `host_c_call_conv()`; untested elsewhere.

## Version note
Cranelift was pinned to 0.122.0: 0.138 changed the frontend API extensively (Context/declare_var/finalize shapes). 0.122 is the newest series whose API this backend targets; upgrading requires a backend port, tracked as future work.
