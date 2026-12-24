//! Testing an application without a window, a GPU or fonts. Experimental.
//!
//! A [`Harness`] holds an application, sends it what a user does, and draws after each step like a window:
//!
//! ```
//! use macon::app::WidgetId;
//! use macon::prelude::*;
//! use macon::testing::{Harness, dump_display_list};
//!
//! struct Counter {
//!     count: u32,
//! }
//!
//! impl Ui for Counter {
//!     type Msg = ();
//!
//!     fn update(&mut self, (): ()) {
//!         self.count += 1;
//!     }
//!
//!     fn view(&self) -> Element<()> {
//!         column([label(self.count.to_string()), button("Add", ()).with_key("add")])
//!     }
//! }
//!
//! let mut ui = Harness::new(Counter { count: 0 }, Size::new(320.0, 240.0));
//! ui.click(&WidgetId::from_keys(["add"]));
//! assert_eq!(ui.app().count, 1);
//! assert!(dump_display_list(ui.render()).contains("\"1\""));
//! ```
//!
//! | To | Call |
//! |---|---|
//! | use the mouse | `click(&id)`, `scroll_at(point, lines)` with a [`Point`](crate::drawing::Point) |
//! | use the keyboard | `type_text("Milk")`, `press("Ctrl+S")`, `key(NamedKey::Tab)` |
//! | let time pass, so that timers fire | `advance(duration)`; it does not wait |
//! | send a message, or any event | `post([msg])`, `send(event)` |
//! | look at the result | `app()`, `focused()`, `rect_of(&id)`, `exited()`, `render()` |
//!
//! `press` sends the key only, and `type_text` the text only. `click` panics when the widget does not exist or cannot be
//! seen, which fails the test.
//!
//! **A harness runs the [`Ui`](crate::app::Ui), not an [`Application`](crate::app::Application).** What the options of
//! `Application` add is not there: shortcuts, `on_start`, `on_close`, the title and the reports of failures. Send the
//! message of a shortcut with `post`, and look for a view that was rejected with `ui.ui_app().last_error()`.
//!
//! Two more things differ from a window. Every character is half as wide as the text is high, so do not test the exact
//! place of something that depends on the width of a text. And `UiCx::proxy` returns `None`, because there is no event
//! loop that a thread could wake.
//!
//! [`dump_display_list`] turns a picture into text, one line for each thing that is drawn. It is there to look for a text
//! or a colour and to read when a test fails. The form of the lines is not part of the API and can change with any commit
//! of macon-ui.

// Runs an application in a test. Its methods take names of `macon::app` and `macon::layout`, and `scroll_at` takes
// `macon::drawing::Point`.
#[doc(inline)]
pub use macon_ui::testing::Harness;

// Reads what `Harness::render` returns: without it a test sees the state of an application, but not what it shows.
#[doc(inline)]
pub use macon_ui::testing::dump_display_list;
