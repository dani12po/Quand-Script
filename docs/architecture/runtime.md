# Runtime (Phase 1: interpreter runtime)

- **Startup:** parse args → load source → check → find `fn main()`. No `main` = error.
- **Memory:** tree-walking values (Int=i64, Float=f64, Bool, String). No ownership/borrowing yet — that is Phase 3 (ownership baseline per README); the Phase 1 interpreter does not claim native memory safety.
- **Panic policy:** division-by-zero, overflow on division, recursion > 512 frames, runtime type mismatch → error with span + message, non-zero exit. No undefined behavior (the Rust host guarantees it).
- **IO:** only the `print(expr)` builtin to stdout in the MVP. No file/network/env access — capabilities are added explicitly in the SDK phase (least privilege).
- **Async/FFI:** not yet available (specification first, in Phase 3/4).
- **Resource cleanup:** no external resources in the MVP; natural drop.

Host safety bound: the parser & interpreter have depth limits so untrusted input does not crash the host (stack overflow). Tested in the test suite.
