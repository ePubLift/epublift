# The Microsoft Store package

The Store takes the desktop app as an MSIX package and signs it itself, so
someone who installs it from the Store sees no SmartScreen warning. The zip on
GitHub stays as it is.

| File | What it is |
|---|---|
| `AppxManifest.xml` | the package's manifest; `package.ps1` fills in identity and version |
| `package.ps1` | makes the `.msix` from `ePubLift.exe` (Windows SDK: `makepri`, `makeappx`) |
| `Assets/` | the icons, rendered by `epublift-gui/tools/msix_icons.sh` |

The program is the same file as in the zip. It knows that it is the Store's by
the `AppxManifest.xml` beside it (`src/install.rs`, `from_store`): then it never
checks for updates, because the Store installs them.

## Test package

`gui-release.yml`, run by hand, keeps one as the artifact `store-windows-x64`
(`ePubLift-<version>-windows-x64-test.msix`). It is unsigned and never
published. On Windows 11, in PowerShell as administrator:

```powershell
Add-AppxPackage -Path .\ePubLift-0.13.0-windows-x64-test.msix -AllowUnsigned
Get-AppxPackage ePubLift.Test | Remove-AppxPackage   # to remove it
```

To check in it: open a folder of books, repair and save one, move a book to the
Recycle Bin and undo it, quit and open again (the settings are kept), Settings ›
Updates names the Store, the taskbar icon has no square behind it.

## Store package

From version 1.0.0 on, `gui-release.yml` also makes
`ePubLift-<version>-windows-x64-store.msix` in the same artifact, to be uploaded
in Partner Center. The Store takes no version that starts with 0. Its identity
(Partner Center, **Product identity**) is in `package.ps1` and never changes.

Partner Center asks why the package needs `runFullTrust`: it is an ordinary
desktop program that opens and saves the books the user chooses, wherever they
are.
