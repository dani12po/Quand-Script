# Installing Quand

Status today: **official signed distribution is not yet available**
(no production trust root, no release endpoint). The paths below are the
ones that actually work; when the official channel opens, bare
`quand install` will use it (see "Official channel" below).

## Option A — offline SDK package (available now, all platforms with a build)

1. Obtain an SDK package directory (contains `bin/`, `sdk-manifest.json`,
   `checksums.sha256`), e.g. built from source (below) or from an RC zip:
   extract `Quand-SDK-0.2.0-<platform>.zip` anywhere.
2. Verify it: `quand sdk verify <sdk-dir>`
3. Install: `quand install --from <sdk-dir>`
   - Local packages are *integrity-verified* (checksums) but unsigned;
     the installer prints exactly that warning on stderr.
4. Confirm: `quand doctor` (trust-root line will read BLOCKED until the
   production ceremony happens — everything else should PASS), `quand list`.
5. Rollback/recovery: `quand uninstall <version>` then re-install the
   previous package; `quand use <version>` switches the active version.

## Option B — build from source (developer path)

Requirements: Rust stable toolchain.

```text
cargo build --workspace --release
./scripts/package-sdk.ps1 -OutDir <sdk-dir>   # Windows
./scripts/package-sdk.sh <sdk-dir>            # Linux/macOS
quand install --from <sdk-dir>
```

(On Linux/macOS the unpackaged `target/release/quand` binary also works
directly; POSIX runtime validation is still pending native CI — see
`docs/production/FINAL_CERTIFICATION_RELIABILITY_AUDIT.md`.)

## Official channel (planned, fail-closed today)

Bare `quand install` / `quand update`:

- with `QUAND_RELEASE_BASE` set to the official endpoint base URL, runs
  the signed path: fetch trust metadata → verify root signature →
  fetch signed release manifest → verify signature/freshness/sequence →
  download within declared size → SHA-256 verify → transactional install;
- without it, exits nonzero explaining that no official channel is
  configured. There is **no insecure fallback** and plaintext HTTP is
  refused for non-loopback hosts.

## Environment variables

| Variable | Purpose |
|---|---|
| `QUAND_HOME` | SDK install root (default: per-user Quand dir) |
| `QUAND_RELEASE_BASE` | Official release endpoint base URL for bare install/update |
| `QUAND_MIN_SEQUENCE` | Additional anti-rollback minimum release sequence |

## Updating and uninstalling

```text
quand update --from <newer-sdk-dir>   # offline update (unsigned warning applies)
quand update --url <base-url>         # signed official update
quand update --check                  # show active version + channel status
quand uninstall <version>             # remove a version; reinstall to recover
quand rollback                        # switch active version back to the most
                                      # recently installed previous version (local,
                                      # offline; keeps the current version installed)
```
