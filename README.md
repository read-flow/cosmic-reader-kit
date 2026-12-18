# cosmic-reader-kit

Shared building blocks for Read Flow's reading surfaces on libcosmic. MIT licensed.

| Crate | What it is |
|---|---|
| [`cosmic-reader-layout`](cosmic-reader-layout/) | HTML/XHTML parsing into content blocks (`content`), and the paginated page view: pagination, measurement, rendering, `PageView`. Has no EPUB container code and no dependency on `epub`. |
| [`cosmic-reader-widgets`](cosmic-reader-widgets/) | Shared libcosmic widgets: `ComboBox`, `FontPicker`, `NavTree`. |

The EPUB and Markdown readers that use these crates live in their own repositories. This
repository depends on no application code.

## Development

```bash
just build        # cargo build --workspace
just test         # cargo nextest run --workspace
just fmt-check    # cargo +nightly fmt --check
just check        # cargo clippy --workspace --all-targets
```

Golden snapshot tests (`cosmic-golden`) live in `cosmic-reader-widgets/snapshots/`. See
[AGENTS.md](AGENTS.md) for conventions.

## License

MIT. See [LICENSE-MIT](LICENSE-MIT).
