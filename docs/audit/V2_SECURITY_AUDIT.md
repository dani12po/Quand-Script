# QUAND V2 — Security Audit (Phase 01, initial)

Date: 2026-12-15 · The complete threat-model document is the Phase 08 deliverable
(`docs/security/V2_THREAT_MODEL.md`); this document records verified initial findings.
Predecessor: `INITIAL_RISK_REGISTER.md` (R-01..R-15 still apply unless stated otherwise).

## 1. Findings verified this session

| ID | Sev | Finding | Evidence |
|---|---|---|---|
| S-01 | P1 | The only Rust `unsafe`: JIT function-pointer transmute to `fn` — safety depends on the lowering verifier; the native ABI is an attack surface if the IR is malformed/defective | `cranelift_backend.rs:612-613` |
| S-02 | P1 | The native build invokes an external C compiler (object + `native_rt.c` written to the cache dir) — path quoting/shell injection/temp-file overwrite must be audited in Phase 08 | `build.rs:286 build_native_executable` |
| S-03 | P2 | 118 `panic!/unwrap/expect` points (43 in the parser) — invalid-input paths must be proven panic-free; the existing malformed-input integration corpus helps, but no per-point audit yet | grep from this session |
| S-04 | P2 | The `random_int` builtin is not a CSPRNG (deterministic per process) — misuse risk | `interp.rs` builtin; acknowledged in existing docs |
| S-05 | P2 | ML-KEM-768 via `ml-kem 0.3.8`: upstream states it has not been independently audited; KEM ≠ signature; **not quantum-proof** | `pq.rs` header comment (honest) |
| S-06 | P2 | `cargo audit`/`cargo deny` have never been run on this machine — dependency advisories (cranelift 0.122, ml-kem 0.3.8, sha2) have not been mapped | BLOCKED status |
| S-07 | P2 | The fs capability is language-level checking (`Grants`, `quand.manifest`, default-deny), **not an OS sandbox** — symlink/traversal not yet re-audited in V2 | `interp.rs` |
| S-08 | P2 | The `.quand-cache` build cache's bundle is SHA-256-verified before use (positive); but the cache dir is locally writable — manifest-vs-bundle tampering needs a Phase 08 test | `build.rs:186-188` |
| S-09 | P3 | Diagnostic codes derived from message substrings can easily shift — low security impact, medium DX/tooling-compatibility impact | `diag.rs code_for` |

## 2. Verified positive controls

- Resource limits: source size, `MAX_TOKENS=200_000`, 64 KiB lines, parser
  expression depth, `MAX_CALL_DEPTH=512`, `MAX_STEPS=10_000_000`, 100k lists.
- Checked arithmetic; div-by-zero = runtime error, not a panic.
- Default-deny capability (`permissions: none` observed on the CLI probe).
- Local packages: checksum + lockfile verification; tamper tests exist in `tests/cli.rs`.
- Crypto integration uses libraries, with no home-grown algorithms.
- No TODO/FIXME; no secrets found in the previous audit session's name/pattern scan.
- CI uses `permissions: contents: read`.

## 3. Security-testing status

| Test | Status |
|---|---|
| Malformed corpus does not panic, fuzz smoke, fs sandbox, package/cache tamper (integration) | PASS (part of the 41 green tests) |
| `cargo audit` / `cargo deny check` | BLOCKED |
| Ongoing lexer/parser fuzzing | NOT TESTED (existing smoke tests only) |
| External C compiler invocation audit | NOT TESTED — Phase 08 |

## 4. Honesty notes

This document makes no claim of "100% safe" or "quantum-proof".
ML-KEM is a key encapsulation mechanism; trust depends on the `ml-kem` crate,
whose upstream audit status is not independent.
