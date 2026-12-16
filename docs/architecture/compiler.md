# Compiler Architecture

Stages (Rust modules in `crates/quand/src/`):
1. **Diagnostics** (`diag.rs`) — errors with `file:line:col`, deterministic; non-zero exit code.
2. **Lexer** (`lexer.rs`) — tokens + INDENT/DEDENT/NEWLINE from indentation; limits: indent depth & line length are bounded.
3. **Parser** (`parser.rs`) — recursive descent, parser recursion-depth limit (prevents host stack overflow from malicious input).
4. **AST** (`ast.rs`) — each node carries a span.
5. **Type checker** (`checker.rs`) — nested scopes, optional annotations (inference from literals/expressions), return & argument type checks, `let` immutable by default, explicit `mut`.
6. **Interpreter** (`interp.rs`) — Phase 1 backend.
7. **Native backend** (Phase 2) — a shared IR will be designed later; do not add LLVM before CI can build it.

Diagnostics format: `path:line:col: error: message`. `quand check` = lex+parse+check without execution. `quand run` = check first, then execute `main()`.
