// SPDX-License-Identifier: MIT

use cosmic::Apply;
use cosmic::Element;
use cosmic::Renderer;
use cosmic::Theme;
use cosmic::iced::Length;
use cosmic::iced::Rectangle;
use cosmic::iced::Size;
use cosmic::iced::Vector;
use cosmic::iced::advanced::Clipboard;
use cosmic::iced::advanced::Layout;
use cosmic::iced::advanced::Shell;
use cosmic::iced::advanced::Widget;
use cosmic::iced::advanced::layout;
use cosmic::iced::advanced::mouse;
use cosmic::iced::advanced::overlay;
use cosmic::iced::advanced::renderer;
use cosmic::iced::advanced::widget::Tree;
use cosmic::iced::font;
use cosmic::theme;
use cosmic::widget;
use cosmic::widget::button;

use crate::combo_box::DropdownOverlay;
use crate::combo_box::dropdown_container_style;
use crate::combo_box::option_button_style;
use crate::combo_box::reopen_on_press;
use crate::combo_box::stack_overlays;

/// A font-family picker combining a text input with a floating overlay list
/// where each option is rendered in its own font.
///
/// The input shows `value`, and is drawn in the font of the confirmed
/// selection (`selected`). The list shows every font, unless a
/// [`query`](Self::query) is set: then it shows only the fonts whose names
/// contain the query, case-insensitively. When no query is set, the font
/// equal to `value` is highlighted, so the current choice stays visible when
/// the dropdown reopens.
///
/// # Integrating
///
/// The application owns the state. Keep the confirmed font (`selected`), the
/// text (`value`) and the `query` in the model, and update them from the
/// messages:
///
/// | Message | Model update |
/// |---|---|
/// | `on_change(text)` | `value = text`, `query = Some(text)` |
/// | `on_select(font)` | `selected = font`, `value = font`, `query = None`, dropdown closed |
/// | `on_open` | `query = None`, dropdown open |
/// | `on_close` | `value = selected`, `query = None`, dropdown closed |
/// | `on_clear` | `selected = None`, `value = ""`, `query = Some("")` |
///
/// `on_close` restores the confirmed font, so text typed but not picked is
/// discarded when the user leaves the input.
///
/// ```rust,ignore
/// FontPicker::new(&model.fonts, "Choose font…", &model.value, Msg::Change)
///     .selected(model.selected)
///     .query(model.query.as_deref())
///     .on_select(Msg::Select)
///     .on_open(Msg::Open)
///     .on_close(Msg::Close)
///     .on_clear(Msg::Clear)
///     .focused(model.open)
///     .view()
/// ```
///
/// `on_select` fires when a listed font is clicked; it defaults to the
/// `on_change` callback when not set.
pub struct FontPicker<'a, Message> {
    options: &'a [&'static str],
    placeholder: String,
    value: &'a str,
    query: Option<&'a str>,
    selected: Option<&'static str>,
    on_change: Box<dyn Fn(String) -> Message + 'a>,
    on_select: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_open: Option<Message>,
    on_close: Option<Message>,
    on_clear: Option<Message>,
    focused: bool,
    width: Length,
}

