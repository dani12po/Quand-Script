# Fresh-Machine Installation Test (simulation)

Isolated simulation run (integration test
`bootstrap_clean_env_installs_and_runs`): a process with an **empty env**
except QUAND_HOME (no PATH, no Cargo/Rust variables), absolute binary
from a package copy, install from a local package containing the real binary →
the installed bin runs `sdk info` correctly.

This is a clean-machine simulation on the same Windows host — not
fresh-machine production evidence (a clean OS/container has not been tested).
The URL-install E2E uses a local loopback HTTP server with a test key.
