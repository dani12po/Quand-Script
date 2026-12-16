# Archive Security Policy (ZIP)

Library: `zip` crate (rust-zip) — not a hand-written parser.

Strict rejection (tested in integration traversal tests):
- Absolute paths, any `..`/root/prefix component other than Normal.
- Symlink entries (unix mode file-type symlink).
- Duplicate paths.
- >10,000 entries, total uncompressed >1 GiB, size overflow.
- Non-UTF8 entry names.

Extraction only to private staging inside the install root; the extraction result
must still pass the full `install_from` (manifest + checksums + revalidation).
No post-install execution of any kind from the archive contents.
