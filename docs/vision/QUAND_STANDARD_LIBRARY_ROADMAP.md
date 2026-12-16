# Quand Standard Library Roadmap

## Actual state

Stdlib is **embedded interpreter builtins** (not separate `.qd` modules):
`print`, `len`, conversions (`to_int/to_float/to_string`), text
(`contains/starts_with/ends_with/split_once/upper/lower`), math
(`abs/min/max`, `list_contains`), capability I/O (`fs_read/fs_write`,
`time_now`, `random_int` — **not a CSPRNG**), and crypto (`pq_kem_*`).

## Target structure (following conventions, not empty folders first)

```text
std/  (implemented as .qd source modules over primitive builtins)
  core/       # values & conversions & error helpers
  collections/# advanced List operations over primitives
  strings/    # re-export & expansion of text API
  math/       # abs/min/max + tested expansions
  io/ fs/ path/   # over existing grants (fs_read/fs_write)
  time/ random/   # time_now; random explicitly labelled non-CSPRNG
  json/       # NEW Phase 06 (pure Quand parser/serializer)
  net/ http/  # NEW Phase 06 — requires new network grant in manifest
  process/ sync/ async/ testing/ database/  # later phases, incrementally
  crypto/     # re-export of pq_* with documented limitations
```

## Principles

1. Primitives remain in the Rust runtime; the public stdlib API is documented
   `.qd` modules (one surface, importable as `import std.json` per
   resolver convention to be extended — not now).
2. Every module: documentation + unit/integration tests + working examples.
   Do not create APIs the runtime cannot yet execute.
3. Stdlib errors are predictable: return `Result` for external failures
   (fs/net/parse); do not panic.
4. Capability: I/O modules must require grants; default-deny retained.
   Network grant (`net:`) is a Phase 06 security decision (ADR).

## Phase 06 priorities

`core` (tidy builtins) → `strings/collections/math` (over primitives) →
`io/fs/path/time` (existing grants) → `json` (pure, tested) → `http client`
after network grant design → remainder per real framework needs.
