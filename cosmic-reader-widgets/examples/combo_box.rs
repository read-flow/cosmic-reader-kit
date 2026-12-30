// SPDX-License-Identifier: MIT

//! Shows a [`ComboBox`] wired the way an application integrates it: the model
//! holds the value, the query and the dropdown state, and each message
//! updates them as described in the widget's docs.
//!
//! Run with `cargo run -p cosmic-reader-widgets --example combo_box`.

use cosmic::Application;
use cosmic::Element;
use cosmic::app::Core;
use cosmic::app::Settings;
use cosmic::app::Task;
use cosmic::executor;
use cosmic::iced::Length;
use cosmic::widget;
use cosmic_reader_widgets::ComboBox;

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
    options: Vec<String>,
    value: String,
    query: Option<String>,
    open: bool,
}

impl Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.cosmic.ComboBoxExample";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let app = App {
            core,
            options: [
                "Pride and Prejudice",
                "Persuasion",
                "Emma",
                "Sense and Sensibility",
                "Northanger Abbey",
                "Mansfield Park",
                "Jane Eyre",
                "Wuthering Heights",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            value: "Emma".to_string(),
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
            Message::Select(option) => {
                self.value = option;
                self.query = None;
                self.open = false;
            }
            Message::Open => {
                self.query = None;
                self.open = true;
            }
            Message::Close => {
                self.query = None;
                self.open = false;
            }
            Message::Clear => {
                self.value = String::new();
                self.query = Some(String::new());
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let combo = ComboBox::new(
            &self.options,
            "Choose or type…",
            &self.value,
            Message::Change,
        )
        .query(self.query.as_deref())
        .on_select(Message::Select)
        .on_open(Message::Open)
        .on_close(Message::Close)
        .on_clear(Message::Clear)
        .focused(self.open)
        .width(Length::Fixed(320.0))
        .view();

        widget::column::with_children(vec![
            widget::text::title4("Combo box").into(),
            combo,
            widget::text::body(format!("Value: {}", self.value)).into(),
        ])
        .spacing(16)
        .padding(24)
        .into()
    }
}
