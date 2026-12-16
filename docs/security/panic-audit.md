# Panic Audit (V06-1, 2026-12-15)

Method: `rg "unwrap\(\)|expect\(|panic!|todo!|unimplemented!" crates/quand/src` + direct index review. The interpreter must not panic on user input (V00).

| Location | Type | Reachable from input? | Decision |
|---|---|---|---|
| `lexer.rs` `indents.last().unwrap()` (×3) | unwrap | No: the vector always contains at least the initial `0` element; a pop occurs only when the top element > indent (usize ≥ 0), so the base element is never popped. | Safe (invariant documented here). |
| `checker.rs` `elem_ty.unwrap()` (ListLit) | unwrap | No: this branch is reached only when `elems` is non-empty (the empty case returns earlier), so the first iteration always populates `elem_ty`. | Safe. |
| `parser.rs` access `toks[pos.min(len-1)]` | indexing | No: the lexer always terminates the token stream with `Eof`, so `len ≥ 1`. | Safe. |
| `interp.rs` `items[i]` (Index) | indexing | No: `i` is validated `0 ≤ i < len` immediately beforehand; a violation is a Diag. | Safe + tested (oob). |
| `interp.rs` `args[0]` on builtins (print/len/etc.) | indexing | No via the normal path: the interpreter runs only after the checker has validated the builtin argument count (arg_count). | Safe with the "check before run" invariant (all CLI paths: run/test). |
| `parser.rs` `self.expect` | not a panic | Returns a Diag. | Safe. |
| `pq.rs` (ml-kem library) | internal | Outside the repository's control; hex input length is validated before `Array::try_from_iter`. The malformed test returns Err. | Residual risk belonging to the library (see ADR-0008). |

No `panic!`/`todo!`/`unimplemented!`/`expect(` was found in the toolchain code. Additional empirical evidence: a malformed corpus + fuzz smoke (`malformed_corpus_never_panics`, `fuzz_smoke_mutations_do_not_crash`) — all malicious inputs produce coded diagnostics, not a panic or hang.

Note: `unsafe` blocks — none in repository code (`rg unsafe` empty outside comments); also enforced by clippy `-D warnings` in local CI.
