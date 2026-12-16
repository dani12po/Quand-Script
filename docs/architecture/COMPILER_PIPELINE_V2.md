# Compiler Pipeline V2

Actual Quand architecture (V2 Phase 03). A separate target HIR diagram is **not**
implemented — checker-validated programs are used directly by the
interpreter, lowering, and formatter.

```text
.qd/.quand entry (+ .qbuild bundle for run)
  |
  v
ext.rs        classify/validate_entry/resolve_module/warn_legacy
  |           (main.rs compile() funnel; build.rs visit() for build)
  v
Lexer         lexer.rs  -> Vec<Token{Tok, Span{line,col}}>
  v
Parser        parser.rs -> ast::Program (each Expr/Stmt has a Span;
  |                                     Func/StructDef/EnumDef have declaration spans)
  v
Checker       checker.rs -> check()  (name resolution + types + exhaustiveness, 1 pass)
  |
  +--> interp.rs        tree-walking interpreter (+ Grants capability)
  +--> lower.rs -> ir.rs (verify/optimize) -> irinterp.rs
  |                 +-> cranelift_backend.rs (JIT/AOT; Int/Bool/Unit subset,
  |                     explicit rejection via lower.rs, no silent fallback)
  +--> fmt.rs           AST -> deterministic source
  +--> build.rs         import graph (text scan) + SHA-256 cache + bundle/native exe
```

Inter-stage contracts:

- The lexer guarantees spanned tokens and limits; error = coded `Diag` (E001/E004).
- The parser produces an AST or `Diag` E004 (syntax) / E001 (depth);
  the first error stops parsing (no recovery, no cascade).
- The checker is the sole semantic-validity authority for every backend:
  the interpreter, IR, and native code accept only programs passing `check()`
  (the CLI path); lowering adds the native-subset limits explicitly.
- The IR (`ir.rs`) is verified (`verify`) before the IR interpreter/native code;
  the verifier rejects duplicate functions, duplicate/empty blocks, undefined locals,
  and constant/operand type mismatches.
- `build.rs` scans imports textually to build the dependency graph; this is a separate path
  from AST resolution in `main.rs` (see the Phase 03 audit §4.4).

Retained resource limits: 1 MiB source, 200k tokens, 64 KiB lines,
parser expression depth, `MAX_CALL_DEPTH=512`, `MAX_STEPS=10^7`, 100k list elements,
max 64 modules/imports.
