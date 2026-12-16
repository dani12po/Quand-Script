# Final Release Candidate Report (LOCAL, UNSIGNED)

Version 0.2.0 · source `ecc9386` + working tree from previous sessions · platform: windows-x86_64 only.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| Quand-SDK-0.2.0-windows-x86_64.zip (`dist/rc-0.2.0-v6/`, gitignored) | 3,440,466 | `EB5C8A0AEEDB06C4268B62E5EFF940C6B1BBDFEC77D04479FE89D90963E9FABC` |
| bin/quand.exe inside it | — | `26BF80BE4903F704F4395324BEAD7A6DFFEA318468E45C7DE2E722F72C033A34` |

RC v5 (`28FE8F6C…`) and older are retained and now **stale** (the source
changed again: crash hooks + doctor classification). RC v6 regenerated from
the latest source; independent E2E in the freeze-session verification chapter.
**Finding**: the ZIP digest in the v1 folder is now `81B168C2…` ≠ the recorded historical
`897F18C4…` — v1 was overwritten at some point; the v1 identity is declared
BROKEN/STALE and must not be used as evidence. Status: unsigned.
