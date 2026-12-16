# ADR-0003 — Reprioritization: Simple & Secure First, Native Backend Deferred

Status: accepted (2026-12-15, U01 QUAND_UPDATE_PACK stage).

## Context
Quand's goal: a simple, easy-to-remember language, secure by design — reducing the attack surface (especially via third-party packages and unrestricted system access), not merely fast. The interpreter MVP already runs and is tested (13 tests, Phase 1). The initial roadmap placed the native backend (Cranelift/LLVM) as Phase 2 immediately after the MVP.

## Options
- (a) Continue with the native backend first: codegen + benchmarks, language stays minimal.
- (b) Complete the language + security first: language core (List/for, Option/Result, struct/enum/match, Unicode strings, explicit conversions, local modules), then capability/sandbox I/O default-deny, hardening, and a safe-package foundation. The native backend is evaluated last (U02E).

## Decision
**(b). The native backend is deferred to U02E.**

## Consequences
- Performance remains interpreter-based for now — explicitly accepted; no native-speed claims.
- Keywords are constrained (maximum 20), one standard way for one thing, no implicit conversions, overflow = error, no ambient authority (U00 principle) must be proven through tests before being exported to the ecosystem.
- New binding order: U02A (language) → U02B (capability) → U02C (hardening) → U02D (safe packages) → U02E (Cranelift vs LLVM evaluation + backend ADR) → U03 final check. The roadmap is updated accordingly.
- Risk: the language may harden before the backend tests the feasibility of some features — mitigated by limiting U02A to core features already planned in the Phase 3–4 spec/roadmap, without adding keywords absent an ADR.

## Rejected alternative
(a) — speed/codegen does not answer the main problem (security and simplicity), and building a backend on top of incomplete language semantics risks repeating the design. Moreover, the audit machine lacks LLVM/clang (see ADR-0002), so a native-first path also adds toolchain risk.
