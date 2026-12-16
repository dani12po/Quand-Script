# Quand Version Manager

## Implemented (offline)

```bash
quand install --from <sdk-dir>   # atau: quand install <sdk-dir>
quand list                       # versi terpasang + (active)
quand use <version>              # pilih aktif (active.txt)
quand uninstall <version>        # hapus satu versi saja
quand update --from <sdk-dir>    # install versi dari paket lokal
quand update --check             # laporkan versi aktif + status kanal
quand doctor                     # diagnosis instalasi (exit 1 bila FAIL)
```

Semantics: multiple versions can coexist in `versions/`; a failed install
does not change the active version; uninstalling the active version removes the marker;
bare `quand install`/`latest`/version-without-channel fails explicitly
("no official release channel is configured yet").

## PARTIAL/BLOCKED

Downloading `latest`/a specific version, downgrade protection, and compatibility
between bootstrap/CLI/compiler when versions are type-chained — awaiting
an official release + signed metadata. The SDK version is recorded from `cli_version` in
the manifest; cli/cargo/compiler mismatches (TD-04) are reported by doctor
as manifest detail, not silently repaired.
