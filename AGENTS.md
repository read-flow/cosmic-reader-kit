# AGENTS.md

## Build commands

```bash
cargo build --workspace
cargo nextest run --workspace
cargo nextest run -p cosmic-reader-layout pagination   # one crate, name filter
cargo +nightly fmt                                      # required before committing
cargo clippy --workspace --all-targets
```

## Layout

- **`cosmic-reader-layout`** (MIT) — `content/` parses HTML/XHTML into `ContentBlock`s; `pagination`, `measure`, `render`, `inline`, `page_view` lay them out for libcosmic. Scope rule and algorithm notes are in its README.
- **`cosmic-reader-widgets`** (MIT) — `ComboBox`, `FontPicker`, `NavTree`. Golden snapshots under `snapshots/cosmic_reader_widgets/`.

## Scope

- **Licence**: MIT. Every dependency must be permissively licensed; check with `cargo tree -i <crate>` and `cargo deny check licenses` before adding one.
- **Docs reflect current state only**: committed docs (AGENTS.md, README, module docs) describe the repo as it is now. No version numbers, dates, "as of", "recently added", or migration narratives. Put that history in commit messages.

## Style

- **Style: functional**: pure functions and transformation pipelines; keep I/O at the edges. Every non-trivial pure function gets a unit test.
- **Rust formatting**: nightly rustfmt, vertical imports, one per line, grouped std/external/crate (`group_imports = "StdExternalCrate"`).
- **Testing**: `rstest` (parameterized), `assert4rs`. Inline `#[cfg(test)]` modules, co-located with the code they cover.
- **TDD**: write tests before or alongside the implementation. New behaviour = new test first. Bug fix = failing regression test first, then the fix.

## Commits and changelog

- **Commit messages**: Conventional Commits (`feat(scope):`, `fix(scope):`, `refactor(scope):`, `docs(scope):`), concise, no co-author line.
- **Before committing**: run `cargo +nightly fmt`. Never commit unformatted code.
- **CHANGELOG.md**: user-facing change (new feature, behavior change, bug fix) = entry under `[Unreleased]` (`Added`/`Changed`/`Fixed`) in the same commit.
