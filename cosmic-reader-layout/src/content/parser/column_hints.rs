use super::util::find_attr;
use super::util::length_pixels;
use super::util::style_width;
use crate::content::block::ColumnHint;

/// The width an element's `width` attribute or `style` declaration asks for.
/// `None` when it asks for none, so that a column with no hint falls through
/// to the next source.
pub(super) fn width_hint(attrs: &[html5ever::Attribute]) -> Option<ColumnHint> {
    find_attr(attrs, "width")
        .or_else(|| find_attr(attrs, "style").and_then(|style| style_width(&style)))
        .map(|value| parse_column_hint(&value))
        .filter(|hint| *hint != ColumnHint::Auto)
}

/// The columns a `<col>` element covers, with the width it asks for.
pub(super) fn column_def(attrs: &[html5ever::Attribute]) -> ColumnDef {
    ColumnDef {
        span: column_span(attrs),
        hint: width_hint(attrs),
    }
}

/// The `span` attribute of a `<col>` or `<colgroup>`: at least one column,
/// and capped so that a bogus value cannot allocate without bound.
pub(super) fn column_span(attrs: &[html5ever::Attribute]) -> usize {
    find_attr(attrs, "span")
        .and_then(|span| span.trim().parse::<usize>().ok())
        .map_or(1, |span| span.clamp(1, 1000))
}

/// A `<col>` or `<colgroup>` element: the columns it covers and the width it
/// asks for, if any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ColumnDef {
    pub(super) span: usize,
    pub(super) hint: Option<ColumnHint>,
}

/// Parse a column width, from a `width` attribute or a `style` declaration.
/// Unknown units, zero and non-positive widths are `Auto`.
pub(super) fn parse_column_hint(value: &str) -> ColumnHint {
    let value = value.trim();
    if let Some(percent) = value.strip_suffix('%') {
        return percent
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|percent| percent.is_finite() && *percent > 0.0)
            .map_or(ColumnHint::Auto, ColumnHint::Percent);
    }
    length_pixels(value).map_or(ColumnHint::Auto, ColumnHint::Pixels)
}

/// The width each column of a table asks for. A `<col>` hint wins over its
/// `<colgroup>`, which wins over the first row's cell in that column.
pub(super) fn resolve_column_hints(
    cols: &[ColumnDef],
    groups: &[ColumnDef],
    first_row: &[Option<ColumnHint>],
    widest_row: usize,
) -> Vec<ColumnHint> {
    let cols = expand(cols);
    let groups = expand(groups);
    let count = widest_row.max(cols.len()).max(groups.len());
    (0..count)
        .map(|index| {
            cols.get(index)
                .copied()
                .flatten()
                .or(groups.get(index).copied().flatten())
                .or(first_row.get(index).copied().flatten())
                .unwrap_or(ColumnHint::Auto)
        })
        .collect()
}

fn expand(defs: &[ColumnDef]) -> Vec<Option<ColumnHint>> {
    defs.iter()
        .flat_map(|def| std::iter::repeat_n(def.hint, def.span.max(1)))
        .collect()
}

#[cfg(test)]
mod tests {
    use assert4rs::Assert;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("120", ColumnHint::Pixels(120.0))]
    #[case("120px", ColumnHint::Pixels(120.0))]
    #[case(" 120 px ", ColumnHint::Pixels(120.0))]
    #[case("1in", ColumnHint::Pixels(96.0))]
    #[case("50%", ColumnHint::Percent(50.0))]
    #[case("50em", ColumnHint::Auto)]
    #[case("auto", ColumnHint::Auto)]
    #[case("0", ColumnHint::Auto)]
    #[case("0%", ColumnHint::Auto)]
    #[case("-5", ColumnHint::Auto)]
    fn parses_column_hint(#[case] value: &str, #[case] expected: ColumnHint) {
        Assert::that(parse_column_hint(value)).is(expected);
    }

    #[rstest]
    #[case(&[], &[], &[], 0, &[])]
    #[case(&[], &[], &[Some(ColumnHint::Pixels(10.0))], 2, &[ColumnHint::Pixels(10.0), ColumnHint::Auto])]
    #[case(
        &[ColumnDef { span: 1, hint: Some(ColumnHint::Pixels(120.0)) }],
        &[ColumnDef { span: 1, hint: Some(ColumnHint::Pixels(50.0)) }],
        &[Some(ColumnHint::Pixels(200.0))],
        1,
        &[ColumnHint::Pixels(120.0)]
    )]
    #[case(
        &[ColumnDef { span: 1, hint: None }],
        &[ColumnDef { span: 1, hint: Some(ColumnHint::Percent(30.0)) }],
        &[Some(ColumnHint::Pixels(200.0))],
        1,
        &[ColumnHint::Percent(30.0)]
    )]
    #[case(
        &[],
        &[ColumnDef { span: 2, hint: Some(ColumnHint::Percent(30.0)) }],
        &[],
        2,
        &[ColumnHint::Percent(30.0), ColumnHint::Percent(30.0)]
    )]
    fn resolves_column_hints(
        #[case] cols: &[ColumnDef],
        #[case] groups: &[ColumnDef],
        #[case] first_row: &[Option<ColumnHint>],
        #[case] widest_row: usize,
        #[case] expected: &[ColumnHint],
    ) {
        Assert::that(resolve_column_hints(cols, groups, first_row, widest_row))
            .is(expected.to_vec());
    }
}
