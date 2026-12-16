//! Macon SDK: the entry point for building native applications with Macon.
//!
//! An application implements [`Ui`](app::Ui) (state, `Msg`, `update`, `view`) and hands it to
//! [`run`](app::run), or to [`Application`](app::Application), which adds a title that follows the state, shortcuts,
//! messages for the start and the close request, and reports of failures. Everything the quick start needs is in the
//! [`prelude`]:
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
//!     run(
//!         WindowConfig::new("Counter", Size::new(480.0, 320.0)),
//!         Counter { count: 0 },
//!     )
//! }
//! ```
//!
//! [`constructors`] and [`fluent`] are short ways to write the [`Element`](widgets::Element) of `macon-ui`. They
//! build the same tree as its own constructors and builders, and both can be mixed.
//!
//! The SDK re-exports items of `macon-ui` one by one; it does not wrap or copy them, so each of them is the same
//! type as upstream. The SDK has two types of its own: [`Application`](app::Application) and [`Error`].
//! The rules are in `API-POLICY.md` at the root of the repository.

pub mod app;
pub mod constructors;
pub mod fluent;
pub mod layout;
pub mod prelude;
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