impl<'a, Message: Clone + 'static> FontPicker<'a, Message> {
    pub fn new(
        options: &'a [&'static str],
        placeholder: impl Into<String>,
        value: &'a str,
        on_change: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            options,
            placeholder: placeholder.into(),
            value,
            query: None,
            selected: None,
            on_change: Box::new(on_change),
            on_select: None,
            on_open: None,
            on_close: None,
            on_clear: None,
            focused: false,
            width: Length::Fill,
        }
    }

    /// The confirmed font selection — drives the font used to render the text input.
    pub fn selected(mut self, name: &'static str) -> Self {
        self.selected = Some(name);
        self
    }

    /// Callback fired when an option row is clicked (defaults to `on_change`).
    pub fn on_select(mut self, on_select: impl Fn(String) -> Message + 'a) -> Self {
        self.on_select = Some(Box::new(on_select));
        self
    }

    /// Message emitted when the input is pressed while the dropdown is not
    /// [`focused`](Self::focused), so a press reopens it even when the input
    /// kept its internal focus after a selection.
    pub fn on_open(mut self, msg: Message) -> Self {
        self.on_open = Some(msg);
        self
    }

    /// Message emitted when the input loses focus or the popup is dismissed.
    pub fn on_close(mut self, msg: Message) -> Self {
        self.on_close = Some(msg);
        self
    }

    /// Message emitted when the clear icon button is pressed.
    pub fn on_clear(mut self, msg: Message) -> Self {
        self.on_clear = Some(msg);
        self
    }

    /// The text the list is filtered by, usually the text being typed. `None`
    /// shows every font and highlights the font equal to `value`.
    pub fn query(mut self, query: Option<&'a str>) -> Self {
        self.query = query;
        self
    }

    /// Controls whether the option overlay is currently shown.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let cosmic::cosmic_theme::Spacing {
            space_xxxs,
            space_xs,
            ..
        } = theme::active().cosmic().spacing;

        let visible: Vec<&'static str> = match self.query {
            None => self.options.to_vec(),
            Some(query) => {
                let lower = query.to_lowercase();
                self.options
                    .iter()
                    .copied()
                    .filter(|o| o.to_lowercase().contains(&lower))
                    .collect()
            }
        };

        let option_messages: Vec<(&'static str, Message)> =
            if let Some(ref on_select) = self.on_select {
                visible
                    .into_iter()
                    .map(|name| (name, on_select(name.to_string())))
                    .collect()
            } else {
                visible
                    .into_iter()
                    .map(|name| (name, (self.on_change)(name.to_string())))
                    .collect()
            };

        let has_overlay = self.focused && !option_messages.is_empty();

        let on_close = self.on_close;
        let on_change = self.on_change;

        let input_font = self
            .selected
            .map(|name| cosmic::iced::Font {
                family: font::Family::Name(name),
                ..cosmic::iced::Font::DEFAULT
            })
            .unwrap_or(cosmic::iced::Font::DEFAULT);

        let mut input = widget::text_input(self.placeholder, self.value)
            .font(input_font)
            .on_input(on_change)
            .width(Length::Fill);

        if let Some(msg) = on_close.clone() {
            input = input.on_unfocus(msg);
        }
        if let Some(msg) = self.on_clear.filter(|_| !self.value.is_empty()) {
            let clear_icon = widget::icon::from_name("edit-clear-symbolic")
                .size(16)
                .apply(button::custom)
                .class(cosmic::theme::Button::Icon)
                .on_press(msg)
                .padding([0, 4])
                .into();
            input = input.trailing_icon(clear_icon);
        }

        let highlight = self.query.is_none();
        let value = self.value;
        let rows: Vec<Element<'a, Message>> = option_messages
            .into_iter()
            .map(|(name, msg)| {
                let selected = highlight && name == value;
                let item_font = cosmic::iced::Font {
                    family: font::Family::Name(name),
                    ..cosmic::iced::Font::DEFAULT
                };
                button::custom(
                    widget::text(name)
                        .font(item_font)
                        .apply(widget::container)
                        .padding([space_xxxs, space_xs])
                        .width(Length::Fill),
                )
                .class(option_button_style(selected))
                .width(Length::Fill)
                .on_press(msg)
                .into()
            })
            .collect();

        let dropdown: Element<'a, Message> = widget::container(widget::scrollable::vertical(
            widget::column::with_children(rows),
        ))
        .max_height(400.0)
        .class(dropdown_container_style())
        .width(Length::Fill)
        .into();

        Element::new(FontPickerWidget {
            text_input: input.into(),
            dropdown,
            has_overlay,
            on_open: self.on_open,
            focused: self.focused,
            width: self.width,
        })
    }
}

// ─── Inner widget ─────────────────────────────────────────────────────────────

struct FontPickerWidget<'a, Message> {
    text_input: Element<'a, Message>,
    dropdown: Element<'a, Message>,
    has_overlay: bool,
    on_open: Option<Message>,
    focused: bool,
    width: Length,
}

impl<'a, Message: Clone + 'static> Widget<Message, Theme, Renderer>
    for FontPickerWidget<'a, Message>
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(self.width);
        self.text_input
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.text_input.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        )
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.text_input), Tree::new(&self.dropdown)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut [&mut self.text_input, &mut self.dropdown]);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.text_input
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &cosmic::iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        reopen_on_press(
            self.on_open.as_ref(),
            self.focused,
            event,
            layout,
            cursor,
            shell,
        );
        self.text_input.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.text_input.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let bounds = layout.bounds();
        let (text_trees, dropdown_trees) = tree.children.split_at_mut(1);
        let text_overlay = self.text_input.as_widget_mut().overlay(
            &mut text_trees[0],
            layout,
            renderer,
            viewport,
            translation,
        );
        if !self.has_overlay {
            return text_overlay;
        }

        let dropdown = overlay::Element::new(Box::new(DropdownOverlay {
            content: &mut self.dropdown,
            tree: &mut dropdown_trees[0],
            target: bounds + translation,
        }));
        Some(stack_overlays(dropdown, text_overlay))
    }
}

