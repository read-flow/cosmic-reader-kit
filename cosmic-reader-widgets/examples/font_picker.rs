// SPDX-License-Identifier: MIT

//! Shows a [`FontPicker`] wired the way an application integrates it: the
//! model holds the confirmed font, the typed text and the query, and each
//! message updates them as described in the widget's docs.
//!
//! Run with `cargo run -p cosmic-reader-widgets --example font_picker`.

use cosmic::Application;
use cosmic::Element;
use cosmic::app::Core;
use cosmic::app::Settings;
use cosmic::app::Task;
use cosmic::executor;
use cosmic::iced::Length;
use cosmic::widget;
use cosmic_reader_widgets::FontPicker;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    cosmic::app::run::<App>(Settings::default(), ())?;
    Ok(())
}

#[derive(Clone, Debug)]
pub enum Message {
    Change(String),
    Select(String),
    Open,
    Close,
    Clear,
}

pub struct App {
    core: Core,
    fonts: Vec<&'static str>,
    selected: Option<&'static str>,
    value: String,
    query: Option<String>,
    open: bool,
}

impl Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.cosmic.FontPickerExample";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let app = App {
            core,
            fonts: installed_fonts(),
            selected: None,
            value: String::new(),
            query: None,
            open: false,
        };
        (app, Task::none())
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::Change(text) => {
                self.value = text.clone();
                self.query = Some(text);
            }
            Message::Select(name) => {
                self.selected = self.fonts.iter().copied().find(|f| *f == name);
                self.value = name;
                self.query = None;
                self.open = false;
            }
            Message::Open => {
                self.query = None;
                self.open = true;
            }
            Message::Close => {
                self.value = self.selected.unwrap_or_default().to_string();
                self.query = None;
                self.open = false;
            }
            Message::Clear => {
                self.selected = None;
                self.value = String::new();
                self.query = Some(String::new());
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let picker = FontPicker::new(&self.fonts, "Choose font…", &self.value, Message::Change)
            .query(self.query.as_deref())
            .selected(self.selected.unwrap_or_default())
            .on_select(Message::Select)
            .on_open(Message::Open)
            .on_close(Message::Close)
            .on_clear(Message::Clear)
            .focused(self.open)
            .width(Length::Fixed(320.0))
            .view();

        let status = match self.selected {
            Some(name) => format!("Selected: {name}"),
            None => "No font selected".to_string(),
        };

        widget::column::with_children(vec![
            widget::text::title4("Font picker").into(),
            picker,
            widget::text::body(status).into(),
        ])
        .spacing(16)
        .padding(24)
        .into()
    }
}

/// Installed font family names, sorted and without duplicates.
///
/// The names are leaked to `'static` because the picker borrows its options
/// for the lifetime of the view. A real application would keep them in its
/// state instead.
fn installed_fonts() -> Vec<&'static str> {
    let font_system = cosmic::iced::advanced::graphics::text::font_system();
    let mut system = font_system.write().expect("font system lock");
    let mut families: Vec<String> = system
        .raw()
        .db()
        .faces()
        .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
        .collect();
    families.sort();
    families.dedup();
    families
        .into_iter()
        // Bitmap-only fonts lack the metric tables the text shaper (swash
        // 0.2.11) reads. Debug builds panic when the picker draws their names
        // in the font itself; release builds draw them with zero-width glyphs.
        .filter(|name| !name.contains("Bitmap"))
        .map(|name| &*Box::leak(name.into_boxed_str()))
        .collect()
}
