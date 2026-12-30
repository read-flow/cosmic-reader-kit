//! Table column widths, computed from the table's content and the width
//! hints its markup carries. The result is one width per column, summing to
//! the table's content width, so pagination and rendering agree on where
//! every column ends.

use cosmic::iced::widget::rich_text;

use crate::content::ColumnHint;
use crate::content::InlineStyle;
use crate::content::TableCell;
use crate::content::TextSpan;
use crate::measure::BlockMeasurer;
use crate::render::FontStyle;
use crate::render::RenderContext;
use crate::render::cell_spans;
use crate::render::styled_span;

/// [`column_widths`] with a throwaway measurer, for drawing paths that have no
/// measurer to pass. The same inputs always give the same widths, so the
/// widths drawn match the widths pagination measured with.
pub fn widths_for(
    columns: &[ColumnHint],
    rows: &[Vec<TableCell>],
    ctx: &RenderContext<'_>,
) -> Vec<f32> {
    column_widths(
        columns,
        rows,
        ctx.content_width,
        ctx,
        &mut BlockMeasurer::default(),
    )
}

/// The width of each column of a table drawn `content_width` pixels wide.
///
/// Columns without a hint are sized from their content: the widest unwrapped
/// cell when the table fits, shrinking toward the widest unbreakable word
/// when it does not. A hint is a preferred width, never below the column's
/// min-content width. The widths always sum to `content_width`, unless the
/// min-content widths alone do not fit, in which case they are scaled down
/// together.
pub fn column_widths(
    columns: &[ColumnHint],
    rows: &[Vec<TableCell>],
    content_width: f32,
    ctx: &RenderContext<'_>,
    measurer: &mut BlockMeasurer,
) -> Vec<f32> {
    let count = columns
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    if count == 0 || content_width <= 0.0 {
        return vec![0.0; count];
    }

    let mut mins: Vec<f32> = vec![0.0; count];
    let mut maxs: Vec<f32> = vec![0.0; count];
    for row in rows {
        for (index, cell) in row.iter().enumerate().take(count) {
            mins[index] = mins[index].max(min_content_width(cell, ctx, measurer));
            maxs[index] = maxs[index].max(max_content_width(cell, ctx, measurer));
        }
    }

    let min_total: f32 = mins.iter().sum();
    if min_total >= content_width {
        // Even the unbreakable words do not fit: scale everything down.
        let scale = content_width / min_total;
        return mins.iter().map(|min| min * scale).collect();
    }

    // Resolve hints to pixels, floored at the column's min-content width.
    let resolved: Vec<Option<f32>> = columns
        .iter()
        .zip(&mins)
        .map(|(hint, min)| match hint {
            ColumnHint::Auto => None,
            ColumnHint::Pixels(pixels) => Some(pixels.max(*min)),
            ColumnHint::Percent(percent) => Some((content_width * percent / 100.0).max(*min)),
        })
        .collect();

    // A hint is the column's width; an unhinted column starts at its
    // min-content width and grows with its content below.
    let mut widths: Vec<f32> = (0..count)
        .map(|index| resolved[index].unwrap_or(mins[index]))
        .collect();
    let total: f32 = widths.iter().sum();

    if total > content_width {
        // Shrink toward the min-content floors, in proportion to slack.
        let slack_total: f32 = widths
            .iter()
            .zip(&mins)
            .map(|(width, min)| (width - min).max(0.0))
            .sum();
        if slack_total > 0.0 {
            let scale = (content_width - min_total) / slack_total;
            for (width, min) in widths.iter_mut().zip(&mins) {
                *width = *min + (*width - min).max(0.0) * scale;
            }
        } else {
            let scale = content_width / total;
            for width in widths.iter_mut() {
                *width *= scale;
            }
        }
        return widths;
    }

    // What is left is shared by the unhinted columns, in proportion to how
    // much content they hold.
    let remainder = content_width - total;
    let unhinted: Vec<usize> = (0..count)
        .filter(|index| resolved[*index].is_none())
        .collect();
    if !unhinted.is_empty() && remainder > 0.0 {
        let content_total: f32 = unhinted.iter().map(|index| maxs[*index]).sum();
        if content_total > 0.0 {
            for index in &unhinted {
                widths[*index] += remainder * maxs[*index] / content_total;
            }
        } else {
            let share = remainder / unhinted.len() as f32;
            for index in &unhinted {
                widths[*index] += share;
            }
        }
    }

    widths
}

