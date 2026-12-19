# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] - 2026-12-19

### Changed

- The New-menu order keeper is now **opt-in** (`install --keep-order`). Testing on
  a real Windows 11 build (26300, ARM) showed Explorer rebuilds the cache
  alphabetically on the first menu open and draws the menu from memory, so the
  helper had no visible effect. By default no background process or `Run` entry
  is created any more; a plain `install` also switches an earlier keeper off.
- README documents that Edge downloads a local `.docx` instead of displaying it,
  and that an Office-capable browser extension or web app is needed to see content.
- The CI smoke test covers both the default install and `--keep-order`.

## [0.1.1] - 2026-12-19

### Added

- Logo and social preview artwork.
- CI smoke test on a real Windows runner: `install` (twice), `status` and
  `uninstall` against the registry, with assertions that uninstall leaves
  nothing behind.
- CI uploads the built executables as a workflow artifact.
- `SECURITY.md`, `CONTRIBUTING.md`, issue forms and a pull request template.

### Fixed

- `REG_EXPAND_SZ` registry values (such as browser commands using `%ProgramFiles%`)
  are now expanded before use.
- Unquoted browser commands whose path contains spaces are parsed correctly.
- `uninstall` and re-`install` now wait for the order keeper to exit instead of
  sleeping a fixed 150 ms, so it can no longer rewrite the New-menu cache
  after cleanup.
- `install` validates the browser (and makes `--browser` paths absolute) before
  writing anything, and starts the order keeper only after registration succeeds.
- An existing machine-wide New-menu entry (for example from a real Office
  install) is now respected, not only per-user ones.

### Changed

- The order keeper no longer has a `wscript.exe` / `.vbs` fallback, which looked
  like persistence malware to antivirus heuristics and depends on VBScript.
  It now runs only from `office-web-icons-watch.exe` next to the main exe;
  without it, `install` says so and everything else still works.
- README and Turkish README redesigned; the size badge now matches the real
  binary size.
- GitHub Actions bumped to Node 24 based major versions.

## [0.1.0] - 2026-12-19

### Added

- First release: Word, Excel and PowerPoint (Web) handlers with real icons for
  `.docx`/`.doc`, `.xlsx`/`.xls` and `.pptx`/`.ppt`, blank files in Explorer's
  New menu, and a sign-in helper that keeps the New-menu order.
- Release assets ship with `SHA256SUMS.txt` and GitHub build provenance
  attestations.
