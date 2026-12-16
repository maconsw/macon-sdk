//! Hello World, built through the SDK alone: a greeting and a button that counts its presses.
//!
//! Run: `cargo run -p macon-sdk --example hello`.

use macon::prelude::*;

/// What the widgets can tell the application.
#[derive(Clone)]
enum Msg {
    /// The button was pressed.
    Greet,
}

/// The state of the application.
struct Hello {
    greetings: u32,
}

impl Ui for Hello {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Greet => self.greetings += 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        Element::column(vec![
            Element::label("Hello, Macon").text_role(TextRole::Headline),
            Element::label(format!("Greetings sent: {}", self.greetings)),
            Element::button("Greet", Msg::Greet)
                .tone(Tone::Primary)
                .with_key("greet"),
        ])
        .padding(Insets::all(16.0))
        .gap(8.0)
        .align(Align::Center)
        .justify(Justify::Center)
    }
}

fn main() -> Result<(), macon::Error> {
    run(
        WindowConfig::new("Hello, Macon", Size::new(640.0, 360.0)),
        Hello { greetings: 0 },
    )
}
