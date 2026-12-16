# QUAND Universal Installer — Architecture

Status: **PARTIAL** (offline core implemented; network/signature planned).

```text
quand binary (juga berfungsi sebagai bootstrap bila disalin terpisah)
  -> installer.rs
     default_root()     $QUAND_HOME / %LOCALAPPDATA%\Quand / ~/.local/share/quand / ~/Library/Application Support/Quand
     verify_checksums() SHA-256 semua file paket + hash bin di manifest
     install_from()     manifest -> verify -> staging -> rename ke versions/<v> -> active.txt
     list/use/uninstall/doctor
```

Installation layout:

```text
<root>/
  versions/<cli_version>/   # SDK utuh per versi (bin/, lib/, templates/, ...)
  active.txt                # versi aktif (fallback Windows tanpa symlink)
  .staging-<pid>-<v>/       # sementara saat instalasi; dibersihkan saat gagal
```

Transactional: failure at any stage → staging is discarded, the previous active version
is unchanged, and there is no partial installation. Activation = writing `active.txt`
(atomic via temp+rename within a single volume).
