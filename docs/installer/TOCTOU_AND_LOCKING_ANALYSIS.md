# TOCTOU & Locking Analysis

Installation flow: verify(source) → copy to private staging → **reverify(staging)**
→ atomic rename to `versions/<v>` → **reverify(dest)** → fencing check →
write `active.txt`. The activated file is the twice-verified copy;
rename within a single volume is atomic. Residual: modification of the
source *during* copy is detected at staging reverify; an attacker continuously
writing to staging itself is the machine owner (outside the reasonable local
threat model, documented).

Locking: `installer.lock` file via `create_new` (cross-process atomic),
`pid+ts` token, `assert_held()` fencing before every irreversible transition,
release only if the token matches, reclaim if stale (>300s) / corrupt.
Test-driven bug fixed: timestamp parsing must be per-token.
Limitation: a backwards system clock delays reclaim; the lock is not cross-host.
