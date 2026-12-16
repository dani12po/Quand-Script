# Quand Full-Stack Framework — Design (pre-Phase 09)

Status: **DESIGN**. No framework code. Hard prerequisites: HTTP server &
routing in stdlib/runtime (Phase 06), async/concurrency model (Phase 08).

## Integration principles (not a JS wrapper)

- File-based routing maps to existing Quand modules: files in `app/`
  become `.qd` modules; the existing `ext.rs` resolver + build graph are reused,
  not a second module system.
- Server-side rendering produces HTML from the same Quand functions
  checked by the existing pipeline (`compile()`); no second template
  engine at the initial stage — explicit string building + escaping from stdlib.
- Client interactivity (if built): separate WASM target with explicit
  FFI boundary. **Forbidden** to wrap JS silently and call it
  Quand native.
- All framework I/O is subject to the capability manifest (default-deny): network/
  filesystem access by the server process must be declared explicitly.

## Target project structure (conceptual; final follows `quand new` conventions)

```text
my-app/
  quand.manifest        # capabilities (net/fs/time limited)
  app/
    layout.qd           # page layout
    page.qd             # route /
    about/page.qd       # route /about
    users/[id]/page.qd  # dynamic route /users/:id
    api/users.qd        # API route
  components/ public/ tests/
```

## Implementation order (after prerequisites)

1. Minimal HTTP server + path-pattern router (Phase 06 stdlib) — testable
   with real requests without a framework.
2. API routes + function-level middleware + JSON (after `std.json`).
3. SSR string rendering + static export to a static folder (no JS required).
4. Dev server (`quand dev`) only after 1–3 work; hot-reload evaluated
   later.
5. Client runtime/WASM, streaming, ISR, auth/session: **separate evaluation**
   with prototypes + benchmarks; do not claim before they exist.

## CLI commands (target UX, not yet available)

```bash
quand new my-app   # already exists for general language projects
quand dev          # NOT YET AVAILABLE — Phase 09
quand build        # language projects (exists); web build = Phase 09
quand start        # NOT YET AVAILABLE — Phase 09
```

Framework trade name ("Quand Framework" for now) to be decided by the owner
before Phase 09 begins.
