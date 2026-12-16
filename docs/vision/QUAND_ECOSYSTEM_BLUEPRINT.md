# Quand Ecosystem Blueprint

One integrated ecosystem: **Language → Compiler → Runtime → Stdlib → Package
Manager → Framework → Developer Tools → Production**.

## Layers & dependencies

```text
Developer tools (fmt/lint/check/test/doc/bench, LSP, debugger)   [Phase 10]
        |
Quand Framework (routing/SSR/dev-server/API)                     [Phase 09]
        |
Package Manager (manifest/lockfile/resolver/registry/cache)      [Phase 07]
        |
Standard Library (core/collections/io/fs/net/http/json/...)      [Phase 06]
        |
Runtime (executor, capability grants, resource limits)           [Phase 06/08]
        |
Compiler (lexer/parser/checker/IR/native, diagnostics)           [Phase 03/05]
        |
Language (syntax, types, modules, memory)                        [Phase 04]
```

Dependency rule: upper layers must not circumvent lower layers
(e.g. framework must not bypass capabilities; tooling uses the same
compiler pipeline, not a second parser).

## Locked conventions (do not change without an ADR)

- Canonical extension `.qd`; legacy `.quand` supported + stderr warning.
- Metadata unchanged: `.quand-cache/`, `.quand/packages/`, `quand.manifest`,
  `quand.pkg`, lockfile, `.qbuild` artifact.
- Native subset rejects explicitly; no silent fallback.
- Capability default-deny; no claims of OS sandbox / quantum-proof.
- No new Rust dependencies without technical justification + audit.

## Namespace identity

- CLI: `quand`; Rust package/crate: `quand`.
- Official framework: trade name to be decided by the owner before Phase 09
  (temporarily referred to as "Quand Framework" in design documents).
- Registry: domain/namespace not yet decided (Phase 07).
