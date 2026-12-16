# Migration Guide — `.quand` → `.qd`

## Why `.qd` became the primary extension

`.qd` is Quand Script's official canonical extension starting with V2 Phase 02:
short, consistent with the language/CLI name (`quand`), and now the default
for new projects, official examples, and `quand new`. This is decision ADR-0010.

## What changed

- New projects from `quand new` produce `main.qd`.
- Official examples (`examples/`, `bench/`) and CI use `.qd`.
- CLI help displays `<file.qd>`.
- The import/build resolver recognises `.qd` first (see the ambiguity rule below).
- Entry-extension validation: files other than `.qd`/`.quand`/`.qbuild` are rejected
  with a clear message.

## What did NOT change

- Quand source contents/syntax — there is no language change.
- Import names: `import utils` stays `import utils` (the extension is not written).
- Compatibility: `.quand` still works fully (with a stderr warning).
- Metadata: `.quand-cache/`, `.quand/packages/`, `quand.manifest`,
  `quand.pkg`, `.qbuild` keep their names.
- Existing packages (manifest + lockfile) are still verified as before.
- Native-backend limits are unchanged (Int/Bool subset).

## Running a `.qd` file

```bash
quand run main.qd
quand check main.qd
quand fmt main.qd
quand build main.qd
quand test main.qd
```

## Running an existing `.quand` file

Exactly the same; the program runs normally and the CLI prints one deprecation warning line
to stderr. Your program's stdout stays clean.

## Converting an existing project (manual, optional, at any time)

1. Rename the files: `main.quand` → `main.qd`, etc. File contents do not need to change.
2. Rename imported modules the same way. An `import x` statement does not change.
3. If your project folder has both `x.qd` **and** `x.quand` for the same module:
   delete one of them — having both is an ambiguity error (deliberate,
   so that no silent choice is made).
4. Update external references (CI scripts, Makefile, editor associations)
   from `.quand` to `.qd` where present.

The manual change required: **file renaming only** (plus references in
your external tooling). There is no source-code change.

## Build & cache

Renaming `.quand` → `.qd` changes the relative path in the build cache key, so
the next build automatically cache-misses and rebuilds correctly (no
cache collision, no manual cache-version bump needed). Existing `.qbuild` files
can still be run (`quand run app.qbuild`).

## Frequently asked questions

- **Is `.quand` no longer supported?** No. Legacy is fully supported;
  discontinuation would only happen with a separate future decision.
- **Are all native features now available for `.qd`?** No.
  The extension does not change native-backend limits (Int/Bool subset).
- **Does an import need to write `.qd`?** No, the existing import pattern stays.