/// The widest unwrapped cell in the column set, drawn as the renderer draws
/// it. Images contribute their natural width.
fn max_content_width(
    cell: &TableCell,
    ctx: &RenderContext<'_>,
    measurer: &mut BlockMeasurer,
) -> f32 {
    let mut width = image_width(cell);
    let spans = cell_spans(cell, ctx);
    if !spans.is_empty() {
        let element = rich_text(spans).size(ctx.font_size).into();
        width = width.max(measurer.natural_width(element));
    }
    width
}

/// The widest unbreakable token in the cell: each whitespace-separated word
/// and each image, drawn as the renderer draws them.
fn min_content_width(
    cell: &TableCell,
    ctx: &RenderContext<'_>,
    measurer: &mut BlockMeasurer,
) -> f32 {
    let mut width = image_width(cell);
    let words: Vec<&str> = if cell.spans.is_empty() {
        cell.text.split_whitespace().collect()
    } else {
        cell.spans
            .iter()
            .flat_map(|span| span.text.split_whitespace())
            .collect()
    };
    for word in words {
        let mut ts = cell.spans.first().cloned().unwrap_or(TextSpan {
            origins: Vec::new(),
            image: None,
            text: String::new(),
            style: InlineStyle::default(),
            link: None,
            color: None,
            font_size_em: None,
        });
        ts.text = word.to_string();
        ts.origins = Vec::new();
        ts.image = None;
        if cell.is_header {
            ts.style.bold = true;
        }
        let element = rich_text(vec![styled_span(
            &ts,
            &ctx.fonts,
            FontStyle::Regular,
            ctx.font_size,
        )])
        .size(ctx.font_size)
        .into();
        width = width.max(measurer.natural_width(element));
    }
    width
}