#[cfg(test)]
mod tests {
    use cosmic_golden::golden_test;

    use super::*;

    // Only fonts bundled by cosmic-golden: entries render in their own face,
    // and host-installed fonts would make the goldens machine-dependent.
    const TEST_FONTS: &[&str] = &["Noto Sans", "Noto Serif", "Noto Sans Mono"];

    #[golden_test(400, 80)]
    fn font_picker_closed() -> cosmic::Element<'static, String> {
        FontPicker::new(TEST_FONTS, "Choose font…", "Noto Serif", |s| s)
            .selected("Noto Serif")
            .view()
    }

    #[golden_test(400, 500)]
    fn font_picker_open() -> cosmic::Element<'static, String> {
        FontPicker::new(TEST_FONTS, "Choose font…", "", |s| s)
            .selected("Noto Serif")
            .focused(true)
            .view()
    }

    #[golden_test(400, 500, dark)]
    fn font_picker_open_dark() -> cosmic::Element<'static, String> {
        FontPicker::new(TEST_FONTS, "Choose font…", "", |s| s)
            .selected("Noto Serif")
            .focused(true)
            .view()
    }

    #[golden_test(400, 500)]
    fn font_picker_filtered() -> cosmic::Element<'static, String> {
        FontPicker::new(TEST_FONTS, "Choose font…", "Ser", |s| s)
            .query(Some("Ser"))
            .selected("Noto Serif")
            .focused(true)
            .view()
    }
}

#[cfg(test)]
mod interaction_tests {
    use std::ops::Deref;
    use std::ops::DerefMut;

    use cosmic::iced::Length;
    use cosmic::iced::Rectangle;
    use cosmic::iced::core::keyboard::key::Named;

    use super::*;
    use crate::test_support::Driver;
    use crate::test_support::SIZE;

    const OPTIONS: &[&str] = &["Noto Sans", "Noto Serif", "Noto Sans Mono"];

    /// Where the context menu's "Select All" item lands for a right-click on
    /// the input at the top of the window (cosmic draws the menu below it).
    const SELECT_ALL_POINT: (f32, f32) = (150.0, 140.0);

    #[derive(Clone, Debug)]
    enum Msg {
        Change(String),
        Select(&'static str),
        Open,
        Close,
    }

    #[derive(Default)]
    struct Model {
        value: String,
        query: Option<String>,
        selected: Option<&'static str>,
        focused: bool,
        close_on_select: bool,
        /// Space above the picker, which moves it down the window.
        top: f32,
    }

    fn view(model: &Model) -> Element<'_, Msg> {
        let picker = FontPicker::new(OPTIONS, "Choose font…", &model.value, |value| {
            Msg::Change(value)
        })
        .query(model.query.as_deref())
        .on_open(Msg::Open)
        .on_close(Msg::Close)
        .focused(model.focused);
        let picker = match model.selected {
            Some(name) => picker.selected(name),
            None => picker,
        };
        let picker = if model.close_on_select {
            picker
                .on_select(|name| {
                    Msg::Select(OPTIONS.iter().copied().find(|o| *o == name).unwrap())
                })
                .view()
        } else {
            picker.view()
        };
        if model.top > 0.0 {
            cosmic::widget::column::with_children(vec![
                cosmic::iced::widget::Space::new()
                    .height(Length::Fixed(model.top))
                    .into(),
                picker,
            ])
            .into()
        } else {
            picker
        }
    }

    fn apply(model: &mut Model, message: Msg) {
        match message {
            Msg::Change(value) => {
                model.query = Some(value.clone());
                model.value = value;
            }
            Msg::Select(name) => {
                model.selected = Some(name);
                model.value = name.to_string();
                model.query = None;
                model.focused = false;
            }
            Msg::Open => {
                model.query = None;
                model.focused = true;
            }
            Msg::Close => {
                model.value = model.selected.unwrap_or_default().to_string();
                model.query = None;
                model.focused = false;
            }
        }
    }

    struct Picker(Driver<Model, Msg>);

    impl Picker {
        fn new(close_on_select: bool) -> Self {
            Self(Driver::new(
                Model {
                    close_on_select,
                    ..Model::default()
                },
                view,
                apply,
            ))
        }

