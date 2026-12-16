//! A counter, written with the fluent API.
//!
//! Run: `cargo run -p macon-sdk --example counter`.

use macon::prelude::*;

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// Count down.
    Decrement,
    /// Start again from zero.
    Reset,
    /// Count up.
    Increment,
}

/// The state of the application.
#[derive(Default)]
pub struct Counter {
    /// The number on the screen.
    pub count: i32,
}

impl Ui for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Decrement => self.count -= 1,
            Msg::Reset => self.count = 0,
            Msg::Increment => self.count += 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        column(vec![
            label("Counter").caption(),
            label(self.count.to_string()).headline(),
            row(vec![
                button("-", Msg::Decrement).with_key("decrement"),
                button("Reset", Msg::Reset).ghost().with_key("reset"),
                button("+", Msg::Increment).primary().with_key("increment"),
            ])
            .gap(8.0),
        ])
        .fill()
        // The long forms of `.center()` and `.padding(16.0)`, which do not exist yet (docs/FLUENT-GAP.md).
        .align_center()
        .justify_center()
        .padding(Insets::all(16.0))
        .gap(16.0)
    }
}

fn main() -> Result<(), macon::Error> {
    run(
        WindowConfig::new("Counter", Size::new(480.0, 320.0)),
        Counter::default(),
    )
}
