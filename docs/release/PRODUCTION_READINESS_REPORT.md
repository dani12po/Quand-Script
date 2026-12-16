# Production Readiness Report (forensic & certification session)

Level: **2 — Locally Verified** (unchanged; no new external evidence).

New in this session (locally verified):
- Reproducible build: root cause isolated (PE timestamp) and fixed
  via `.cargo/config.toml`; 3 identical builds. See `REPRODUCIBLE_BUILD.md`.
- `scripts/certify.sh`: POSIX mirror harness (not yet executed locally — no
  bash; it will run for the first time in the owner's CI).
- Installer crash injection: the `after-rename` point is proven to recover to the
  previous active version; a stale lock is now 60s (fencing still protects).
- ZIP case collisions rejected (Windows/macOS).

Still BLOCKED: native Linux/macOS E2E, GitHub execution, cryptographic
provenance (cosign), production trust provisioning.
