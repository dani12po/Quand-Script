# Quand

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**A modern programming language and developer toolchain for native software — accessible, productive, and secure by design.**

Quand Script is a statically typed language with a complete toolchain
implemented in Rust: compiler, interpreter, native backend subset, formatter,
build system, SDK management, and a transactional installer with signed
release-metadata verification. It aims to make native development feel as
direct as scripting — while keeping strong typing, explicit capabilities, and
verifiable distribution at its core.

> **Current status — read this first:** Quand 0.2.0 is **Locally Verified
> (Level 2)**. Local regression gates and clean-directory install/run cycles
> pass on Windows x86_64. Linux, macOS, ARM64, and PowerShell 7 / Bash
> runtime validation are **pending native CI**, the production trust root is
> **not yet provisioned**, and there is **no official signed release yet**.
> Current release-candidate artifacts are unsigned and are not official
> production releases. See [Project status](#project-status).

## Why Quand?

- **Developer productivity first.** One toolchain covers scaffolding,
  checking, formatting, testing, building, packing, installing, and updating.
- **Strong typing with clear diagnostics.** Strict types, no implicit
  conversions, and coded diagnostics (`E001`, `E003`, …) explained by
  `quand explain`.
- **Native ambitions, honest scope.** A Cranelift native backend exists today
  for `Int`/`Bool` values (plus value-less `Unit`-returning functions);
  everything else runs on the interpreter/IR
  interpreter — rejected explicitly at lowering time, never silently.
- **Security as architecture, not an afterthought.** Default-deny
  capabilities, bounds-checked operations, resource limits, transactional
  installation with rollback, and signed release metadata with
  anti-rollback — designed in, and fail-closed when trust is not configured.
- **Cross-platform by design.** Windows, Linux, and macOS are first-class
  targets in the build and certification matrix; platform claims follow
  native evidence only (see status above).

## Features

| Area | What ships today |
|---|---|
| Language | Static typing (`Int`, `Float`, `Bool`, `String`, `Unit`, `List[T]`, `Option[T]`, `Result[T, E]`, structs, enums, `match`), local modules/imports with cycle detection |
| Source format | Canonical `.qd`; legacy `.quand` still runs with a deprecation warning |
| Compiler | Lexer → parser → type checker → interpreter / IR interpreter / Cranelift native subset, plus formatter and `explain` for diagnostic codes |
| CLI | `run`, `check`, `test`, `fmt`, `new`, `build`, `clean`, `explain` |
| SDK | `sdk info/doctor/list/path/verify`, offline SDK packaging and installation |
| Installer | Transactional install with staging, integrity re-verification, locking, rollback, `update`/`uninstall`, and a signed official-channel path |
| Trust | Ed25519-signed release metadata, delegation windows, revocation, freshness and anti-rollback checks (production root not yet provisioned) |
| Developer tools | `doctor` diagnostics, test runner (`test_*` functions), checksum-verified local packages |

## Quick start

**Build from source** (Rust toolchain, edition 2021):

```bash
cargo build --release
```

**Create and run your first program:**

```bash
quand new hello-world
quand run hello-world/main.qd
quand test hello-world/main.qd
quand build hello-world/main.qd
```

**Install an SDK package (offline, available today):**

```bash
quand sdk verify <sdk-dir>
quand install --from <sdk-dir>
quand doctor
quand list
quand rollback                     # switch back to the previous installed version
```

Signed one-command installation (`quand install` / `quand update` against the
official endpoint) is **not available yet** — those commands fail closed until
the production trust ceremony and endpoint exist. See
[Installation](docs/installation/README.md).

## Example

From [`examples/hello.qd`](examples/hello.qd) — run it with
`quand run examples/hello.qd`:

```qd
fn greet(name: String) -> String:
    return "Hello, " + name

fn main():
    let user: String = "Developer"
    print(greet(user))
```

Output:

```text
Hello, Developer
```

More runnable samples live in [`examples/`](examples/): `fib.qd`, `loop.qd`,
`list.qd`, `core.qd`, `withmod.qd`, `util.qd`.

## Project status

**Development status: Level 2 — Locally Verified**

- ✅ Full local regression gates pass (format, clippy, test suite, release
  build, dependency/license audits) on Windows x86_64.
- ✅ SDK packaging, installation, project creation, execution, update
  refusal, rollback-by-reinstall, and uninstall verified clean-room style.
- ⏳ Linux, macOS, and ARM64: toolchains and CI matrices are prepared, but
  native execution evidence is pending.
- ⏳ GitHub Actions has not yet executed successfully (account/billing
  verification pending with the owner); YAML validity is not CI evidence.
- ⏳ Production trust-root provisioning and the signing ceremony are not
  complete; trust root is intentionally empty and installs fail closed.
- ⏳ No official signed production release exists. Unsigned RC artifacts are
  for internal validation only.

## Architecture

```text
Quand source (.qd)
  -> Lexer -> Parser -> AST -> Type checker
       -> Interpreter (default)
       -> IR -> IR interpreter
       -> Lowering -> Cranelift native backend (JIT / AOT, subset)
```

Around the compiler sit the SDK packaging scripts, the transactional
installer (staging → verify → atomic switch → rollback), and the trust layer
that verifies signed release metadata before any official install. Details:
[Compiler architecture](docs/architecture/compiler.md) ·
[Architecture overview](docs/architecture/overview.md) ·
[Language specification](docs/language/specification.md)

## Documentation

- [Getting started](docs/getting-started/README.md) — first project in minutes
- [Installation](docs/installation/README.md) — SDK install, updates, env vars
- [Language specification](docs/language/specification.md) and
  [cheatsheet](docs/language/cheatsheet.md)
- [Extension policy (.qd / .quand)](docs/language/EXTENSION_POLICY.md)
- [Troubleshooting](docs/troubleshooting/README.md)
- [Architecture](docs/architecture/overview.md) ·
  [SDK docs](docs/sdk/QUAND_SDK_ARCHITECTURE.md)
- [Activation gate](docs/production/REPOSITORY_ACTIVATION_GATE.md) — what
  evidence each readiness level requires

## Development

```bash
git clone https://github.com/dani12po/Quand-Script.git
cd Quand-Script
cargo build --release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit
cargo deny check
```

Before proposing changes, run the full gate set above and make sure
`quand doctor` behavior for your platform is understood (trust root BLOCKED
is expected until provisioning — see status).

## Security

Quand programs run with default-deny capabilities declared per project
(`quand.manifest`); this is a language-level check, **not** an OS sandbox.
Packages and SDKs are checksum-verified; official installs additionally
require signed release metadata and fail closed without it. ML-KEM-768
(FIPS 203) is available via the upstream `ml-kem` crate for key
encapsulation — it is not a signature scheme in Quand today.

Please report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md) — do not open public issues with exploitation
details.

## Roadmap

- **Done:** language core, interpreter/IR/native-subset backends, CLI + SDK
  management, transactional installer, signed-metadata verification,
  certification harness, reproducible local builds.
- **In progress:** native CI evidence (Windows/Linux/macOS), PowerShell 7 and
  Bash runtime validation, CycloneDX SBOM in the release pipeline.
- **Planned:** production trust ceremony and signing service, official
  signed releases and endpoint, expanded native-backend coverage, broader
  standard library.

## Contributing

Open an issue describing your change before large work, keep changes focused,
and include regression tests for behavior changes. Run the full Development
checks above before submitting a pull request. By contributing, you agree
your contributions are licensed under the project's MIT License.

## License

Licensed under the MIT License. See [LICENSE](LICENSE).
