<p align="center">
  <img src="docs/word.png" width="88" alt="Word icon">
  <img src="docs/excel.png" width="88" alt="Excel icon">
  <img src="docs/powerpoint.png" width="88" alt="PowerPoint icon">
</p>

<h1 align="center">office-web-icons</h1>

<p align="center">
  <strong>Give Office files their real Word / Excel / PowerPoint icons on Windows —<br>without installing Microsoft Office.</strong>
</p>

<p align="center">
  <a href="README.tr.md">Türkçe</a> · English
</p>

<p align="center">
  <img alt="Rust, zero dependencies" src="https://img.shields.io/badge/Rust-zero%20dependencies-000000?logo=rust">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%20%7C%2011-x64-0078D6?logo=windows">
  <img alt="Single exe, ~420 KB" src="https://img.shields.io/badge/binary-~420%20KB-brightgreen">
  <img alt="MIT License" src="https://img.shields.io/badge/license-MIT-blue">
</p>

---

## The problem

When desktop Office isn't installed, Windows has no idea what a `.docx`, `.xlsx` or `.pptx` file is. Your browser becomes the default handler for those files — and suddenly every Word, Excel and PowerPoint document in Explorer has a Chrome icon.

That's annoying when you just want a lightweight setup where Office files open in the browser.

## The fix

`office-web-icons` is a tiny, dependency-free Rust command-line tool that gives Office files their proper icons while keeping the browser as the opener:

- Writes official Word, Excel and PowerPoint document icons and blank templates to `%LOCALAPPDATA%\OfficeWebIcons`
- Registers three per-user web handlers: **Word (Web)**, **Excel (Web)** and **PowerPoint (Web)** — each simply launches your browser with the file
- Associates `.docx` / `.doc`, `.xlsx` / `.xls` and `.pptx` / `.ppt` with those handlers
- Adds **Word Document (Web)**, **Excel Worksheet (Web)** and **PowerPoint Presentation (Web)** to Explorer's right-click **New** menu, creating real blank Office files. Existing third-party New-menu entries are left untouched.
- Keeps those New-menu entries in the order **Word → Excel → PowerPoint** with a tiny sign-in helper (`office-web-icons-watch.exe`, or the main exe itself in `watch` mode if you only use the single exe)
- Refreshes Explorer through `SHChangeNotify`

No Office install. No admin rights. No dependencies. No installer. Just small `.exe` files, with everything stored per user.

| Files | Handler | Icon |
| --- | --- | --- |
| `.docx`, `.doc` | Word (Web) | <img src="docs/word.png" width="20" alt=""> Word document |
| `.xlsx`, `.xls` | Excel (Web) | <img src="docs/excel.png" width="20" alt=""> Excel workbook |
| `.pptx`, `.ppt` | PowerPoint (Web) | <img src="docs/powerpoint.png" width="20" alt=""> PowerPoint presentation |

## Usage

```text
office-web-icons.exe install
office-web-icons.exe status
office-web-icons.exe uninstall
office-web-icons.exe install --browser "C:\Program Files\Mozilla Firefox\firefox.exe"
```

`install` automatically detects your default browser. Use `--browser <path>` if you want Office files to open in a different one.

Example `status` output:

```text
office-web-icons 0.1.0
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
[ok] New menu order: Word, Excel, PowerPoint
[ok] New-menu order keeper: running, starts at sign-in
```

> Press **F5** in File Explorer if an icon hasn't refreshed yet.

## Right-click → New menu

`install` puts three entries in Explorer's **New** menu:

| New menu entry | Creates |
| --- | --- |
| Word Document (Web) | `Blank.docx` copy (a valid, empty Word document) |
| Excel Worksheet (Web) | `Blank.xlsx` copy (a valid, empty Excel workbook) |
| PowerPoint Presentation (Web) | `Blank.pptx` copy (a valid, empty PowerPoint presentation) |

The blank files live in `%LOCALAPPDATA%\OfficeWebIcons\Templates` (`Blank.docx`, `Blank.xlsx`, `Blank.pptx`) and are registered under `HKCU\Software\Classes\.docx|.xlsx|.pptx\ShellNew` with a `FileName` value plus an `OfficeWebIcons=1` marker. If one of those file types already has a `ShellNew` entry that wasn't created by this tool, it is left alone.

The menu ends up in this order:

```text
Folder
Shortcut
Bitmap image
Text Document
Word Document (Web)
Excel Worksheet (Web)
PowerPoint Presentation (Web)
Compressed (zipped) Folder
```

Windows keeps its New menu in a disposable cache (`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes`) and periodically rebuilds it alphabetically — for example after Explorer restarts. Left alone, that sorts the extensions `.docx`, `.pptx`, `.xlsx` and breaks the order. A tiny helper watches that key, and whenever Explorer rebuilds the cache, rewrites it to `.zzz`, `.docx`, `.xlsx`, `.pptx`, followed by the remaining entries. The unused `.zzz` anchor is ignored by the menu, but makes Explorer place its built-in **Text Document** entry before Word.

The helper is `office-web-icons-watch.exe` from the release zip. If that file isn't next to the main exe, `install` simply uses `office-web-icons.exe watch` instead, so the single exe works on its own too. It registers under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` to start at sign-in, sits idle on a registry change notification (no polling, only a few MB of RAM) and exits when `uninstall` signals it.

## The one-time "Always" step

Windows protects the current default app for each file type (`UserChoice` / `UserChoiceLatest`). If a file type is already locked to another app — for example, `.docx` is set to open with Chrome — the tool will **not** try to tamper with that protected registry key.

Instead, `install` will report something like:

