# QUAND V2 — Phase 04 Completion Report

Date: 2026-12-15 · Status: **COMPLETE for the minimal foundation** (arena/Arc/borrow-validation = BLOCKED-by-design, documented; not claimed finished)

## 1. Baseline & initial verification

HEAD `ecc9386`, branch `main`, 46 working-tree entries (Phase 02+03) — all
retained; `SECURITY.md` untouched. Baseline re-run: 80 tests PASS.

## 2. Audit (Stage A)

`V2_PHASE_04_TYPE_SYSTEM_AUDIT.md`: the checker already handles duplicates, mutability,
arguments, returns, exhaustiveness, shadowing (IMPLEMENTED with evidence);
generics/closure/references/ownership/visibility = MISSING (design, not features).

## 3. Design (Stages B/C/D)

`QUAND_HYBRID_MEMORY_MODEL.md`, `QUAND_TYPE_SYSTEM_DESIGN.md`,
`QUAND_OWNERSHIP_AND_BORROWING.md`, `QUAND_RUNTIME_MEMORY_ARCHITECTURE.md`,
`QUAND_CRANELIFT_MEMORY_ABI.md`, `QUAND_CAPABILITY_SECURITY_DESIGN.md`,
ADR-0012. Owner decisions applied verbatim: hybrid, Cranelift,
explicit-capability networking, the name "Quand Framework".

## 4. Minimal implementation (Stage E) — concrete & tested

1. **`Value::List(Rc<Vec<Value>>)`** (`interp.rs`): list cloning is now a refcount
   bump, not an element copy. Construction at 2 sites wrapped in `Rc::new`;
   the for-loop iteration now uses `.iter()` + item clones into scope.
   Clone-heavy benchmark (1000-element list, 20k calls): **815 → 355 ms**
   (indicative single run, same environment).
2. **Unreachable-after-return rejected by the checker** (E004 + help) per block;
   a return as the last statement remains valid.
3. New tests: checker unreachable (unit + integration), post-Rc list value semantics
   (alias+sort equality). Total **84 tests** (36 unit + 48 integration).

Not created: empty arena/borrow-checker modules, reference syntax, networking,
a Cranelift heap ABI — all BLOCKED-by-design in this phase for documented reasons,
not placeholders.

## 5. Invariants (honest)

Met now: no dangling/use-after-free triggerable by Quand code
(Rc + no raw references in the language), no double destruction,
no shared mutation, the single checker prevents type confusion.
Not yet met: arena validity (no native heap yet), Arc/thread-safety,
static lifetime validation (no reference types yet), resource handles.
**No claim of full memory safety.**

## 6. Quality gates

fmt PASS · clippy `-D warnings` PASS · 84 tests PASS (vs baseline 80, +4,
0 regressions) · debug+release builds PASS · `.qd` examples PASS ·
legacy `.quand` PASS (suite) · `cargo audit/deny` **BLOCKED** (toolchain).

## 7. Known limitations & follow-up debt

- `Str(String)` still fully cloned (Rc candidate for a later stage, 35 sites).
- Structural full clones for struct/enum; Box payloads.
- TD-02 diagnostic funnel, TD-03 checker split, TD-04 versions, TD-06/07/08,
  TD-09 CI, TD-10 BLOCKED audit, TD-12 local SECURITY.md.

## 8. Git

No commit/push. This session's changes: `interp.rs`, `checker.rs`,
`tests/cli.rs` (code+tests) + the Phase 04 documents above; the rest is the pre-session
Phase 02/03 working tree. `SECURITY.md` untouched.

## 9. Next recommendation

Phase 05 (native performance) — only on instruction. Immediate candidates:
native Float expansion, a median-30 benchmark harness, `Str`→Rc if a measured
string workload demands it.
