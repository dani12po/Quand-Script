# Bootstrap Production Guide

Today: the `quand` binary produced by the SDK package is the offline bootstrap
(tested in a clean env). New-user flow (after an official release exists):
download the official bootstrap → `quand install` (or `--url <base>`) →
verify the trust chain → SDK installed → `quand doctor`.

A separate network production bootstrap: **PLANNED/BLOCKED** until
the public root is provisioned and the owner publishes an official release.
PATH is not changed automatically; doctor tells you the active bin folder.
