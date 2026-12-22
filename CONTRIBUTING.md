# Contributing

Thanks for looking at this project. It is a small, focused tool, so the bar for
new features is high; bug reports and fixes are always welcome.

- **Welcome:** bug reports (especially `status` output from your machine),
  Windows-version quirks, antivirus false positives, docs and translation fixes.
- **Open an issue first** for anything that adds behaviour or touches the
  registry layout, so we can agree on the direction.
- **Out of scope:** admin-level / machine-wide installs, touching Windows'
  protected `UserChoice` keys, and runtime dependencies. The "zero
  dependencies" and "per-user only" properties are deliberate.

## Building

Windows 10/11 and a stable Rust toolchain (1.88 or newer).

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
cargo build --release --locked
```

CI runs the same steps on `windows-latest`, followed by a smoke test that runs
`install` (twice), `status` and `uninstall` against the runner's real registry.
Every CI run uploads the built executables as an artifact.

The crate links `advapi32`, `kernel32` and `shell32`, so it only builds and
tests on Windows.

## Commits and pull requests

- Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`),
  imperative mood, subject under about 72 characters, no emoji.
- Keep commits small and reviewable. Do not edit `CHANGELOG.md` or the version
  by hand; release-please writes both from the commit messages.
- Changes to what `install` writes must be mirrored by `uninstall`, `status`,
  the README "How it works" table and the CI smoke test.

## Releasing

release-please keeps a release pull request open against `main`. Merging it
creates the tag and the GitHub release; the `Release` workflow then builds the
executables, attests them and attaches them with `SHA256SUMS.txt`.

The icon artwork is Microsoft's and is not covered by the MIT license; see the
README.
