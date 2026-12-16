# QUAND V2 — Extension Migration Inventory (Phase 02)

Date: 2026-12-15 · Baseline: `ecc9386` · Method: thorough grep of tracked files, classification per function (not blind mass replacement).

## 1. Reference counts before migration

| Area | `.quand` refs | Main category |
|---|---:|---|
| Non-test Rust source (`crates/quand/src`) | 17 | import resolver, `quand new`, help text, cache/packages metadata |
| `tests/cli.rs` | 30 | Integration fixtures (mostly retained as legacy coverage) |
| **Total Rust** | **47** | |
| Tracked Docs/CI/README (outside `docs/audit/`) | 36 | README 14, specification 5, ADR-0004 4, CI 3, BENCHMARKS 2, next-gen-arch 2, performance 3, overview 1, ADR-0001 1, stdlib 1 |
| Source files | 0 `.qd` / 9 `.quand` | examples 7 + bench 2 |

Key locations before migration: `build.rs:66` (dep resolver), `main.rs:103`
(import resolver), `main.rs:283,290` (`quand new` + README template),
`main.rs:28-37` (usage), `ci.yml:16-18` (examples).

## 2. Classification & handling

| Category | Location | Phase 02 handling |
|---|---|---|
| Module/import resolution | `main.rs:103`, `build.rs:66` | **Changed**: via `ext::resolve_module` (`.qd` canonical, `.quand` fallback, both present = ambiguity error) |
| CLI entry (check/run/test) | `main.rs compile()` | **Changed**: `ext::validate_entry` — `.qd`/`.quand`/`.qbuild` accepted; anything else = a clear error; legacy = an stderr warning |
| Formatter entry | `main.rs fmt` | **Changed**: same validation + warning |
| Build entry & graph | `build.rs build()/visit()` | **Changed**: entry validation; deps via the centralized resolver |
| Project generator | `main.rs cmd_new` | **Changed**: generates `main.qd` |
| Help/usage | `main.rs usage()` | **Changed**: `<file.qd>` |
| Examples & bench | `examples/`, `bench/` | **Changed**: `git mv` of 9 files to `.qd`; example-to-example imports (`withmod`→`util`) keep their names |
| CI | `.github/workflows/ci.yml` | **Changed**: runs `examples/*.qd` |
| Main docs | README, `docs/language/*`, architecture overview, BENCHMARKS, performance | **Changed**: `.quand` → `.qd` |
| Old test fixtures | `tests/cli.rs` (30 points) | **Retained** as legacy-path coverage; new `.qd` fixtures added |
| Metadata (NOT a source extension) | `.quand-cache/` (`build.rs`), `.quand/packages` (`main.rs`, `pkg.rs:87`) | **Retained**: cache/dir names unchanged |
| Internal temp files | `interp.rs:785` prefix `.quand-tmp-` | **Retained**: internal temporary-file name |
| Historical records | `docs/audit/*`, ADR-0001, ADR-0004, next-generation-architecture | **Retained** as-is (historical notes) |

## 3. `.quand` references deliberately retained (after migration)

- Non-test Rust: 8 points — all metadata/internal (`build.rs` cache ×2,
  `interp.rs` temp ×1, `main.rs` `.quand/packages` + `.quand-cache` help ×4,
  `pkg.rs` dir skip ×1).
- `tests/cli.rs`: 39 legacy fixture points (regression coverage) + the `{MAIN}`
  helper is now extension-aware.
- Historical documents: ADR-0001/0004, pre-V2 audit, next-generation-architecture.

## 4. Compatibility risks & mitigations

| Risk | Mitigation |
|---|---|
| Existing `.quand` projects fail | Resolver fallback + legacy entries accepted; warning on stderr only |
| Silent choice when both files exist | Deterministic ambiguity error (unit + integration tests) |
| Stale cache after a rename | The cache key includes the extended relative path → rename = miss + automatic rebuild; no cache-version bump needed |
| `.qbuild` bundles rejected along with them | `validate_entry` accepts `.qbuild` as an entry (not a module) |
| Substring false positives (`x.qd.txt`) | Classification via exact `Path::extension()` (unit tests) |
| Path traversal via module names | The existing canonicalize containment check is kept intact in both resolvers |
| Warnings polluting stdout | Warnings via `eprintln!` only; integration tests assert clean stdout |
