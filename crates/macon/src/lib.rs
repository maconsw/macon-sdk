//! Macon SDK: the entry point for building native applications with Macon.
//!
//! An application implements [`Ui`](app::Ui) (state, `Msg`, `update`, `view`) and hands it to
//! [`Application`](app::Application), which opens its window and adds a title that follows the state, shortcuts,
//! messages for the start and the close request, and reports of failures. [`run`](app::run) opens a window and adds
//! nothing. Everything the quick start needs is in the [`prelude`]:
//!
//! ```no_run
//! use macon::prelude::*;
//!
//! #[derive(Clone)]
//! enum Msg {
//!     Increment,
//! }
//!
//! struct Counter {
//!     count: u32,
//! }
//!
//! impl Ui for Counter {
//!     type Msg = Msg;
//!
//!     fn update(&mut self, msg: Msg) {
//!         match msg {
//!             Msg::Increment => self.count += 1,
//!         }
//!     }
//!
//!     fn view(&self) -> Element<Msg> {
//!         column([
//!             label(format!("Count: {}", self.count)).title(),
//!             button("Increment", Msg::Increment)
//!                 .primary()
//!                 .with_key("increment"),
//!         ])
//!         .padding(Insets::all(16.0))
//!         .gap(8.0)
//!     }
//! }
//!
//! fn main() -> Result<(), macon::Error> {
//!     Application::new("Counter", Counter { count: 0 })
//!         .size(480.0, 320.0)
//!         .run()
//! }
//! ```
//!
//! `docs/GUIDE.md` at the root of the repository builds a larger application step by step: a list that scrolls, tabs, a
//! dialog, themes, a timer, a thread and the clipboard.
//!
//! [`constructors`] and [`fluent`] are short ways to write the [`Element`](widgets::Element) of `macon-ui`. They
//! build the same tree as its own constructors and builders, and both can be mixed. An application with several screens
//! puts each into [`screen`](constructors::screen).
//!
//! [`testing`] runs an application in a test, without a window.
//!
//! The SDK re-exports items of `macon-ui` one by one; it does not wrap or copy them, so each of them is the same
//! type as upstream. The SDK has two types of its own: [`Application`](app::Application) and [`Error`].
//! The rules are in `API-POLICY.md` at the root of the repository.

pub mod app;
pub mod constructors;
pub mod drawing;
pub mod fluent;
pub mod layout;
pub mod prelude;
pub mod testing;
pub mod theme;
pub mod widgets;

// At the root because `main` almost always names it, and kept out of the prelude because a glob import of
// something called `Error` is easy to confuse with the application's own error type.
pub use app::Error;

// The examples name this crate `macon`, and the unit tests of `app` run them.
#[cfg(test)]
extern crate self as macon;

// Compiles the Rust blocks of README.md as doc tests, so the published quick start cannot drift from the API.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeDoctests;

// The same for the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/GUIDE.md")]
struct GuideDoctests;
