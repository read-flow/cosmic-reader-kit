// SPDX-License-Identifier: MIT

use cosmic::Apply;
use cosmic::Element;
use cosmic::Renderer;
use cosmic::Theme;
use cosmic::iced::Background;
use cosmic::iced::Event;
use cosmic::iced::Length;
use cosmic::iced::Point;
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
use cosmic::iced::touch;
use cosmic::theme;
use cosmic::widget;
use cosmic::widget::button;

/// A combo-box that combines a free-form text input with a floating overlay
/// list of options. The overlay is only shown while the input has focus
/// (controlled externally via `.focused()`). The dropdown is drawn on top of
/// surrounding content and is constrained to the exact width of the text
/// input.
///
/// The input shows `value`. The list shows every option, unless a
/// [`query`](Self::query) is set: then it shows only the options that contain
/// the query, case-insensitively. When no query is set, the option equal to
/// `value` is highlighted, so the current choice stays visible when the
/// dropdown reopens.
///
/// # Integrating
///
/// The application owns the state. Keep `value` and `query` in the model and
/// update them from the messages:
///
/// | Message | Model update |
/// |---|---|
/// | `on_change(text)` | `value = text`, `query = Some(text)` |
/// | `on_select(option)` | `value = option`, `query = None`, dropdown closed |
/// | `on_open` | `query = None`, dropdown open |
/// | `on_close` | `query = None`, dropdown closed |
/// | `on_clear` | `value = ""`, `query = Some("")` |
///
/// ```rust,ignore
/// ComboBox::new(&model.options, "Choose or type…", &model.value, Msg::Change)
///     .query(model.query.as_deref())
///     .on_select(Msg::Select)
///     .on_open(Msg::Open)
///     .on_close(Msg::Close)
///     .on_clear(Msg::Clear)
///     .focused(model.open)
///     .view()
/// ```
///
/// `on_select` fires when a listed option is clicked; it defaults to the
/// `on_change` callback when not set. Focus lifecycle messages (`on_open` and
/// `on_close`) let the application track the dropdown's state.
pub struct ComboBox<'a, Message> {
    options: &'a [String],
    placeholder: String,
    value: &'a str,
    query: Option<&'a str>,
    on_change: Box<dyn Fn(String) -> Message + 'a>,
    on_select: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_open: Option<Message>,
    on_close: Option<Message>,
    on_clear: Option<Message>,
    focused: bool,
    width: Length,
}

impl<'a, Message: Clone + 'static> ComboBox<'a, Message> {
    pub fn new(
        options: &'a [String],
        placeholder: impl Into<String>,
        value: &'a str,
        on_change: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            options,
            placeholder: placeholder.into(),
            value,
            query: None,
            on_change: Box::new(on_change),
            on_select: None,
            on_open: None,
            on_close: None,
            on_clear: None,
            focused: false,
            width: Length::Fill,
        }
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

    /// Message emitted when the clear icon button is pressed.  The button is
    /// only shown when the current value is non-empty.
    pub fn on_clear(mut self, msg: Message) -> Self {
        self.on_clear = Some(msg);
        self
    }

    /// The text the list is filtered by, usually the text being typed. `None`
    /// shows every option and highlights the option equal to `value`.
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

        let visible: Vec<&String> = match self.query {
            None => self.options.iter().collect(),
            Some(query) => {
                let lower = query.to_lowercase();
                self.options
                    .iter()
                    .filter(|o| o.to_lowercase().contains(&lower))
                    .collect()
            }
        };

        // Pre-compute option messages before moving on_change into text-input.
        let option_messages: Vec<(String, Message)> = if let Some(ref on_select) = self.on_select {
            visible
                .into_iter()
                .map(|opt| (opt.clone(), on_select(opt.clone())))
                .collect()
        } else {
            visible
                .into_iter()
                .map(|opt| (opt.clone(), (self.on_change)(opt.clone())))
                .collect()
        };

        let has_overlay = self.focused && !option_messages.is_empty();

        let on_close = self.on_close;
        let on_change = self.on_change;

        let mut input = widget::text_input(self.placeholder, self.value)
            .on_input(on_change)
            .width(Length::Fill);

        if let Some(msg) = on_close.clone() {
            input = input.on_unfocus(msg);
        }
        if let Some(msg) = self.on_clear.filter(|_| !self.value.is_empty()) {
            // Use zero vertical padding so the button does not increase the
            // input height compared to a combo box without a clear button.
            let clear_icon = widget::icon::from_name("edit-clear-symbolic")
                .size(16)
                .apply(button::custom)
                .class(cosmic::theme::Button::Icon)
                .on_press(msg)
                .padding([0, 4])
                .into();
            input = input.trailing_icon(clear_icon);
        }

        // Build the dropdown element — width is set to Fill here but will be
        // replaced by the actual pixel width of the text input in the overlay
        // layout pass (see DropdownOverlay::layout).
        let highlight = self.query.is_none();
        let rows: Vec<Element<'a, Message>> = option_messages
            .into_iter()
            .map(|(label, msg)| {
                let selected = highlight && label == self.value;
                button::custom(
                    widget::text(label.clone())
                        .apply(widget::container)
                        // .padding([space_xxs, space_xs])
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
        .max_height(200.0)
        .class(dropdown_container_style())
        .width(Length::Fill)
        .into();

        Element::new(ComboBoxWidget {
            text_input: input.into(),
            dropdown,
            has_overlay,
            on_open: self.on_open,
            focused: self.focused,
            width: self.width,
        })
    }
}

// ─── Custom widget ────────────────────────────────────────────────────────────

struct ComboBoxWidget<'a, Message> {
    text_input: Element<'a, Message>,
    dropdown: Element<'a, Message>,
    has_overlay: bool,
    on_open: Option<Message>,
    focused: bool,
    width: Length,
}

