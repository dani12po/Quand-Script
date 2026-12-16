# Quand Uninstallation Guide

```bash
quand uninstall <version>   # satu versi; lain versi tetap ada
```

- Deletes only `versions/<version>` under the installation root.
- Rejects traversal version names (`../`, `..\`).
- If the deleted version is the active version, the `active.txt` marker is also cleaned up.
- User files outside the root (projects, test `keep.txt`) are untouched — tested.

Full uninstall: run `quand uninstall` for every version in `quand list`,
then the user may manually delete the installation root folder.