        /// The input is the first focusable, and option rows follow it.
        fn rect(&mut self, index: usize) -> Rectangle {
            self.focusables()[index]
        }

        fn centre(rect: Rectangle) -> (f32, f32) {
            (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
        }

        fn click_input(&mut self) {
            let at = Self::centre(self.rect(0));
            self.click(at);
        }

        fn pick(&mut self, index: usize) {
            let at = Self::centre(self.rect(index + 1));
            self.click(at);
        }
    }

    impl Deref for Picker {
        type Target = Driver<Model, Msg>;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DerefMut for Picker {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    #[test]
    fn click_reopens_dropdown_after_select() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        assert!(!d.model.focused, "picking an option closes the dropdown");

        d.click_input();

        assert!(d.model.focused, "clicking the input reopens the dropdown");
    }

    #[test]
    fn select_all_replaces_the_picked_name() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        d.click_input();

        d.select_all();
        d.type_text("Mono");

        assert_eq!(d.model.value, "Mono");
    }

    #[test]
    fn dropdown_stays_inside_window_near_the_bottom() {
        let mut d = Picker::new(false);
        d.model.top = 300.0;
        d.click_input();

        let rows = d.focusables();

        assert!(rows.len() > 1, "the dropdown is open");
        for row in rows {
            assert!(
                row.y >= 0.0 && row.y + row.height <= SIZE.height,
                "option row {row:?} is cut off by the window"
            );
        }
    }

    #[test]
    fn context_menu_is_drawn_while_dropdown_is_open() {
        let mut d = Picker::new(false);
        d.click_input();
        d.type_text("Ser");
        let input = d.rect(0);
        let at = Picker::centre(input);
        let before = d.pixel(90, 120);

        d.right_click((60.0, at.1));
        let after = d.pixel(90, 120);

        assert_ne!(
            before, after,
            "the context menu is hidden behind the dropdown"
        );
    }

    #[test]
    fn select_all_then_delete_clears_value() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        d.click_input();

        d.select_all();
        d.named(Named::Backspace);

        assert_eq!(d.model.value, "");
    }

    #[test]
    #[ignore = "libcosmic text_input unfocuses when a context menu item is pressed; needs an upstream fix"]
    fn context_menu_select_all_then_delete_clears_value() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        let input = d.rect(0);
        let at = Picker::centre(input);
        d.right_click((at.0, at.1));

        // The context menu is drawn below the input; click its "Select All"
        // item, then delete the selection.
        d.click(SELECT_ALL_POINT);
        d.named(Named::Backspace);

        assert_eq!(d.model.value, "");
    }

    /// The user's reported flow: pick a font, reopen the dropdown, select all
    /// with Cmd+A, then delete. The value — and with it the displayed text and
    /// the dropdown filter — must clear.
    #[test]
    fn reopen_after_pick_lists_every_font_and_keeps_the_value() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);

        d.click_input();

        assert_eq!(d.model.value, "Noto Serif");
        assert_eq!(d.focusables().len(), 1 + OPTIONS.len());
    }

    #[test]
    fn reopen_highlights_the_current_font() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        d.click_input();

        let rows = d.focusables();
        let serif = Picker::centre(rows[2]);
        let sans = Picker::centre(rows[1]);

        assert_ne!(
            d.pixel(serif.0 as u32, serif.1 as u32),
            d.pixel(sans.0 as u32, sans.1 as u32),
            "the current font is not highlighted"
        );
    }

    #[test]
    fn typing_filters_the_list() {
        let mut d = Picker::new(false);
        d.click_input();

        d.type_text("Mono");

        assert_eq!(d.focusables().len(), 1 + 1, "only Noto Sans Mono matches");
    }

    #[test]
    fn select_all_then_backspace_clears_value() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        d.click_input();

        d.select_all();
        d.named(Named::Backspace);

        assert_eq!(d.model.value, "");
    }

    /// The same flow with Cmd+X (cut) instead of Backspace.
    #[test]
    fn select_all_then_cut_clears_value() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);
        d.click_input();

        d.select_all();
        let key = cosmic::iced::core::keyboard::Key::Character("x".into());
        d.key(key, None, cosmic::iced::core::keyboard::Modifiers::COMMAND);

        assert_eq!(d.model.value, "");
    }

    #[test]
    fn typing_after_select_edits_the_picked_name() {
        let mut d = Picker::new(true);
        d.click_input();
        d.type_text("Ser");
        d.pick(0);

        d.type_text("X");

        assert_eq!(d.model.value, "Noto SerifX");
    }
}
