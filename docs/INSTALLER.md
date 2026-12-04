# Windows installer

Kex uses **NSIS 3** for its Windows installer. The script lives at
`installer/kex.nsi` and produces `Output/KexSetup-NSIS.exe`.

## Why NSIS

Kex previously used an Inno Setup script. The repository now ships only the
NSIS installer, which was chosen after evaluating the requested options:

| Technology | Result |
| --- | --- |
| WiX Toolset | Rejected. WiX v7 requires accepting the Open Source Maintenance Fee EULA, which adds a licensing/process dependency for a small open-source CLI. Older WiX versions are possible but add a heavier MSI toolchain and signing requirements. |
| MSIX | Rejected for the default installer. MSIX is an excellent store/enterprise format, but it requires packaging/signing infrastructure and has stricter installation semantics for a command-line tool that updates the machine `PATH`. |
| NSIS | Selected. Free (zlib/libpng-style license), mature, produces a single self-contained `.exe`, supports custom pages, PATH changes, uninstall, upgrades and silent installs with no extra runtime. |

## Build

Install NSIS 3 and run from the repository root:

```powershell
makensis installer\kex.nsi
```

The output is `Output/KexSetup-NSIS.exe`. The build must be run after
`cargo build --release --manifest-path kex/Cargo.toml` because the installer
packages `kex/target/release/kex.exe`.

`makensis` can be installed with:

```powershell
winget install --id NSIS.NSIS
```

## What the installer does

- Installs to `%ProgramFiles%\KexEngine` by default.
- Installs `kex.exe`, `kexco/`, `magicwand/`, examples, documentation, the
  LICENSE, the README and the VS Code extension package.
- Adds the install directory to the machine `PATH` once; reinstall/upgrade does
  not create duplicate entries.
- Creates a Start Menu shortcut and an uninstaller.
- Registers the product under **Apps & features** with version, publisher,
  install location and quiet-uninstall command.
- Detects an existing installation and offers an in-place upgrade.
- Verifies that `kex.exe` and `kexco/kexco.kx` exist before completing; aborts
  and removes the partial install if either is missing.
- Optionally installs the VS Code extension through the `code` CLI when it is
  available. Failure to find VS Code does not fail the installation.
- Removes the `PATH` entry, Start Menu shortcut and registry keys on uninstall.

## Verify a build without installing

Extract the NSIS payload with 7-Zip and inspect the file list:

```powershell
7z x Output\KexSetup-NSIS.exe -o$env:TEMP\kex-payload -y
Get-ChildItem -Recurse -File $env:TEMP\kex-payload
```

Check the version resource:

```powershell
(Get-Item Output\KexSetup-NSIS.exe).VersionInfo |
  Select-Object ProductName, ProductVersion, FileVersion, CompanyName
```

## Manual installation test

The installer requires administrator rights. On a disposable Windows VM:

1. Run `Output\KexSetup-NSIS.exe`.
2. Leave the default directory and components selected.
3. Complete the wizard.
4. Open a **new** terminal and run `kex --version` and `kex builtins`.
5. Run `kex new web %TEMP%\kex-smoke` and `kex serve ...` if desired.
6. Uninstall from **Apps & features** or run `"%ProgramFiles%\KexEngine\uninstall.exe"`.
7. Confirm the install directory, Start Menu shortcut and `PATH` entry are gone.
8. Reinstall to test upgrade behavior.

A silent install can be used on a disposable machine:

```powershell
Output\KexSetup-NSIS.exe /S /D=C:\KexTest
```

`/D` must be the last argument and must not be quoted.

## Known limitations

- The installer is x64-only, matching the release binary built for modern
  Windows. Building a 32-bit release requires adjusting `InstallDir` and the
  `kex.exe` source path.
- The installer does not sign the `.exe` or the MSI-equivalent payload. Code
  signing requires an organization certificate and is intentionally out of
  scope for this change.
- The VS Code extension is installed only when `code` is on `PATH`. Users can
  install `kex-lang-1.0.0.vsix` manually from the install directory.
