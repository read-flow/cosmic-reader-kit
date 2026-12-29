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
/// list of predefined options.  The overlay is only shown while the input has
/// focus (controlled externally via `.focused()`).  The dropdown is drawn on
/// top of surrounding content and is constrained to the exact width of the
/// text input.
///
/// Focus lifecycle messages (`on_open` / `on_close`) let the caller track
/// focus state.  `on_select` fires when a listed option is clicked; it
/// defaults to the `on_change` callback when not set.
pub struct ComboBox<'a, Message> {
    options: &'a [String],
    placeholder: String,
    value: &'a str,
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

        let lower = self.value.to_lowercase();
        let visible: Vec<&String> = if self.value.is_empty() {
            self.options.iter().collect()
        } else {
            self.options
                .iter()
                .filter(|o| o.to_lowercase().contains(&lower))
                .collect()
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
        let rows: Vec<Element<'a, Message>> = option_messages
            .into_iter()
            .map(|(label, msg)| {
                button::custom(
                    widget::text(label)
                        .apply(widget::container)
                        // .padding([space_xxs, space_xs])
                        .padding([space_xxxs, space_xs])
                        .width(Length::Fill),
                )
                .class(option_button_style())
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
        if let Some(on_open) = &self.on_open
            && !self.focused
            && is_press(event)
            && cursor.is_over(layout.bounds())
        {
            shell.publish(on_open.clone());
        }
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

        Some(match text_overlay {
            Some(text_overlay) => {
                overlay::Group::with_children(vec![dropdown, text_overlay]).overlay()
            }
            None => dropdown,
        })
    }
}

fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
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

pub(crate) fn option_button_style() -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(|_focused, theme| option_style(false, theme)),
        hovered: Box::new(|_focused, theme| option_style(true, theme)),
        pressed: Box::new(|_focused, theme| option_style(true, theme)),
        disabled: Box::new(|theme| option_style(false, theme)),
    }
}

pub(crate) fn option_style(hovered: bool, theme: &Theme) -> cosmic::widget::button::Style {
    let cosmic = theme.cosmic();
    let component = &theme.current_container().component;
    let mut style = cosmic::widget::button::Style::new();
    style.border_radius = cosmic.corner_radii.radius_s.into();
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
            .focused(true)
            .view()
    }
}

#[cfg(test)]
mod interaction_tests {
    use cosmic::iced::Font;
    use cosmic::iced::Point;
    use cosmic::iced::Rectangle;
    use cosmic::iced::Size;
    use cosmic::iced::core::Pixels;
    use cosmic::iced::core::clipboard;
    use cosmic::iced::core::keyboard;
    use cosmic::iced::core::keyboard::key::Named;
    use cosmic::iced::core::mouse;
    use cosmic::iced::core::renderer::Headless;
    use cosmic::iced::core::theme::Base;
    use cosmic::iced::core::widget;
    use cosmic::iced::runtime::UserInterface;
    use cosmic::iced::runtime::user_interface::Cache;

    use super::*;

    const SIZE: Size = Size::new(400.0, 400.0);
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
        value: String,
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

    fn view<'a>(model: &'a Model, options: &'a [String]) -> Element<'a, Msg> {
        let combo = ComboBox::new(options, "Choose or type…", &model.value, Msg::Change)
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

    /// Option rows the dropdown lays out, in window coordinates.
    #[derive(Default)]
    struct Focusables(Vec<Rectangle>);

    impl widget::Operation for Focusables {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation<()>)) {
            operate(self);
        }

