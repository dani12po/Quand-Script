# Quand Installation Guide

## From source (Windows, verified)

```powershell
.\scripts\package-sdk.ps1 -OutDir C:\path\quand-sdk-pkg
$env:QUAND_HOME = "$env:LOCALAPPDATA\Quand"   # opsional; default sama
& C:\path\quand-sdk-pkg\bin\quand.exe install --from C:\path\quand-sdk-pkg
& C:\path\quand-sdk-pkg\bin\quand.exe list
& C:\path\quand-sdk-pkg\bin\quand.exe doctor   # tambahkan versions\<v>\bin ke PATH bila FAIL
```

Without `--from`, `quand install` intentionally fails: no official release channel exists yet.

## Default installation root per platform

- Windows: `%LOCALAPPDATA%\Quand`
- Linux: `$XDG_DATA_HOME/quand` atau `~/.local/share/quand`
- macOS: `~/Library/Application Support/Quand`
- Override on all platforms: `$QUAND_HOME`

PATH is not modified automatically by this phase's installer; `doctor` reports
when the active bin folder is not yet on PATH, along with the path that must be added.
