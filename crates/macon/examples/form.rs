//! A form that knows whether it is saved. Ctrl+S saves, the title of the window shows changes, and closing the window
//! asks about them, in the title too: a minimized window shows nothing else.
//!
//! Saving keeps nothing: a real application would write a file in `update`. The text fields copy, cut and paste with
//! Ctrl+C, Ctrl+X and Ctrl+V, and with Ctrl+Insert, Shift+Delete and Shift+Insert. A shortcut on one of these keys would
//! take it from them.
//!
//! Run: `cargo run -p macon-sdk --example form`.

use macon::app::UiCx;
use macon::prelude::*;
use macon::widgets::{Modal, TextInput};

/// What the widgets and the window can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// The text of the name field changed.
    Name(String),
    /// The text of the notes changed.
    Notes(String),
    /// Keep the changes.
    Save,
    /// The user asks to close the window.
    Close,
    /// Close the question and go on.
    Stay,
    /// Close the window without saving.
    Discard,
}

/// The state of the application.
#[derive(Default)]
pub struct Form {
    /// The text of the name field.
    pub name: String,
    /// The text of the notes.
    pub notes: String,
    /// Something changed since the last save.
    pub unsaved: bool,
    /// The question about unsaved changes is open.
    pub asking: bool,
}

impl Ui for Form {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(name) => (self.name, self.unsaved) = (name, true),
            Msg::Notes(notes) => (self.notes, self.unsaved) = (notes, true),
            // Ctrl+S also works while the question is open, and answers it.
            Msg::Save => (self.unsaved, self.asking) = (false, false),
            Msg::Stay => self.asking = false,
            Msg::Close | Msg::Discard => {} // handled in `on_message`
        }
    }

    // Only for messages that need the window; the others go to `update`.
    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Close if self.unsaved => self.asking = true,
            Msg::Close | Msg::Discard => cx.exit(),
            msg => self.update(msg),
        }
    }

    fn view(&self) -> Element<Msg> {
        // The question is in front of the fields, which stay where they are, so the focus comes back to them.
        let mut layers = vec![self.fields().with_key("fields")];
        if self.asking {
            layers.push(question().with_key("question"));
        }
        stack(layers)
    }
}

impl Form {
    fn fields(&self) -> Element<Msg> {
        let status = if self.unsaved {
            "Unsaved changes"
        } else {
            "No unsaved changes"
        };
        // The placeholder is an option of `TextInput`, so this field has the long form of `input`.
        let name = TextInput::new(&self.name, Msg::Name).placeholder("Your name");
        column([
            label("Name").caption(),
            Element::text_input(name).with_key("name"),
            label("Notes").caption(),
            textarea(&self.notes, Msg::Notes).with_key("notes"),
            row([
                label(status).caption(),
                button("Save", Msg::Save).primary().with_key("save"),
            ])
            .fill_width()
            .align_center()
            .justify_between()
            .with_key("actions"),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(8.0)
    }

    fn window_title(&self) -> String {
        let name = if self.name.is_empty() {
            "Form"
        } else {
            &self.name
        };
        // The user can close a minimized window from the task bar. It does not draw the question, but its title is seen.
        let question = if self.asking {
            "Discard the changes? - "
        } else {
            ""
        };
        format!("{question}{name}{}", if self.unsaved { " *" } else { "" })
    }
}

/// The question about unsaved changes. Escape answers it like its first button, which gets the focus.
fn question() -> Element<Msg> {
    let content = column([
        label("Discard the changes?").title(),
        row([
            button("Keep editing", Msg::Stay).with_key("stay"),
            button("Discard", Msg::Discard).danger().with_key("discard"),
        ])
        .gap(8.0),
    ])
    .padding(Insets::all(16.0))
    .gap(16.0);
    Element::modal(Modal::new(content).on_dismiss(Msg::Stay))
}

/// The application with everything around its state.
pub fn application() -> Application<Form> {
    Application::new("Form", Form::default())
        .size(480.0, 480.0)
        .title(Form::window_title)
        .shortcut("Ctrl+S", Msg::Save)
        .on_close(Msg::Close)
}

fn main() -> Result<(), macon::Error> {
    application().run()
}
