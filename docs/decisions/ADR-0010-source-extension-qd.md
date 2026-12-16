# ADR-0010 — Canonical Source Extension `.qd`

- Status: **Accepted** (V2 Phase 02, 2026-12-15)
- Context: Phase 01 audit — 0 `.qd` files, 47 hardcoded `.quand` occurrences in Rust.

## Decision

1. `.qd` is the canonical source extension for Quand Script (new projects, examples,
   templates, main documentation, CLI help).
2. `.quand` is a legacy extension that remains fully supported during the
   transition period; its use triggers one deprecation warning per file to stderr.
3. Deterministic module resolution: `.qd` if only it exists; `.quand`
   fallback if only it exists; **both present = ambiguity error**
   (no silent selection / filesystem ordering).
4. One centralized policy source: `crates/quand/src/ext.rs`.
5. Metadata/artifacts are **not** renamed: `.quand-cache/`, `.quand/packages/`,
   `quand.manifest`, `quand.pkg`, `.qbuild`.

## Consequences

- Positive: consistent new default; existing projects unbroken; ambiguous behavior
  explicit and tested; build cache automatically invalidated because the extension path
  is part of the cache key.
- Negative/debt: the legacy warning adds stderr noise for existing projects
  (mitigated: one per file, stderr only); existing test fixtures remain `.quand`
  as compatibility coverage.

## Rejected alternatives

- Silently choosing `.qd` when both are present: hides project errors.
- Removing `.quand` support immediately: breaks existing projects without migration.
- Renaming caches/metadata: churn without benefit; not a source extension.
