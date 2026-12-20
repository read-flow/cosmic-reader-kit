# Changelog

All notable changes to this repository are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.4] - 2026-12-20

### Fixed

- Preformatted (code) blocks now honour their `style.font_size_em`, matching paragraph behaviour. Previously the em multiplier was ignored, so a `pre` with `font-size: 0.85em` in its stylesheet rendered at the full body size.

## [0.1.3] - 2026-12-19

### Changed

- `cosmic-text` 0.19.0 is taken from crates.io instead of the pop-os git tag. The source is identical.

## [0.1.2] - 2026-12-19

### Changed

- Dependency updates: `image` 0.25.10, `rstest` 0.29.1, `cosmic-golden` 0.8.0.

## [0.1.1] - 2026-12-19

### Changed

- Clippy autofixes and rustfmt. No behaviour change.

## [0.1.0] - 2026-12-18

### Added

- `cosmic-reader-layout` and `cosmic-reader-widgets`, split out of the Read Flow repository.

[Unreleased]: https://github.com/read-flow/cosmic-reader-kit/compare/v0.1.4...HEAD
[0.1.4]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.4
[0.1.3]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.3
[0.1.2]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.2
[0.1.1]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.1
[0.1.0]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.0
