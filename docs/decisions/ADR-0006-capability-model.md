# ADR-0006 — Capability Model & Manifest (V03)

## Context
The MVP interpreter has no system access. V03 adds fs/time/random without ambient authority: default deny, explicit permissions per project.

## Decision
- **Manifest** `quand.manifest` in the main program folder: lines `read: <path>`, `write: <path>`, `time`, `random`; `#` comments. No manifest = no permission. A corrupt manifest = an error before run.
- **Before run**, the CLI prints the effective permissions to stderr (`quand: permissions: ...`) and logs each grant/deny per operation to stderr (without file contents/secrets).
- **API**: `fs_read(path) -> Result[String,String]`, `fs_write(path, content) -> Result[Bool,String]`, `time_now() -> Result[Int,String]`, `random_int(bound) -> Result[Int,String]`. A permission failure is an `Err` value the program can `match`, not a crash.
- **Containment**: permission roots are canonicalized at load; the target path is canonicalized (read) or its nearest ancestor is canonicalized and the remaining components joined (write, parent may not exist yet). Symlink escape is detected because canonicalization resolves symlinks before the `starts_with` comparison. A 1 MiB read/write size limit applies. Writes are atomic-ish: a temporary file in the destination folder, then rename (deleting the old destination before rename on Windows leaves a small TOCTOU window — residual risk noted).
- **This is not an OS sandbox.** This is a check at the language/runtime level against a cooperative program; a malicious program still runs with the host process's rights. OS isolation is follow-up work (see network/sandbox docs).

## Consequences
- A program needing fs without a manifest always gets `Err("permission denied...")` — tested (fs_sandbox_allowlist_and_traversal).
- `random_int` is a **deterministic per-process xorshift64* — NOT a CSPRNG**, for non-security use only (testing/games). Using it for keys/tokens/nonces is prohibited by the spec. Secure randomness awaits a tested library (a separate dependency decision).

## Rejected alternatives
- Global permission via a one-off CLI flag: easily forgotten/silently inherited by wrapper scripts.
- An interactive prompt per operation: cannot be reproduced/ignored in CI.