        fn focusable(
            &mut self,
            _id: Option<&widget::Id>,
            bounds: Rectangle,
            _state: &mut dyn widget::operation::Focusable,
        ) {
            self.0.push(bounds);
        }
    }

    struct Noop;

    impl widget::Operation for Noop {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation<()>)) {
            operate(self);
        }
    }

    /// Drives the combo box through a real `UserInterface`, feeding events,
    /// applying the emitted messages to a model and rebuilding the view after
    /// each event, as an application does.
    struct Driver {
        renderer: cosmic::Renderer,
        cache: Option<Cache>,
        options: Vec<String>,
        model: Model,
    }

    impl Driver {
        fn new(close_on_select: bool) -> Self {
            cosmic_golden::init();
            let renderer =
                cosmic::iced::futures::executor::block_on(<cosmic::Renderer as Headless>::new(
                    Font::default(),
                    Pixels(16.0),
                    Some("tiny-skia"),
                ))
                .expect("headless renderer");
            Self {
                renderer,
                cache: None,
                options: options(),
                model: Model {
                    close_on_select,
                    ..Model::default()
                },
            }
        }

        fn send(&mut self, event: Event, cursor: mouse::Cursor) {
            let messages = {
                let element = view(&self.model, &self.options);
                let mut ui = UserInterface::build(
                    element,
                    SIZE,
                    self.cache.take().unwrap_or_default(),
                    &mut self.renderer,
                );
                let mut messages = Vec::new();
                ui.update(
                    std::slice::from_ref(&event),
                    cursor,
                    &mut self.renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
                self.cache = Some(ui.into_cache());
                messages
            };
            for message in messages {
                match message {
                    Msg::Change(value) => self.model.value = value,
                    Msg::Select(value) => {
                        self.model.value = value;
                        self.model.focused = false;
                    }
                    Msg::Open => self.model.focused = true,
                    Msg::Close => self.model.focused = false,
                }
            }
        }

        fn press_and_release(&mut self, button: mouse::Button, at: (f32, f32)) {
            let cursor = mouse::Cursor::Available(Point::new(at.0, at.1));
            self.send(Event::Mouse(mouse::Event::ButtonPressed(button)), cursor);
            self.send(Event::Mouse(mouse::Event::ButtonReleased(button)), cursor);
        }

        fn click(&mut self, at: (f32, f32)) {
            self.press_and_release(mouse::Button::Left, at);
        }

        fn right_click(&mut self, at: (f32, f32)) {
            self.press_and_release(mouse::Button::Right, at);
        }

        fn click_input(&mut self) {
            self.click((100.0, self.model.top + INPUT_Y));
        }

        fn pick(&mut self, index: usize) {
            self.click((100.0, self.model.top + row_y(index)));
        }

        /// The focusable rectangles of the view as it is laid out now,
        /// including the open dropdown's option rows.
        fn focusables(&mut self) -> Vec<Rectangle> {
            let element = view(&self.model, &self.options);
            let mut ui = UserInterface::build(
                element,
                SIZE,
                self.cache.take().unwrap_or_default(),
                &mut self.renderer,
            );
            let mut focusables = Focusables::default();
            ui.operate(&self.renderer, &mut focusables);
            self.cache = Some(ui.into_cache());
            focusables.0
        }

        fn key(&mut self, key: keyboard::Key, text: Option<&str>, modifiers: keyboard::Modifiers) {
            self.send(
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: key.clone(),
                    modified_key: key,
                    physical_key: keyboard::key::Physical::Unidentified(
                        keyboard::key::NativeCode::Unidentified,
                    ),
                    location: keyboard::Location::Standard,
                    modifiers,
                    text: text.map(Into::into),
                    repeat: false,
                }),
                mouse::Cursor::Unavailable,
            );
        }

        fn type_text(&mut self, text: &str) {
            for c in text.chars() {
                let key = keyboard::Key::Character(c.to_string().into());
                self.key(key, Some(&c.to_string()), keyboard::Modifiers::default());
            }
        }

        fn select_all(&mut self) {
            let key = keyboard::Key::Character("a".into());
            self.key(key, None, keyboard::Modifiers::COMMAND);
        }

        fn named(&mut self, named: Named) {
            self.key(
                keyboard::Key::Named(named),
                None,
                keyboard::Modifiers::default(),
            );
        }

        /// The RGBA pixel at `(x, y)` of the view as it is drawn now, including
        /// any open overlays.
        fn pixel(&mut self, x: u32, y: u32) -> [u8; 4] {
            let theme = cosmic::Theme::light();
            let base = Base::base(&theme);
            let rgba = {
                let element = view(&self.model, &self.options);
                let mut ui = UserInterface::build(
                    element,
                    SIZE,
                    self.cache.take().unwrap_or_default(),
                    &mut self.renderer,
                );
                ui.operate(&self.renderer, &mut Noop);
                ui.draw(
                    &mut self.renderer,
                    &theme,
                    &cosmic::iced::core::renderer::Style {
                        icon_color: base.text_color,
                        text_color: base.text_color,
                        scale_factor: 1.0,
                    },
                    mouse::Cursor::Unavailable,
                );
                let rgba = self.renderer.screenshot(
                    Size {
                        width: SIZE.width as u32,
                        height: SIZE.height as u32,
                    },
                    1.0,
                    base.background_color,
                );
                self.cache = Some(ui.into_cache());
                rgba
            };
            let index = (y as usize * SIZE.width as usize + x as usize) * 4;
            [
                rgba[index],
                rgba[index + 1],
                rgba[index + 2],
                rgba[index + 3],
            ]
        }
    }

    #[test]
    fn click_reopens_dropdown_after_select() {
        let mut d = Driver::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        assert!(!d.model.focused, "picking an option closes the dropdown");

        d.click_input();

        assert!(d.model.focused, "clicking the input reopens the dropdown");
    }

    #[test]
    fn select_all_replaces_text_after_reopen() {
        let mut d = Driver::new(true);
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
        let mut d = Driver::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);

        d.type_text("X");

        assert_eq!(d.model.value, "EmmaX");
    }

    #[test]
    fn dropdown_stays_inside_window_near_the_bottom() {
        let mut d = Driver::new(false);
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
        let mut d = Driver::new(false);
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
        let mut d = Driver::new(true);
        d.click_input();
        d.type_text("Em");
        d.pick(0);
        d.right_click((100.0, INPUT_Y));
        d.click(SELECT_ALL_POINT);

        d.named(Named::Backspace);

        assert_eq!(d.model.value, "");
    }
}
