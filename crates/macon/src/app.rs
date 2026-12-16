//! The application contract and the ways to run it.
//!
//! The contract is the one of `macon-ui`, unchanged: an application is a [`Ui`] with a message type, an `update` that
//! changes the state and a `view` that describes the interface. [`Application`] opens its window, keeps the title up to
//! date, turns shortcuts, the start and the close request into messages, and reports failures. [`run`] opens a window
//! and does nothing else.
//!
//! The other names are for an application that handles keys and events itself, in [`Ui::on_key`] and
//! [`Ui::on_platform_event`]. [`Key`] is a key of the keyboard, not the key of an element. [`WidgetId`] is the path to
//! a widget, for an application that moves the focus with [`UiCx::focus`].

mod application;
mod error;
#[cfg(test)]
mod tests;

// The facade, and the one error type of the SDK. Both are defined here, not upstream.
pub use application::Application;
pub use error::Error;

// The contract every application implements.
#[doc(inline)]
pub use macon_ui::runtime::Ui;

// The argument of `Ui::on_message`: an override (timers, waking from a thread, exit) must be able to name it.
#[doc(inline)]
pub use macon_ui::app::UiCx;

// The argument of `UiCx::focus` and `UiCx::scroll_into_view`.
#[doc(inline)]
pub use macon_ui::id::WidgetId;

// What `Ui::on_key` takes and, with `Ui::on_platform_event`, returns.
#[doc(inline)]
pub use macon_ui::runtime::EventFlow;
#[doc(inline)]
pub use macon_ui::runtime::KeyPress;

// What an `on_key` finds in its argument, and compares it with. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::input::Key;
#[doc(inline)]
pub use macon_ui::engine::input::Modifiers;
#[doc(inline)]
pub use macon_ui::engine::input::NamedKey;

// The argument of `Ui::on_platform_event`, and the id that `UiCx::set_timer_after` returns and a timer event carries.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::platform::PlatformEvent;
#[doc(inline)]
pub use macon_ui::engine::scheduler::TimerId;

// A table of shortcuts for an `on_key` that does more than `Application::shortcut`; and what is wrong with a chord, in
// `Error::Shortcut`.
#[doc(inline)]
pub use macon_ui::shortcuts::ChordParseError;
#[doc(inline)]
pub use macon_ui::shortcuts::KeyChord;
#[doc(inline)]
pub use macon_ui::shortcuts::Shortcuts;

// The first argument of `run`. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::platform::WindowConfig;

/// Opens a window and runs `app` until it exits.
///
/// It has none of the additions of [`Application`]. In particular, nothing is reported when a view is rejected, for
/// example because two children have the same key: the window keeps the last good frame.
///
/// # Errors
///
/// [`Error::Platform`] when the application cannot start, for example without a window, a GPU adapter or a font.
pub fn run<A: Ui + 'static>(config: WindowConfig, app: A) -> Result<(), Error>
where
    A::Msg: Clone + 'static,
{
    macon_ui::app::run(config, app).map_err(Error::Platform)
}
