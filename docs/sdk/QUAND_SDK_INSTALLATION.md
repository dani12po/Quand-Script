# Quand SDK Installation

## Build from source (Windows, verified SDK-01)

```powershell
.\scripts\package-sdk.ps1                      # -> dist\quand-sdk-0.2.0-windows-x86_64\
.\scripts\package-sdk.ps1 -OutDir C:\sdk\quand # free location
```

No network access required. Result: the layout in `QUAND_SDK_ARCHITECTURE.md` +
`checksums.sha256`.

## Verification before use

```powershell
# compare every line of checksums.sha256 with Get-FileHash of the corresponding file
# and bin/quand.exe with the bin.sha256 field in sdk-manifest.json
```

## Usage

```powershell
& .\bin\quand.exe sdk info
& .\bin\quand.exe run examples\hello.qd
& .\bin\quand.exe new my-app; & .\bin\quand.exe run my-app\main.qd
```

PATH: add the `bin` folder to PATH if desired (at this stage, admin users are not
asked to run any installer).

## Uninstall

Delete the SDK folder. This installer writes nothing outside its own folder
(project templates produced by `quand new` belong to the user and are not touched).
