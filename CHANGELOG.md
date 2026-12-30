# Changelog

All notable changes to this repository are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.5.0] - 2026-12-30

### Changed

- **Breaking:** `PageView` has a `block_spacing` field: the pixel gap drawn between the blocks of a page, and the gap pagination measures with. Struct literals that build a `PageView` need the field. The gap between the two papers of a spread is unchanged. Previously blocks were spaced by the theme's `space_xxs`.

## [0.4.0] - 2026-12-30

### Changed

- **Breaking:** `ContentBlock::Table` carries a `columns` field with the width each column asks for, and `RenderContext` has a `content_width` field. Matches of `ContentBlock::Table` that bind only `rows` need `..`.
- Tables size their columns to their content instead of giving every column an equal share, and honour the width hints their markup carries: `width` attributes on cells, `<col>` and `<colgroup>`. A table wider than the page shrinks its columns to fit rather than overflowing.

### Fixed

- Tables with a row-label column (`<th>` cells down a column) keep the heavy divider that marks the header/body boundary. Previously any row containing a header cell counted as a header row, so the heavy line was skipped when body rows carried labels.

## [0.3.0] - 2026-12-30

### Changed

- `ComboBox` and `FontPicker` filter their options by a new `query(Option<&str>)` setter, not by `value`. `value` is only the text the input shows. `None` shows every option and highlights the option equal to `value`; `Some(text)` shows the options that contain `text`. Previously the list was filtered by `value`, so reopening a picker with a selection hid every option except those containing the selected name. Integration steps are in the type docs.

### Fixed

- Reopening a `ComboBox` or `FontPicker` lists every option and highlights the current one, instead of showing only the options that match the current value.

## [0.2.1] - 2026-12-30

### Fixed

- `ComboBox` reopens its dropdown when the input is pressed after an option was picked. The input kept its internal focus after a pick, so the press emitted no `on_open` and the dropdown stayed closed.
- `ComboBox` and `FontPicker` open their dropdown above the input when there is more room above than below, instead of being cut off by the bottom of the window.
- `ComboBox` draws the input's context menu while the dropdown is open. The dropdown replaced the menu, so right-click appeared to do nothing and the next click was swallowed.
- `FontPicker` reopens its dropdown when the input is pressed after a pick, and draws the input's context menu on top of the dropdown, like `ComboBox`.
- `FontPicker` shows the text it edits. Previously it displayed the confirmed selection while the input was unfocused, so typed text was applied to a string the user could not see.

### Changed

- `FontPicker` treats `value` as the text being edited, and applications set it to a font's name when the user picks that font. Previously the widget displayed `selected` while unfocused and `value` stayed as whatever filter text was left. On startup with no selection, set `value` to an empty string, or to the font name to show it as picked.

## [0.2.0] - 2026-12-29

### Added

- `RenderContext.fonts: FontSettings` selects the fonts the reader draws with: `regular` for prose and headings, `mono` for code blocks and inline monospaced spans, which previously always used the active theme's fonts. `InlineWidget.fonts` has the same field. `FontStyle::Regular`/`FontStyle::Monospace` selects which font a span or block is drawn in, and the span factories (`paragraph_spans`, `owned_paragraph_spans`, `render_partial_paragraph`, `render_partial_preformatted`, `layout_preformatted`, `list_item_part_spans`, `footnote_paragraph_spans`, and `inline::layout_with_font`) take the settings. Set `regular` and `mono` to the active theme's fonts to keep the previous appearance.

### Changed

- `RenderContext.family` and `InlineWidget`'s font family field are replaced by `fonts: FontSettings`, and the font family parameters of the span and layout factories are replaced by `&FontSettings` and `FontStyle`. To keep the previous appearance, set `fonts: FontSettings { regular: cosmic::font::default(), mono: cosmic::font::mono() }`.

### Fixed

- Inline monospaced spans keep their bold and italic styling. Previously the font was reset to the default weight and style when a span's monospace font was applied, dropping emphasis.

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

[Unreleased]: https://github.com/read-flow/cosmic-reader-kit/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.3.0
[0.2.1]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.2.1
[0.2.0]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.2.0
[0.1.4]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.4
[0.1.3]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.3
[0.1.2]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.2
[0.1.1]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.1
[0.1.0]: https://github.com/read-flow/cosmic-reader-kit/releases/tag/v0.1.0