/// The natural width of the images in the cell, if any.
fn image_width(cell: &TableCell) -> f32 {
    cell.spans
        .iter()
        .filter_map(|span| span.image.as_ref())
        .map(|image| image.natural_width as f32)
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rstest::rstest;

    use super::*;
    use crate::content::InlineImage;
    use crate::render::FontSettings;

    const EPSILON: f32 = 0.5;

    fn ctx() -> RenderContext<'static> {
        RenderContext {
            justify_paragraphs: false,
            font_size: 16.0,
            content_width: 400.0,
            fonts: FontSettings::default(),
            max_image_height: 200.0,
            copy_code_label: String::new,
            open_image_label: || "Open image".into(),
            open_link_label: || "Open link".into(),
            image_handles: Box::leak(Default::default()),
            inline_image_handles: Box::leak(Default::default()),
        }
    }

    fn cell(text: &str) -> TableCell {
        TableCell {
            text: text.to_string(),
            spans: Vec::new(),
            is_header: false,
        }
    }

    fn header_cell(text: &str) -> TableCell {
        TableCell {
            text: text.to_string(),
            spans: Vec::new(),
            is_header: true,
        }
    }

    fn image_cell(natural_width: u32) -> TableCell {
        TableCell {
            text: String::new(),
            spans: vec![TextSpan {
                origins: Vec::new(),
                image: Some(InlineImage {
                    id: 0,
                    alt: "image".into(),
                    data: Some(Arc::from(&b"png"[..])),
                    media_type: Some("image/png".into()),
                    natural_width,
                    natural_height: 10,
                }),
                text: "\u{fffc}".into(),
                style: InlineStyle::default(),
                link: None,
                color: None,
                font_size_em: None,
            }],
            is_header: false,
        }
    }

    fn widths(columns: &[ColumnHint], rows: Vec<Vec<TableCell>>, content_width: f32) -> Vec<f32> {
        let ctx = ctx();
        let mut measurer = BlockMeasurer::default();
        column_widths(columns, &rows, content_width, &ctx, &mut measurer)
    }

    fn assert_sums_to(result: &[f32], content_width: f32) {
        let total: f32 = result.iter().sum();
        assert!(
            (total - content_width).abs() < EPSILON,
            "widths sum to {total}, expected {content_width}"
        );
    }

    #[test]
    fn no_hints_sizes_columns_by_content() {
        let rows = vec![vec![cell("a"), cell("a very long column of text")]];
        let result = widths(&[ColumnHint::Auto; 2], rows, 400.0);
        assert_sums_to(&result, 400.0);
        assert!(
            result[1] > result[0],
            "the column with more content should be wider: {result:?}"
        );
    }

    #[test]
    fn content_that_overflows_still_fits_the_width() {
        let long = "x".repeat(400);
        let rows = vec![vec![cell(&long), cell(&long)]];
        let result = widths(&[ColumnHint::Auto; 2], rows, 200.0);
        assert_sums_to(&result, 200.0);
    }

    #[rstest]
    #[case(ColumnHint::Pixels(150.0), 150.0)]
    #[case(ColumnHint::Percent(50.0), 200.0)]
    fn honored_hints(#[case] hint: ColumnHint, #[case] expected: f32) {
        let rows = vec![vec![cell("a"), cell("b")]];
        let result = widths(&[ColumnHint::Auto, hint], rows, 400.0);
        assert_sums_to(&result, 400.0);
        assert!(
            (result[1] - expected).abs() < EPSILON,
            "expected column 1 to be {expected}, got {:?}",
            result[1]
        );
    }

    #[test]
    fn hints_wider_than_the_table_are_scaled_down() {
        let rows = vec![vec![cell("a"), cell("b")]];
        let result = widths(
            &[ColumnHint::Pixels(1000.0), ColumnHint::Percent(100.0)],
            rows,
            300.0,
        );
        assert_sums_to(&result, 300.0);
    }

    #[test]
    fn hint_below_min_content_is_clamped() {
        // "supercalifragilistic" cannot wrap below its own width.
        let rows = vec![vec![cell("supercalifragilistic")]];
        let result = widths(&[ColumnHint::Pixels(10.0)], rows, 400.0);
        assert!(
            result[0] >= 100.0,
            "the column should be at least as wide as its longest word: {:?}",
            result[0]
        );
        // A single hinted column may be narrower than the page: the table
        // shrinks to the width the markup asks for.
        assert!(result[0] <= 400.0 + EPSILON);
    }

    #[test]
    fn unbreakable_word_wider_than_the_page_does_not_panic() {
        let long = "w".repeat(500);
        let rows = vec![vec![cell(&long)]];
        let result = widths(&[ColumnHint::Auto], rows, 100.0);
        assert_sums_to(&result, 100.0);
    }

    #[test]
    fn header_cells_are_measured_bold() {
        let text = "Width";
        let rows = vec![vec![header_cell(text), cell(text)]];
        let result = widths(&[ColumnHint::Auto; 2], rows, 400.0);
        assert!(
            result[0] > result[1],
            "the bold header should be wider than the same text: {result:?}"
        );
    }

    #[test]
    fn image_cells_use_their_natural_width() {
        let rows = vec![vec![image_cell(300), cell("a")]];
        let result = widths(&[ColumnHint::Auto; 2], rows, 400.0);
        assert_sums_to(&result, 400.0);
        assert!(
            result[0] >= 300.0 - EPSILON,
            "the image column should keep its natural width: {result:?}"
        );
    }

    #[test]
    fn empty_table_has_no_columns() {
        let result = widths(&[], vec![], 400.0);
        assert!(result.is_empty());
    }
}
