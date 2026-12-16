# QUAND SCRIPT

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

### Expressive syntax. Strict typing. Native compilation.*

**Quand is a statically typed programming language with Python-inspired
syntax and a Rust-powered toolchain** — compiler, interpreter, formatter,
build system, SDK manager, and a transactional installer with signed
release-metadata verification, in one developer-focused package.

Quand is being developed toward a complete, secure, cross-platform language
platform. The vision is not fully implemented yet, and this README says so
wherever it matters: every capability below is labelled by its actual,
verified status.

[Documentation](docs/getting-started/README.md) ·
[Installation](docs/installation/README.md) ·
[Examples](examples/hello.qd) ·
[Architecture](docs/architecture/overview.md) ·
[Security](SECURITY.md)

<sup>*Native compilation currently covers an `Int`/`Bool` value subset (plus
value-less functions); everything else runs on the interpreter or IR
interpreter. See [Current limitations](#current-limitations).</sup>

---

## Table of contents

- [What is Quand?](#what-is-quand)
- [Capability overview](#capability-overview)
- [Why Quand?](#why-quand)
- [Language features](#language-features)
- [Architecture](#architecture)
- [Installation](#installation)
- [Quick start](#quick-start)
- [CLI reference](#cli-reference)
- [Compiler and runtime](#compiler-and-runtime)
- [Security and trust model](#security-and-trust-model)
- [Current limitations](#current-limitations)
- [Documentation](#documentation)
- [Development](#development)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

---

## What is Quand?

Quand Script is a statically typed programming language whose syntax borrows
Python's indentation-based readability, implemented end-to-end in Rust.

- **Canonical source extension `.qd`.** Legacy `.quand` files remain runnable
  with a deprecation warning; see the
  [extension policy](docs/language/EXTENSION_POLICY.md).
- **Three execution paths.** Programs run on the tree-walking interpreter by
  default, on the IR interpreter, or — for the supported subset — on a
  Cranelift native backend (JIT/AOT).
- **Toolchain included.** Formatting, checking with coded diagnostics,
  testing, building with a content cache, local packages, SDK management,
  and transactional installation ship in one CLI: `quand`.
- **Secure by construction.** Default-deny filesystem capabilities,
  bounds-checked operations, resource limits, checksum-verified packages,
  and signed release metadata for official installs — fail-closed when trust
  is not configured.

## Capability overview

| Area | Capability | Status |
|---|---|---|
| Language frontend | Lexer, parser, AST, formatter | ✅ Implemented |
| Type system | Static typing, no implicit conversions, coded diagnostics | ✅ Implemented |
| Interpreter | Default execution backend | ✅ Implemented |
| IR + IR interpreter | Verified IR with its own checker | ✅ Implemented |
| Cranelift backend | Native JIT/AOT for the `Int`/`Bool` subset | ⚠️ Limited subset |
| Build system | Import graph, SHA-256 content cache, `.qbuild` bundles | ✅ Implemented |
| Local packages | `quand.pkg` + lockfile, checksum-verified | ✅ Implemented |
| Installer | Transactional install, rollback, version switching | ✅ Implemented (offline) |
| SDK | Packaging, `sdk verify/list/path/doctor` | ✅ Implemented |
| Signed releases | Signed metadata verification, anti-rollback | 🧪 Implemented, not yet provisioned |
| Cross-platform CI | Windows/Linux/macOS matrices configured | ⏳ Awaiting first green run |

## Why Quand?

- **Explicit over implicit.** Strict static typing with no implicit
  conversions; `mut` is a declaration, not an afterthought.
- **Predictable execution.** Resource limits (expression/call depth, step
  budgets), bounds-checked indexing, and no ambient authority.
- **Local-first tooling.** `quand new`, `run`, `test`, `fmt`, and `build`
  work fully offline against local files.
- **Native direction, honest scope.** The Cranelift backend covers a small,
  explicitly rejected-elsewhere subset today and grows by evidence, not by
  assertion.
- **Verifiable distribution.** Packages are checksum-verified; official SDK
  installs additionally verify signed metadata, freshness, and sequence
  monotonicity before anything is activated.
- **Rust-powered implementation.** The compiler and installer are written in
  Rust (Cranelift for code generation, Ed25519 for signatures, ML-KEM-768
  under evaluation for key encapsulation).

## Language features

<details>
<summary><b>Types, functions, and control flow</b></summary>

Core types: `Int`, `Float`, `Bool`, `String`, `Unit`, `List[T]`,
`Option[T]`, `Result[T, E]`, structs, and enums. Functions are statically
typed with explicit returns:

```qd
fn fib(n: Int) -> Int:
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)

fn main():
    print(fib(15))
```

</details>

<details>
<summary><b>Structs, enums, and pattern matching</b></summary>

```qd
struct Point:
    x: Int
    y: Int

enum Shape:
    Circle(Int)
    Square(Int)
    Empty

fn area(s: Shape) -> Int:
    match s:
        Circle(r):
            return r * r * 3
        Square(a):
            return a * a
        Empty:
            return 0
```

Result-style error handling composes naturally: `match to_int(s):` with
`Ok(v)` / `Err(e)` arms, as in [`examples/core.qd`](examples/core.qd).

</details>

<details>
<summary><b>Collections and iteration</b></summary>

```qd
fn sum_all(nums: List[Int]) -> Int:
    mut total: Int = 0
    for n in nums:
        total = total + n
    return total

fn main():
    let nums: List[Int] = [10, 20, 12]
    print(sum_all(nums))
    print(nums[1])
    print(len(nums))
```

All indexing is bounds-checked; heterogeneous lists are type errors.

</details>

<details>
<summary><b>Modules and filesystem capabilities</b></summary>

Local modules import by path with cycle detection. Filesystem access is a
language-level capability, **default-deny**, granted per project in
`quand.manifest` (e.g. `# read: data`). This is a runtime permissions
check, **not** an OS sandbox — programs run with the host process's
privileges. Ambiguous entries (`main.qd` and `main.quand` side by side) are
an explicit error.

</details>

## Architecture

```mermaid
flowchart TD
    SRC["Quand source (.qd)"] --> LEX["Lexer"]
    LEX --> PAR["Parser"]
    PAR --> AST["AST"]
    AST -->|Type checker| CHK{"Types &<br/>diagnostics"}
    CHK --> INT["Interpreter (default)"]
    CHK --> IR["IR (verified)"]
    IR --> IRI["IR interpreter"]
    IR --> LOW["Lowering"]
    LOW --> NAT["Cranelift native backend<br/>(Int/Bool subset)"]
```

Around the compiler: the SDK packagers (`scripts/package-sdk.*`), the
transactional installer (staging → re-verify → atomic activation, with
rollback), and the trust layer that verifies signed metadata before any
official install. Details: [Compiler architecture](docs/architecture/compiler.md) ·
[Architecture overview](docs/architecture/overview.md).

## Installation

**Today (available now): build from source or install an offline SDK package.**

```bash
# Build from source (requires a Rust toolchain)
cargo build --release

# Or install a pre-packaged SDK offline
quand sdk verify <sdk-dir>
quand install --from <sdk-dir>        # or: quand install --from-zip <sdk.zip>
quand doctor                          # verify the installation
quand list                            # see installed versions
```

Requirements: none beyond unpacking the package — no Rust toolchain, no Git,
no account. The installer is transactional: it stages, re-verifies checksums,
switches the active version atomically, and can roll back on failure.

```bash
quand use <version>                   # switch active version
quand rollback                        # back to the most recently installed previous version
quand update --from <newer-sdk-dir>   # offline update (unsigned warning applies)
quand uninstall <version>             # remove a version
```

**Official signed installation is not available yet.** When the production
trust ceremony and endpoint exist, `quand install` / `quand update` will use
them (via `QUAND_RELEASE_BASE`); until then both fail closed with guidance.
Full details: [Installation](docs/installation/README.md).

## Quick start

```bash
quand --version
quand new hello-world
cd hello-world
quand run main.qd
quand test main.qd
quand build main.qd
```

[`examples/hello.qd`](examples/hello.qd) is the smallest complete program:

```qd
fn greet(name: String) -> String:
    return "Hello, " + name

fn main():
    let user: String = "Developer"
    print(greet(user))
```

```bash
quand run examples/hello.qd   # -> Hello, Developer
```

More samples: [`examples/fib.qd`](examples/fib.qd),
[`examples/list.qd`](examples/list.qd), [`examples/core.qd`](examples/core.qd).

## CLI reference

| Command | Description |
|---|---|
| `quand version` | Print toolchain version |
| `quand check <file.qd>` | Type-check without running |
| `quand run <file.qd>` | Run a program (interpreter by default) |
| `quand test <file.qd>` | Run `test_*` functions (or `main`) |
| `quand fmt [--check] <file.qd>` | Format source in place |
| `quand new <name> [--template cli\|library]` | Scaffold a project |
| `quand explain <E0xx>` | Explain a diagnostic code |
| `quand build [--profile dev\|release] [-o out.qbuild] <file.qd>` | Build a bundle/executable |
| `quand clean <file-or-dir>` | Remove `.quand-cache` |
| `quand install <folder>` | Install a local package into `.quand/packages` |
| `quand verify <folder>` | Verify package integrity against its lockfile |
| `quand sdk info\|doctor\|list\|path\|verify` | SDK information and diagnostics |
| `quand install --from <sdk-dir>` | Install SDK from a local package directory |
| `quand install --from-zip <zip>` | Install SDK from a local ZIP (streamed, bounded) |
| `quand install --url <base-url>` | Install via the signed official channel |
| `quand list` · `quand use <version>` · `quand rollback` | Manage installed versions |
| `quand update [--from <sdk-dir>\|--url <base-url>\|--check]` | Update or inspect channel status |
| `quand uninstall <version>` | Remove an installed SDK version |
| `quand doctor` | Diagnose the SDK installation |

Bare `quand install`/`quand update` use `$QUAND_RELEASE_BASE` when set and
fail closed otherwise.

## Compiler and runtime

- **Frontend:** indentation-based lexer, recursive-descent parser, strict
  type checker with coded diagnostics (`E001`…). Formatter included.
- **Interpreter:** default backend; full language coverage.
- **IR:** verified intermediate representation with its own checker and
  interpreter; the native backend lowers from the same IR.
- **Native backend:** Cranelift JIT/AOT for the supported subset —
  `Int`/`Bool` values and value-less functions. Anything outside the subset
  is rejected explicitly at lowering time (no silent fallback).
- **Build & cache:** import-graph builds with a SHA-256 content cache and
  `.qbuild` bundles.
- **Standard library:** embedded builtins (`print`, `len`, conversions, text
  helpers, `fs_read`/`fs_write` capability-gated, `time_now`, `random_int`
  — not a CSPRNG — and ML-KEM-768 KEM helpers). Separate std modules are
  planned, not shipped.
- **SDK:** packaging scripts produce versioned SDK directories with
  manifests and checksums; `quand sdk verify` checks them independently.

## Security and trust model

- **Capabilities, default-deny.** Filesystem access requires explicit
  manifest grants. This is a language-level runtime check, **not** an OS
  sandbox.
- **Checksum-verified packages.** Local packages and SDKs are verified
  against SHA-256 lockfiles/manifests before activation.
- **Transactional installer.** Staged, re-verified, atomically activated
  installs with rollback; ZIP extraction enforces entry-count, decompressed
  size, duplicate/collision, traversal, and symlink limits while streaming.
- **Signed metadata (implemented, not yet provisioned).** Official installs
  verify Ed25519-signed release metadata and manifests — delegation windows,
  revocation, expiry, and anti-rollback sequences — and fail closed when no
  trust root is configured. **Production trust root: NOT configured.**
- **Cryptography in use:** Ed25519 signatures, SHA-256, and ML-KEM-768
  (FIPS 203 key encapsulation via the upstream `ml-kem` crate; experimental,
  **not** a signature scheme in Quand today, and not independently audited).
- No claim of 100% security or quantum-proof protection is made.

See [SECURITY.md](SECURITY.md) for reporting and scope.

## Current limitations

- **Status: Level 2 — Locally Verified.** Full local gates pass on Windows
  x86_64. Linux, macOS, and ARM64 are **not yet natively verified**;
  GitHub Actions has not yet executed successfully (account billing).
- Native backend: `Int`/`Bool` values and value-less functions only —
  everything else is explicitly rejected at lowering (listed above).
- No ownership/borrowing system, no async, no LSP, no debugger, no web
  framework.
- `random_int` is not a CSPRNG. ML-KEM-768 support is experimental.
- Power-loss durability of installs is not proven (process-crash recovery
  is); official signed releases do not exist yet.

## Documentation

- [Getting started](docs/getting-started/README.md)
- [Installation](docs/installation/README.md)
- [Language specification](docs/language/specification.md) ·
  [Cheatsheet](docs/language/cheatsheet.md) ·
  [Extension policy](docs/language/EXTENSION_POLICY.md)
- [Architecture overview](docs/architecture/overview.md) ·
  [Compiler architecture](docs/architecture/compiler.md)
- [SDK architecture](docs/sdk/QUAND_SDK_ARCHITECTURE.md)
- [Troubleshooting](docs/troubleshooting/README.md)
- [Activation gate](docs/production/REPOSITORY_ACTIVATION_GATE.md) — what
  evidence each readiness level requires

## Development

Requirements: Rust toolchain (edition 2021).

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

`cargo test` runs the full unit + integration suite (lexer, parser, checker,
IR, backends, installer, trust, certification harness). Note that
`quand doctor` reporting a BLOCKED trust root is expected until production
provisioning — it is not a build failure.

## Roadmap

- **Done:** language core, interpreter/IR/native-subset backends, CLI + SDK
  management, transactional installer with rollback, signed-metadata
  verification, certification harness, reproducible local builds.
- **In progress:** first fully green native CI matrix (Windows/Linux/macOS),
  PowerShell 7 and Bash runtime validation, CycloneDX SBOM in the release
  pipeline (structurally validated locally; official schema validation
  pending a validator in CI).
- **Planned:** production trust ceremony and signing service, official
  signed releases via a dedicated endpoint, expanded native-backend
  coverage, and a module-based standard library.

## Contributing

Open an issue describing your change before large work, keep changes focused,
and include regression tests for behavior changes. Run the full Development
checks above before submitting a pull request. For security-sensitive
changes (installer, trust, cryptography), please see
[SECURITY.md](SECURITY.md) first. By contributing, you agree your
contributions are licensed under the project's MIT License.

## License

Licensed under the MIT License. See [LICENSE](LICENSE).