impl<'a, Message: Clone + 'static> Widget<Message, Theme, Renderer>
    for ComboBoxWidget<'a, Message>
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

/// Publishes `on_open` when the input is pressed while the dropdown is closed.
///
/// The text input only emits its own focus message when it gains focus. After
/// an option is picked the input keeps its focus, so a press would not reopen
/// the dropdown without this.
pub(crate) fn reopen_on_press<Message: Clone>(
    on_open: Option<&Message>,
    focused: bool,
    event: &Event,
    layout: Layout<'_>,
    cursor: mouse::Cursor,
    shell: &mut Shell<'_, Message>,
) {
    let is_press = matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    );
    if let Some(on_open) = on_open
        && !focused
        && is_press
        && cursor.is_over(layout.bounds())
    {
        shell.publish(on_open.clone());
    }
}

/// Draws the dropdown over the input's own overlay. That overlay is the input's
/// context menu, which must stay on top of the dropdown.
pub(crate) fn stack_overlays<'b, Message: 'b>(
    dropdown: overlay::Element<'b, Message, Theme, Renderer>,
    input_overlay: Option<overlay::Element<'b, Message, Theme, Renderer>>,
) -> overlay::Element<'b, Message, Theme, Renderer> {
    match input_overlay {
        Some(input_overlay) => {
            overlay::Group::with_children(vec![dropdown, input_overlay]).overlay()
        }
        None => dropdown,
    }
}

// ─── Overlay ──────────────────────────────────────────────────────────────────

pub(crate) struct DropdownOverlay<'a, 'b, Message> {
    pub(crate) content: &'b mut Element<'a, Message>,
    pub(crate) tree: &'b mut Tree,
    /// The text input the dropdown belongs to, in window coordinates.
    pub(crate) target: Rectangle,
}

impl<'a, 'b, Message: Clone + 'static> overlay::Overlay<Message, Theme, Renderer>
    for DropdownOverlay<'a, 'b, Message>
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let target = self.target;
        let space_below = (bounds.height - target.y - target.height).max(0.0);
        let space_above = target.y.max(0.0);
        let opens_below = space_below > space_above;
        let space = if opens_below {
            space_below
        } else {
            space_above
        };

        // Constrain popup to exactly the text input's pixel width.
        let limits =
            layout::Limits::new(Size::ZERO, Size::new(target.width, space)).width(target.width);
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let y = if opens_below {
            target.y + target.height
        } else {
            target.y - node.size().height
        };
        node.move_to(Point::new(target.x, y))
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        )
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &cosmic::iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.content.as_widget_mut().update(
            self.tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.bounds(),
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            self.tree,
            layout,
            cursor,
            &layout.bounds(),
            _renderer,
        )
    }
}

// ─── Styling ──────────────────────────────────────────────────────────────────

