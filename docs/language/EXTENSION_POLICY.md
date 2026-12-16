# Quand Script — Extension Policy

## Canonical extension: `.qd`

All new projects, official examples, generator templates (`quand new`), and
primary documentation use **`.qd`**:

```bash
quand new my_app          # menghasilkan main.qd
quand run main.qd
quand check main.qd
quand fmt main.qd
quand build main.qd
```

## Legacy extension: `.quand` (fully supported during the transition)

Existing `.quand` files can still be checked, run, built, formatted, and
tested. There is no removal planned in Phase 02 V2; discontinuation will
only happen with a separate owner decision.

When a legacy file is used, the CLI prints **one warning per file** to
**stderr** (program stdout is never contaminated):

```text
warning: 'main.quand' uses the legacy .quand extension; rename it to .qd (still supported)
```

A warning is not an error and does not change the exit code.

## Module resolution

`import util` searches, deterministically:

1. `util.qd` — canonical, used if only this file exists.
2. `util.quand` — legacy fallback, used if only this file exists.
3. **Both exist → ambiguity error.** The CLI does not silently choose:

```text
error: ambiguous module 'util': both '.../util.qd' and '.../util.quand' exist; remove one of them
```

This policy is the same in the interpreter loader, the build-system dependency scanner,
and the formatter/test-runner (single implementation: `crates/quand/src/ext.rs`).

## Entry files

CLI entry files must have the extension `.qd`, `.quand`, or a `.qbuild` bundle.
Another extension produces a clear error:

```text
error[E004]: unsupported source extension for 'prog.txt' (expected .qd or .quand)
```

Classification uses the final path extension exactly — `foo.qd.txt`
is not recognised as Quand source.

## What does NOT change

The following names are not source extensions and **are not replaced**:

- `.quand-cache/` (build cache), `.quand/packages/` (local package installation)
- `quand.manifest`, `quand.pkg`, package lockfile
- `.qbuild` artifacts and build-output executables

## Migrating an existing project

Simply rename the files (source contents do not change, import names do not change):

```bash
mv main.quand main.qd
mv utils.quand utils.qd
```

Complete guide: `docs/migrations/QUAND_TO_QD.md`. Architecture decision:
`docs/decisions/ADR-0010-source-extension-qd.md`.
