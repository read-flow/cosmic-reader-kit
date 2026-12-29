// SPDX-License-Identifier: MIT

//! A headless driver for interaction tests: it feeds synthetic events to a
//! real `UserInterface`, applies the emitted messages to a model and rebuilds
//! the view after each event, as an application does.

use cosmic::Element;
use cosmic::Renderer;
use cosmic::iced::Event;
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
use cosmic::iced::core::widget::operation::Focusable;
use cosmic::iced::runtime::UserInterface;
use cosmic::iced::runtime::user_interface::Cache;

pub(crate) const SIZE: Size = Size::new(400.0, 400.0);

pub(crate) struct Driver<S, M> {
    renderer: Renderer,
    cache: Option<Cache>,
    pub(crate) model: S,
    view: for<'a> fn(&'a S) -> Element<'a, M>,
    apply: fn(&mut S, M),
}

impl<S, M> Driver<S, M> {
    pub(crate) fn new(
        model: S,
        view: for<'a> fn(&'a S) -> Element<'a, M>,
        apply: fn(&mut S, M),
    ) -> Self {
        cosmic_golden::init();
        let renderer = cosmic::iced::futures::executor::block_on(<Renderer as Headless>::new(
            Font::default(),
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("headless renderer");
        Self {
            renderer,
            cache: None,
            model,
            view,
            apply,
        }
    }

    pub(crate) fn send(&mut self, event: Event, cursor: mouse::Cursor) {
        let messages = {
            let element = (self.view)(&self.model);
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
            (self.apply)(&mut self.model, message);
        }
    }

    pub(crate) fn click(&mut self, at: (f32, f32)) {
        self.press_and_release(mouse::Button::Left, at);
    }

    pub(crate) fn right_click(&mut self, at: (f32, f32)) {
        self.press_and_release(mouse::Button::Right, at);
    }

    fn press_and_release(&mut self, button: mouse::Button, at: (f32, f32)) {
        let cursor = mouse::Cursor::Available(Point::new(at.0, at.1));
        self.send(Event::Mouse(mouse::Event::ButtonPressed(button)), cursor);
        self.send(Event::Mouse(mouse::Event::ButtonReleased(button)), cursor);
    }

    pub(crate) fn key(
        &mut self,
        key: keyboard::Key,
        text: Option<&str>,
        modifiers: keyboard::Modifiers,
    ) {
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

    pub(crate) fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            let key = keyboard::Key::Character(c.to_string().into());
            self.key(key, Some(&c.to_string()), keyboard::Modifiers::default());
        }
    }

    pub(crate) fn select_all(&mut self) {
        let key = keyboard::Key::Character("a".into());
        self.key(key, None, keyboard::Modifiers::COMMAND);
    }

    pub(crate) fn named(&mut self, named: Named) {
        self.key(
            keyboard::Key::Named(named),
            None,
            keyboard::Modifiers::default(),
        );
    }

    /// The focusable rectangles of the view as it is laid out now, including
    /// an open dropdown's option rows.
    pub(crate) fn focusables(&mut self) -> Vec<Rectangle> {
        let element = (self.view)(&self.model);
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

    /// The RGBA pixel at `(x, y)` of the view as it is drawn now, including
    /// any open overlays.
    pub(crate) fn pixel(&mut self, x: u32, y: u32) -> [u8; 4] {
        let theme = cosmic::Theme::light();
        let base = Base::base(&theme);
        let rgba = {
            let element = (self.view)(&self.model);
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
        _state: &mut dyn Focusable,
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