pub(crate) fn dropdown_container_style() -> cosmic::theme::Container<'static> {
    cosmic::theme::Container::custom(|theme| {
        let cosmic = theme.cosmic();
        cosmic::iced::widget::container::Style {
            background: Some(cosmic::iced::Background::Color(
                cosmic.background(false).component.base.into(),
            )),
            border: cosmic::iced::Border {
                color: cosmic.primary(false).divider.into(),
                width: 1.0,
                radius: cosmic.corner_radii.radius_s.into(),
            },
            ..Default::default()
        }
    })
}

pub(crate) fn option_button_style(selected: bool) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_focused, theme| option_style(false, selected, theme)),
        hovered: Box::new(move |_focused, theme| option_style(true, selected, theme)),
        pressed: Box::new(move |_focused, theme| option_style(true, selected, theme)),
        disabled: Box::new(move |theme| option_style(false, selected, theme)),
    }
}

pub(crate) fn option_style(
    hovered: bool,
    selected: bool,
    theme: &Theme,
) -> cosmic::widget::button::Style {
    let cosmic = theme.cosmic();
    let component = &theme.current_container().component;
    let mut style = cosmic::widget::button::Style::new();
    style.border_radius = cosmic.corner_radii.radius_s.into();
    if selected {
        style.background = Some(Background::Color(component.selected.into()));
        style.text_color = Some(component.selected_text.into());
        return style;
    }
    if hovered {
        style.background = Some(Background::Color(component.hover.into()));
    }
    style.text_color = Some(component.on.into());
    style
}

#[cfg(test)]
mod tests {
    use cosmic_golden::golden_test;

    use super::*;

    fn options() -> Vec<String> {
        vec![
            "Pride and Prejudice".into(),
            "Persuasion".into(),
            "Emma".into(),
            "Sense and Sensibility".into(),
            "Northanger Abbey".into(),
        ]
    }

