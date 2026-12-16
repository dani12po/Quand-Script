# Quand Capability Security Design (including networking)

## Principles (owner decision)

All external access is **explicit capability**: default-deny,
scoped, auditable, denial = coded structured error (existing E006
for fs). Current manifest: `read:/write:/time/random` in `quand.manifest`.

## Networking (design, not yet implemented — Phase 06)

Proposed grant (not final language syntax; same manifest mechanism):

```text
# quand.manifest (proposal)
net: connect api.example.com
net: listen 127.0.0.1:8080
```

- The `net:` dialect validates host/pattern at manifest load (reject unbounded
  wildcard without explicit justification in that phase's ADR).
- Runtime enforces per operation (connect/listen/dns separate; DNS is
  network access and must be granted separately).
- Module/permission propagation: capabilities flow only through typed
  capability values passed explicitly between functions; imported
  modules do not silently inherit them (propagation = explicit argument).
- Denial: `Diag` E006 with a message naming operation & target — tested
  like existing fs denial.
- Socket ownership: typed resource value, deterministic drop closes it;
  cancellation (async, Phase 08) = drop on task cancellation.

The `capability network = {...}` syntax example from the mission prompt is
purely a design example — **not** adopted in this phase; if adopted later
it would require tested grammar+checker+runtime changes (separate ADR).

## Stated boundary

Language-level capability ≠ OS sandbox. The manifest is Quand runtime
policy; the host process retains full OS privileges. Future network
grants do not change this boundary.
