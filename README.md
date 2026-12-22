<div align="center">

<img src="assets/logo.svg" alt="office-web-icons logo" width="140">

# office-web-icons

**Real Word, Excel and PowerPoint icons for Office files on Windows, without installing Office.**

[English](README.md) · [Türkçe](README.tr.md)

[![CI](https://img.shields.io/github/actions/workflow/status/burakboduroglu/office-web-icons/ci.yml?branch=main&label=ci&style=flat-square)](https://github.com/burakboduroglu/office-web-icons/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/burakboduroglu/office-web-icons?style=flat-square)](https://github.com/burakboduroglu/office-web-icons/releases/latest)
[![License](https://img.shields.io/github/license/burakboduroglu/office-web-icons?style=flat-square)](LICENSE)
[![Last commit](https://img.shields.io/github/last-commit/burakboduroglu/office-web-icons?style=flat-square)](https://github.com/burakboduroglu/office-web-icons/commits/main)

![Rust](https://img.shields.io/badge/Rust-zero_dependencies-000?style=flat-square&logo=rust)
![Windows](https://img.shields.io/badge/Windows-10_%7C_11_x64-000?style=flat-square&logo=windows)
![Size](https://img.shields.io/badge/exe-~290_KB-000?style=flat-square)

<img src="docs/word.png" width="72" alt="Word icon">
<img src="docs/excel.png" width="72" alt="Excel icon">
<img src="docs/powerpoint.png" width="72" alt="PowerPoint icon">

</div>

---

## What it is

Without desktop Office, Windows has no idea what a `.docx`, `.xlsx` or `.pptx` file is. Your browser becomes the default handler, and every Word, Excel and PowerPoint document in Explorer ends up with a Chrome icon.

`office-web-icons` is a tiny, dependency-free Rust command-line tool that fixes that while keeping the browser as the opener. Everything lives in your user profile: no administrator rights, no installer, no Office.

| Files | Handler | Icon |
| --- | --- | --- |
| `.docx`, `.doc` | Word (Web) | <img src="docs/word.png" width="20" alt=""> Word document |
| `.xlsx`, `.xls` | Excel (Web) | <img src="docs/excel.png" width="20" alt=""> Excel workbook |
| `.pptx`, `.ppt` | PowerPoint (Web) | <img src="docs/powerpoint.png" width="20" alt=""> PowerPoint presentation |

## Highlights

| Feature | How it works |
| --- | --- |
| **Real icons** | Multi-size Word, Excel and PowerPoint `.ico` files (16 to 256 px), written to `%LOCALAPPDATA%\OfficeWebIcons`. |
| **Per-user, no admin** | Everything is under `HKCU` and your profile. Nothing system-wide, no services, no drivers. |
| **Browser stays the opener** | Three small handlers (Word (Web), Excel (Web), PowerPoint (Web)) launch your browser with the file. |
| **Right-click New menu** | Adds Word Document, Excel Worksheet and PowerPoint Presentation, creating real blank Office files. Existing entries from other apps are left alone. |
| **No background process** | Nothing keeps running by default. An experimental, opt-in helper (`install --keep-order`) can try to keep the New menu ordered Word, Excel, PowerPoint. |
| **Never touches protected keys** | Windows' `UserChoice` default-app keys are not modified. The one manual step is explained below. |
| **Clean uninstall** | `uninstall` removes everything it created; CI asserts this on a real Windows runner. |
| **Verifiable downloads** | Releases ship with `SHA256SUMS.txt` and GitHub build provenance attestations. |

## Install

Download `office-web-icons-windows-x64.zip` from the [latest release](../../releases/latest) and extract it to a **permanent** folder (for example `%LOCALAPPDATA%\Programs\office-web-icons`). The zip contains `office-web-icons.exe`, the `office-web-icons-watch.exe` helper, both READMEs and the license. Then:

```powershell
.\office-web-icons.exe install
```

Nothing runs in the background by default. `office-web-icons-watch.exe` is only used by the optional `--keep-order` mode (see [Right-click New menu](#right-click-new-menu)) and has to sit next to the main exe. If you move the files later, run `install` again from the new location.

### Usage

```text
office-web-icons.exe install
office-web-icons.exe status
office-web-icons.exe uninstall
office-web-icons.exe install --browser "C:\Program Files\Mozilla Firefox\firefox.exe"
office-web-icons.exe install --keep-order     # experimental, see below
```

`install` detects your default browser automatically; use `--browser <path>` to open Office files in a different one.

```text
office-web-icons 0.1.2
[ok] icon folder: C:\Users\you\AppData\Local\OfficeWebIcons (3/3 icons, 3/3 templates)
[ok] Word (Web) (WordWeb.Document)
      .docx ours (user choice)
      .doc  ours
[ok] Excel (Web) (ExcelWeb.Sheet)
      .xlsx ours
      .xls  ours
[ok] PowerPoint (Web) (PowerPointWeb.Slide)
      .pptx ours
      .ppt  ours
[ok] New menu entries: 3/3 (Word, Excel, PowerPoint)
[ok] New-menu order keeper: off (optional, enable with install --keep-order)
```

Press **F5** in File Explorer if an icon has not refreshed yet.

### Verify your download

The executables are not code-signed (a certificate costs money and this is a free tool), so SmartScreen may warn the first time: choose **More info, then Run anyway**, or build from source. To check that a download is the untouched output of this repository's CI:

```powershell
# compare against SHA256SUMS.txt from the same release
Get-FileHash .\office-web-icons.exe -Algorithm SHA256

# verify the signed build provenance (needs the GitHub CLI)
gh attestation verify .\office-web-icons.exe --repo burakboduroglu/office-web-icons
```

If an antivirus flags a release as a false positive, please [open an issue](../../issues/new/choose).

## The one-time "Always" step

Windows protects the current default app for each file type. If a type is already locked to another app (for example `.docx` opens with Chrome), the tool will **not** tamper with that key. `install` reports it instead:

```text
[!] Windows protects the current default app for these file types,
    so it cannot be changed silently:
      .docx  currently opens with Applications\chrome.exe
    One-time step for each:
      right-click a file -> Open with -> Choose another app ->
      select the "(Web)" app -> Always
```

Do this once per locked type: right-click a `.docx` file, choose **Open with**, **Choose another app**, **Word (Web)**, then **Always**. Or use **Settings, Apps, Default apps, Choose defaults by file type**. This is the only step Windows does not let a program automate.

## Right-click New menu

| New menu entry | Creates |
| --- | --- |
| Word Document (Web) | a copy of `Blank.docx` (a valid, empty Word document) |
| Excel Worksheet (Web) | a copy of `Blank.xlsx` (a valid, empty Excel workbook) |
| PowerPoint Presentation (Web) | a copy of `Blank.pptx` (a valid, empty PowerPoint presentation) |

The blank files live in `%LOCALAPPDATA%\OfficeWebIcons\Templates`. If a file type already has a `ShellNew` entry that this tool did not create (including a machine-wide one from a real Office install), it is left alone.

By default Windows decides the order of the entries, and it sorts them by extension (Word, PowerPoint, Text Document, Excel). The experimental, opt-in `install --keep-order` mode starts a tiny helper (`office-web-icons-watch.exe`, registered at sign-in under `HKCU\...\Run\OfficeWebIconsOrder`) that rewrites Explorer's disposable New-menu cache to `.zzz`, `.docx`, `.xlsx`, `.pptx` whenever Explorer rebuilds it. **On Windows 11 build 26300 this had no visible effect**: Explorer rebuilt the cache alphabetically when the menu first opened and kept drawing the menu from its in-memory copy. That is why it is off by default; a plain `install` switches it off again and removes its entries.

## Uninstall

```powershell
.\office-web-icons.exe uninstall
```

Stops the helper, removes its sign-in entry, cleans the New-menu cache, and deletes the icons, templates, ProgIDs, handlers, capability registrations and extension defaults. Then delete the program folder.

If you had chosen **Word (Web)** (or Excel / PowerPoint) as the default, Windows may keep that protected choice pointing at the removed handler. Pick a new default in **Settings, Apps, Default apps**, or run `install` again; `uninstall` tells you when this applies.

## How it works

| Location | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\OfficeWebIcons\*.ico` | Multi-size icons for Word, Excel and PowerPoint |
| `%LOCALAPPDATA%\OfficeWebIcons\Templates\` | Blank `.docx`, `.xlsx`, `.pptx` for the New menu |
| `HKCU\Software\Classes\WordWeb.Document` (and `ExcelWeb.Sheet`, `PowerPointWeb.Slide`) | ProgIDs with `DefaultIcon`, a browser `shell\open\command` and `Application*` metadata |
| `HKCU\Software\OfficeWeb\<App>\Capabilities` | Registered capabilities and `FileAssociations` |
| `HKCU\Software\RegisteredApplications` | Lists the three "(Web)" apps in Windows' default-app pickers |
| `HKCU\Software\Classes\.<ext>` + `OpenWithProgids` | Associates each extension and exposes the handler in "Open with" |
| `HKCU\Software\Classes\.docx/.xlsx/.pptx\ShellNew` | `FileName` pointing at the template, plus an `OfficeWebIcons=1` marker |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes` | Only with `--keep-order`: Explorer's disposable New-menu cache, rewritten to `.zzz`, `.docx`, `.xlsx`, `.pptx`, then the rest |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` | Only with `--keep-order`: starts the order-keeper helper at sign-in |

`install` and `uninstall` call `SHChangeNotify(SHCNE_ASSOCCHANGED)` so Explorer picks up the changes. Only the three `ShellNew` keys carrying this tool's marker are removed on uninstall.

## Good to know

- **Platform:** Windows 10 / 11 x64.
- **Opening files:** the tool launches your browser with the file path and nothing more. On Windows 11 with Microsoft Edge (tested on build 26300) a local `.docx` is **downloaded, not displayed**, because Edge has no built-in Office viewer. To see the content in the browser you need a browser extension or web app that can render Office files (for example Google's Office Editing extension for Chrome).
- **What it does not do:** it does not install Office, render or edit documents, or change how a file opens. It fixes icons, associations and the New menu.
- **Browsers:** auto-detection follows your default `http`/`https` handler. Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Yandex, Waterfox and LibreWolf are recognised; `--browser` accepts any executable.
- **Icons:** the Word, Excel and PowerPoint artwork comes from Microsoft's Fabric brand icon set and remains a trademark of Microsoft. This project is unofficial and not affiliated with Microsoft.
- **License:** code under [MIT](LICENSE). The Microsoft icon artwork is not covered by it.

## Build from source

Windows 10/11 and a stable Rust toolchain (1.88 or newer). There are no third-party crates.

```powershell
cargo build --release --locked
cargo test --release --locked
.\target\release\office-web-icons.exe install
```

This produces `office-web-icons.exe` and the helper `office-web-icons-watch.exe` in `target\release`. CI runs formatting, clippy, the tests and a smoke test (install twice, status, uninstall against the real registry) on every push and pull request, and uploads the executables as an artifact.

Built with Rust and only the Windows APIs `advapi32`, `kernel32` and `shell32`. Icons were rendered from Microsoft's Fabric brand icon SVGs into multi-resolution `.ico` files; the blank templates were generated with `python-docx`, `openpyxl` and `python-pptx`.

## Contributing

[Contributing guide](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security policy](SECURITY.md) · [Changelog](CHANGELOG.md)

## License

Released under the [MIT License](LICENSE). The Microsoft icon artwork is not covered by it.

<div align="center">
<sub>Built by <a href="https://github.com/burakboduroglu">Burak Boduroğlu</a></sub>
</div>
