//! The application contract and the way to run it.
//!
//! This is the contract of `macon-ui`, unchanged: an application is a [`Ui`] with a message type, an
//! `update` that changes the state and a `view` that describes the interface. The Application SDK milestone
//! (P2 in `ROADMAP.md`) adds to this module; it does not replace the contract.

// The contract every application implements.
#[doc(inline)]
pub use macon_ui::runtime::Ui;

// The argument of `Ui::on_message`: an override (timers, waking from a thread, exit) must be able to name it.
#[doc(inline)]
pub use macon_ui::app::UiCx;

// Opens the window and runs the application until it exits.
#[doc(inline)]
pub use macon_ui::app::run;

// The first argument of `run`. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::platform::WindowConfig;

// The error type of `run`, so that `main` can return it. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::Error;
