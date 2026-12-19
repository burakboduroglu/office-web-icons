# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Logo and social preview artwork.
- CI smoke test on a real Windows runner: `install` (twice), `status` and
  `uninstall` against the registry, with assertions that uninstall leaves
  nothing behind.
- CI uploads the built executables as a workflow artifact.
- `SECURITY.md`, `CONTRIBUTING.md`, issue forms and a pull request template.

### Changed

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
