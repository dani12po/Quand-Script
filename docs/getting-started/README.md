# Getting started with Quand

Quand is a small language toolchain (`quand`, canonical extension `.qd`;
legacy `.quand` files still run). This quickstart uses only commands that
ship in the current build.

## 1. Check your installation

```text
quand --version     -> quand 0.2.0
quand doctor        -> installation diagnostics (see note below)
quand sdk info      -> compiler/SDK/platform info
```

`quand doctor` exits nonzero while the production trust root is not
provisioned (`[BLOCKED] trust root`). That is expected today: official
signed installs are not available yet, and the doctor says so explicitly
instead of pretending everything is fine. Offline installs from a locally
packaged SDK (below) work now.

## 2. Create and run your first project

```text
quand new hello-quand
quand run hello-quand/main.qd     -> Hello from hello-quand!
quand test hello-quand/main.qd    -> main: ok
```

The generated `main.qd` is a complete runnable program. Edit it, add
functions, and re-run — no build step is required for interpretation.

## 3. Build

```text
quand build hello-quand/main.qd   -> hello-quand/main.qbuild
```

## 4. Language tour

See `docs/language/` for the implemented syntax (variables, functions,
control flow, lists, modules). Only features documented there are
implemented; check `examples/*.qd` for runnable samples:

```text
quand run examples/hello.qd
quand run examples/loop.qd
quand run examples/fib.qd
```

Legacy `.quand` sources run unchanged (with a deprecation warning).

## 5. Formatting and diagnostics

```text
quand fmt [--check] main.qd
quand explain E001     # explains a diagnostic code
quand check main.qd    # type-check without running
```

Diagnostics include machine-readable codes (`E0xx`) with hints; unknown
codes are explained by `quand explain`.