    #[golden_test(400, 250)]
    fn combo_box_empty_shows_all() -> Element<'_, String> {
        let opts = options();
        ComboBox::new(&opts, "Choose or type…", "", |s| s)
            .focused(true)
            .view()
    }

    #[golden_test(400, 250, dark)]
    fn combo_box_dark() -> Element<'_, String> {
        let opts = options();
        ComboBox::new(&opts, "Choose or type…", "", |s| s)
            .focused(true)
            .view()
    }

    #[golden_test(400, 250)]
    fn combo_box_filtered() -> Element<'_, String> {
        let opts = options();
        ComboBox::new(&opts, "Choose or type…", "per", |s| s)
            .query(Some("per"))
            .focused(true)
            .view()
    }

    #[golden_test(400, 100)]
    fn combo_box_with_clear_button() -> Element<'_, String> {
        let opts = options();
        ComboBox::new(&opts, "Choose or type…", "per", |s| s)
            .on_clear(String::new())
            .view()
    }

    #[golden_test(400, 100)]
    fn combo_box_no_match_hides_list() -> Element<'_, String> {
        let opts = options();
        ComboBox::new(&opts, "Choose or type…", "xyz", |s| s)
            .query(Some("xyz"))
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

    const INPUT_Y: f32 = 15.0;

    /// Centre y of the option row at `index` in the dropdown.
    fn row_y(index: usize) -> f32 {
        38.4 + 40.4 * index as f32 + 20.0
    }

    /// Where the open context menu's "Select All" item is drawn after a
    /// right-click at the input.
    const SELECT_ALL_POINT: (f32, f32) = (150.0, 140.0);

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Change(String),
        Select(String),
        Open,
        Close,
    }

    #[derive(Default)]
    struct Model {
        options: Vec<String>,
        value: String,
        query: Option<String>,
        focused: bool,
        close_on_select: bool,
        /// Space above the combo box, which moves it down the window.
        top: f32,
    }

    fn options() -> Vec<String> {
        vec![
            "Pride and Prejudice".into(),
            "Persuasion".into(),
            "Emma".into(),
            "Sense and Sensibility".into(),
            "Northanger Abbey".into(),
        ]
    }

    fn view(model: &Model) -> Element<'_, Msg> {
        let combo = ComboBox::new(&model.options, "Choose or type…", &model.value, Msg::Change)
            .query(model.query.as_deref())
            .on_open(Msg::Open)
            .on_close(Msg::Close)
            .on_clear(Msg::Change(String::new()))
            .focused(model.focused);
        let combo = if model.close_on_select {
            combo.on_select(Msg::Select).view()
        } else {
            combo.view()
        };
        if model.top > 0.0 {
            cosmic::widget::column::with_children(vec![
                cosmic::iced::widget::Space::new()
                    .height(Length::Fixed(model.top))
                    .into(),
                combo,
            ])
            .into()
        } else {
            combo
        }
    }

    fn apply(model: &mut Model, message: Msg) {
        match message {
            Msg::Change(value) => {
                model.query = Some(value.clone());
                model.value = value;
            }
            Msg::Select(value) => {
                model.value = value;
                model.query = None;
                model.focused = false;
            }
            Msg::Open => {
                model.query = None;
                model.focused = true;
            }
            Msg::Close => {
                model.query = None;
                model.focused = false;
            }
        }
    }

    struct Combo(Driver<Model, Msg>);

    impl Combo {
        fn centre(rect: Rectangle) -> (f32, f32) {
            (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
        }

        fn new(close_on_select: bool) -> Self {
            Self(Driver::new(
                Model {
                    options: options(),
                    close_on_select,
                    ..Model::default()
                },
                view,
                apply,
            ))
        }

        fn click_input(&mut self) {
            let y = self.model.top + INPUT_Y;
            self.click((100.0, y));
        }

        fn pick(&mut self, index: usize) {
            let y = self.model.top + row_y(index);
            self.click((100.0, y));
        }
    }

    impl Deref for Combo {
        type Target = Driver<Model, Msg>;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DerefMut for Combo {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    #[test]
    fn click_reopens_dropdown_after_select() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        assert!(!d.model.focused, "picking an option closes the dropdown");

        d.click_input();

        assert!(d.model.focused, "clicking the input reopens the dropdown");
    }

    #[test]
    fn reopen_after_pick_lists_every_option_and_keeps_the_value() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);

        d.click_input();

        assert_eq!(d.model.value, "Emma");
        assert_eq!(d.focusables().len(), 1 + d.model.options.len());
    }

    #[test]
    fn reopen_highlights_the_current_option() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        d.click_input();

        let rows = d.focusables();
        let emma = Combo::centre(rows[3]);
        let persuasion = Combo::centre(rows[2]);

        assert_ne!(
            d.pixel(emma.0 as u32, emma.1 as u32),
            d.pixel(persuasion.0 as u32, persuasion.1 as u32),
            "the current option is not highlighted"
        );
    }

    #[test]
    fn typing_filters_the_list() {
        let mut d = Combo::new(false);
        d.click_input();

        d.type_text("Em");

        assert_eq!(d.focusables().len(), 1 + 1, "only Emma matches");
    }

    #[test]
    fn select_all_replaces_text_after_reopen() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        d.click_input();

        d.select_all();
        d.type_text("X");

        assert_eq!(d.model.value, "X");
        assert!(d.model.focused);
    }

    #[test]
    fn typing_after_select_edits_the_picked_text() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);

        d.type_text("X");

        assert_eq!(d.model.value, "EmmaX");
    }

    #[test]
    fn dropdown_stays_inside_window_near_the_bottom() {
        let mut d = Combo::new(false);
        d.model.top = 300.0;
        d.click_input();

        let rows: Vec<Rectangle> = d.focusables();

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
        let mut d = Combo::new(false);
        d.click_input();
        d.type_text("Em");
        let before = d.pixel(SELECT_ALL_POINT.0 as u32, SELECT_ALL_POINT.1 as u32);

        d.right_click((100.0, INPUT_Y));
        let after = d.pixel(SELECT_ALL_POINT.0 as u32, SELECT_ALL_POINT.1 as u32);

        assert_ne!(
            before, after,
            "the context menu is hidden behind the dropdown"
        );
    }

    #[test]
    #[ignore = "libcosmic text_input unfocuses when a context menu item is pressed; needs an upstream fix"]
    fn context_menu_select_all_then_backspace_clears_value() {
        let mut d = Combo::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        d.right_click((100.0, INPUT_Y));
        d.click(SELECT_ALL_POINT);

        d.named(Named::Backspace);

        assert_eq!(d.model.value, "");
    }
}
