# Quand Language Vision

Long-term vision — **not** a claim that features are available (actual status:
`QUAND_NEXT_GENERATION_GAP_ANALYSIS.md`).

## Language principles

1. **Easy like Python**: indentation, expressive syntax, clear error messages.
2. **Statically typed like Rust/TS**: strict, no implicit conversions,
   checker rejects earlier than runtime.
3. **Explicit effects**: I/O only via capability grants (default-deny),
   not ambient authority.
4. **Two backends, one semantics**: interpreter = semantic reference;
   IR/native = fast path for the supported subset (explicit rejection,
   no silent fallback).

## Gradual evolution (each step tested before the next step)

| Stage | Capability | Prerequisite |
|---|---|---|
| Now | fn/let/mut, struct/enum/match, List/Option/Result, modules, core builtins | — |
| Iteration A | Inference expanded in safe positions; string interpolation as sugar over existing text operations | checker tests |
| Iteration B | Limited closures (local fn without heap capture) **only if** value model supports them | memory decision (Phase 04) |
| Iteration C | Functional generics (`fn id[T](x: T)`) with monomorphization in IR/native | Phase 04 type design |
| Iteration D | Async functions + executor; data-safe concurrency | task runtime (Phase 08) |
| Iteration E | REPL & doc generator as clients of existing pipeline | LSP infra Phase 10 |

## What will not be done

- Adopting example syntax from prompts/external material wholesale without
  checking existing parser/checker (example `type User = {...}` in the mission
  prompt is a design illustration, not Quand syntax).
- Adding syntax not yet consistently enforced by checker/interpreter/native.
- Claiming roadmap features as available features.

## Criteria for a feature to be "done"

Parser + checker + interpreter (+ IR/native if claimed) + unit/integration
tests + updated specification documentation + working examples.
