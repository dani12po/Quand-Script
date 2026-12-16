# Quand Security Strategy

Status: strategy. Actual foundation: language-level default-deny fs capability
(not OS sandbox), resource limits, coded diagnostics, checksum-verified
local packages, ML-KEM-768 via library (KEM, not signature;
upstream not yet independently audited). `cargo audit/deny`: repeatedly
**BLOCKED** on the development toolchain — operational priority Phase 08/11.

## Principles

1. Secure by default: no grant, no fs/time/random — and later no
   network/process. Every new grant = security ADR + bypass test.
2. Untrusted input (Quand source, packages, cache) is never trusted:
   parser/lexer limits, cache/package hash verification, resolver containment.
3. Crypto only from maintained libraries & published standards (currently FIPS 203
   ML-KEM); **no homegrown algorithms**; no claims of
   quantum-proof / 100% safe.
4. Rust `unsafe` minimal and justified (currently one JIT transmute
   behind the IR verifier).
5. Supply chain: lockfile retained, package checksums, reproducible build;
   package signing & registry trust = Phase 07 with dedicated design.

## Phased path

| Phase | Item |
|---|---|
| 06 | Network grant design (`net:`) + URL/host validation; `random` labelled non-CSPRNG; document language-level vs OS sandbox difference |
| 07 | Package/resolver integrity: traversal/symlink/atomic install/signing design |
| 08 | Full threat model, external C compiler invocation audit (native build), continuous fuzzing, green cargo audit/deny (or recorded BLOCKED) |
| 11 | Final security audit + cross-platform + release hygiene |

## Honestly stated limitations

Capability manifest is **not** an OS sandbox: Quand process still runs with
OS user privileges. Interpreter does not guarantee isolation from host beyond grants
at language level. Any claim in README/documents must respect this boundary.
