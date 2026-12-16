# Bootstrap Architecture

The bootstrap now = the `quand` binary itself (copied standalone):
it does not require Rust/Cargo/an installed Quand to run
`install --from <dir>`, `install --from-zip`, or `install --url <base>`
(tested in a clean env: empty env except QUAND_HOME, absolute binary).

Future production path: a separate small bootstrap that downloads
an official release — **BLOCKED** until the owner publishes a signed release
and distributes the root public key through a trusted bootstrap channel.
The root is never fetched from a server on first use.

PATH: not modified automatically; `doctor` reports the active bin folder
that the user must add explicitly.
