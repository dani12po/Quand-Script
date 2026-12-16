# Native Runtime (v1)

## Compiler-generated code vs runtime
Generated code contains only arithmetic/control flow/calls. Everything else is runtime hooks with a tiny documented ABI:

| Symbol | Signature (C) | Behavior |
|---|---|---|
| `quand_print_int` | `void (long long)` | print decimal + newline, flush |
| `quand_print_bool` | `void (int)` | print `true`/`false` + newline, flush |
| `quand_rt_error` | `void (int)` noreturn | print `quand runtime error <code>` to stderr, exit(1). Code 11 = integer overflow (also currently used for div-by-zero paths — message difference only) |

AOT implementation: `crates/quand/runtime/native_rt.c` (libc only, ~20 lines, no allocation). JIT implementation: equivalent Rust `extern "C"` fns in `cranelift_backend.rs`.

## Memory / safety
- No heap allocation in generated code or runtime v1 (subset has no strings/lists). Locals live in registers/stack slots allocated by Cranelift.
- No `unsafe` blocks in repo code except: JIT function-pointer transmute/call in `run_jit` (documented: pointer comes from Cranelift's finalized module for our own `main` with C signature), and `rt_* as *const u8` symbol registration. Cranelift object emission itself is safe Rust API.
- Stack overflow of native program recursion is bounded by the OS stack, not by Quand's step limits (native code has no step counter). Deep recursion behavior differs from interpreters (no graceful MAX_CALL_DEPTH error) — known v1 limitation.
- Native binaries are ordinary host executables: **no sandbox claim** (no OS isolation; capability checks do not exist in native subset since fs builtins are unsupported there).

## Initialization/shutdown
None needed in v1: CRT startup calls `main`; runtime hooks are stateless. `quand_rt_error` flushes and exits process-wide.
