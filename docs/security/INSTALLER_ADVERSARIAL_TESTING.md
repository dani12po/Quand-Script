# Installer Adversarial Testing

Tested (integration; filesystem display session verified, not only exit status):
- Corrupt (truncated) ZIP rejected; no version installed.
- ZIP entries with case collisions (`Bin/` vs `bin/`) rejected on Windows/macOS.
- Orphaned `.staging-*` staging directories from a previous crash are cleaned up by the next successful installation.
- Reinstalling the same version rejected; active version unchanged.
- Checksum/artifact/signature tampering rejected (unit trust + installer).
- Lock fencing: changed token → `assert_held` fails; another party's lock is not deleted (unit).
- Symlinks in a package rejected (unit, where creatable on the OS).
- Path traversal in version names and ZIP entries rejected.

Not yet: per-stage crash injection (kill -9 mid-transaction) — recorded as residual;
hardlink substitution — treated as an ordinary file by the copy operation (content is copied).