```text
[!] Windows protects the current default app for these file types,
    so it cannot be changed silently:
      .docx  currently opens with Applications\chrome.exe
    One-time step for each:
      right-click a file -> Open with -> Choose another app ->
      select the "(Web)" app -> Always
```

Do this once per locked file type:

1. Right-click a `.docx` file → **Open with** → **Choose another app**
2. Select **Word (Web)**
3. Click **Always**

Or open **Settings → Apps → Default apps → Choose defaults by file type** and pick **Word (Web)** for `.docx`.

After that, the file shows the Word icon and still opens in your browser. This is the only step that cannot be automated, by Windows design.

## Installation

### Download the binaries

Grab `office-web-icons-windows-x64.zip` from the [Releases](../../releases/latest) page and extract it to a permanent folder (for example `%LOCALAPPDATA%\Programs\office-web-icons`). The zip contains `office-web-icons.exe`, the `office-web-icons-watch.exe` helper, `README.md`, `README.tr.md` and `LICENSE`. Then run:

```powershell
.\office-web-icons.exe install
```

If you only download `office-web-icons.exe` (or `office-web-icons-watch.exe` isn't next to it), that works too: `install` launches the main exe itself in `watch` mode and stores that command for sign-in. At sign-in it is started hidden through a tiny `watch-hidden.vbs` launcher written next to the templates, so no console window appears.

The sign-in helper runs from the folder where the exe file(s) live, so run `install` again if you move them later.

The executables are not code-signed (a certificate costs money and this is a free hobby tool), so SmartScreen may warn you the first time. Choose **More info → Run anyway**, or build it yourself from source. To check that a download is the untouched output of this repository's CI:

```powershell
# compare against SHA256SUMS.txt from the same release
Get-FileHash .\office-web-icons.exe -Algorithm SHA256

# verify the signed build provenance (needs the GitHub CLI)
gh attestation verify .\office-web-icons.exe --repo burakboduroglu/office-web-icons
```

If an antivirus flags a release as a false positive, please open an issue.

### Build from source

Requires a stable Rust toolchain. There are no third-party crates.

```powershell
cargo build --release
.\target\release\office-web-icons.exe install
```

`cargo build --release` builds both `target\release\office-web-icons.exe` and the helper `target\release\office-web-icons-watch.exe`.

Run the tests with:

```powershell
cargo test --release
```

## Uninstall

```powershell
.\office-web-icons.exe uninstall
```

This stops the helper, removes its sign-in entry, removes the Word/Excel/PowerPoint entries from the New menu cache, and deletes the icons, blank templates, all three ProgIDs, the web handlers, capability registrations and extension defaults. You can then delete the program folder.

If you had selected **Word (Web)** (or Excel/PowerPoint) as the default, Windows may keep that protected default choice pointing at the removed handler. Pick a new default in **Settings → Apps → Default apps**, or simply run `install` again. `uninstall` will tell you if that applies.

## How it works

Everything lives in your user profile, so no administrator rights are needed:

| Location | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\OfficeWebIcons\*.ico` | Multi-size icons (16–256 px) for Word, Excel and PowerPoint |
| `%LOCALAPPDATA%\OfficeWebIcons\Templates\Blank.docx/.xlsx/.pptx` | Blank Office files used by the New menu entries |
| `HKCU\Software\Classes\WordWeb.Document` (and `ExcelWeb.Sheet`, `PowerPointWeb.Slide`) | ProgIDs with `DefaultIcon`, a browser `shell\open\command` and `Application*` metadata |
| `HKCU\Software\OfficeWeb\<App>\Capabilities` | Registered capabilities and `FileAssociations` |
| `HKCU\Software\RegisteredApplications` | Lists **Word (Web)**, **Excel (Web)** and **PowerPoint (Web)** so they appear in Windows' default-app pickers |
| `HKCU\Software\Classes\.<ext>` + `OpenWithProgids` | Associates each extension and exposes the `(Web)` handler in the "Open with" list |
| `HKCU\Software\Classes\.docx/.xlsx/.pptx\ShellNew` | `FileName` pointing at the blank template, plus the `OfficeWebIcons=1` marker |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Discardable\PostSetup\ShellNew\Classes` | Explorer's disposable New-menu cache; kept in the order `.zzz`, `.docx`, `.xlsx`, `.pptx`, then the existing entries |
| `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\OfficeWebIconsOrder` | Starts the order-keeper helper at sign-in |

`install` and `uninstall` call `SHChangeNotify(SHCNE_ASSOCCHANGED)` so Explorer picks up the changes. Protected `UserChoice` / `UserChoiceLatest` keys are never touched. Only the three `ShellNew` keys created by this tool are removed on uninstall; the helper only rewrites the disposable ShellNew cache value.

## Good to know

- **Platform:** Windows 10 / 11 x64. Developed and tested on Windows 11.
- **What it does not do:** It doesn't install Office, add editing features, or change how the file opens — files still open in your browser. It only fixes icons, associations and the New menu.
- **Browser support:** Auto-detection follows your default `http`/`https` handler; Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Yandex, Waterfox and LibreWolf are recognized. Any browser executable can be forced with `--browser`.
- **Icons:** The Word, Excel and PowerPoint artwork comes from Microsoft's official Fabric brand icon set and remains a trademark of Microsoft. This project is unofficial and not affiliated with Microsoft.
- **Code license:** [MIT](LICENSE). The Microsoft icon artwork is not covered by the MIT license.

## Credits

- Built with Rust, using only the Windows APIs (`advapi32`, `kernel32`, `shell32`).
- Icons rendered from Microsoft's official Fabric brand icon SVGs into multi-resolution `.ico` files.
- Blank `.docx`, `.xlsx` and `.pptx` templates generated with `python-docx`, `openpyxl` and `python-pptx`.
