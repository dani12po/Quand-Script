# Network Distribution Architecture

Flow for `quand install --url <base>`:
1. Fetch `trust-metadata.txt` (≤1 MiB) → verify root signature + expiry.
2. Local state loaded; rollback metadata (version < stored) rejected.
3. Fetch `release-manifest.txt` → host platform matched, minimum
   bootstrap ≤ this binary's version, artifact size ≤ 512 MiB.
4. Download the artifact (HTTPS; HTTP loopback only) → verify the manifest
   signature (delegated window) + freshness + sequence ≥ floor
   (max(metadata, state, env)).
5. A `.zip` artifact → safe extraction to ZIP staging; a binary artifact →
   local-package synthesis. Both then proceed to a normal transactional installation.
6. Anti-rollback state updated after activation.

Without `--url` and without `QUAND_RELEASE_BASE`, `quand install` fails honestly:
no official release channel has yet been configured by the owner.
