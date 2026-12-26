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
//!
//! Work outside the view needs a [`UiCx`], which [`Ui::on_message`] and [`Ui::on_platform_event`] get.
//! [`UiCx::set_timer_after`] sends one [`PlatformEvent::Timer`]. A thread wakes the application with the [`Proxy`] of
//! [`UiCx::proxy`], which arrives as [`PlatformEvent::Woken`]. [`UiCx::request_clipboard_text`] is answered with
//! [`PlatformEvent::ClipboardText`]. None of these events draws a frame: call [`UiCx::request_redraw`] when the state
//! changed. The example `todo` does all of it.
//!
//! An application that draws its own title bar opens its window with [`Application::frame`], and moves, minimizes or
//! maximizes the window with [`UiCx::window_command`]. Its close button sends the message that it gave to
//! [`Application::on_close`], because [`UiCx::exit`] does not ask. The example `header` shows a complete one.
//!
//! An application that follows the light or dark mode of the system keeps what [`UiCx::system_theme`] returns in its state,
//! and [`Ui::theme`] answers with it. Read it in [`Ui::on_platform_event`] at [`PlatformEvent::Resized`], which comes before
//! the first view, and at [`PlatformEvent::SystemThemeChanged`], and then call [`UiCx::request_redraw`]. The message of
//! [`Application::on_start`] can read it too. `None` means that the system does not say, as always on Linux: choose a
//! theme then. The example `window` does this, with an icon and a smallest size for its window. Not checked on a real
//! window.
//!
//! An application that shows pictures creates a texture from a [`DecodedImage`] with [`UiCx::create_texture`], keeps its
//! [`TextureHandle`] and shows it with [`Image`](crate::widgets::Image). It destroys the texture itself. A texture call
//! that fails returns an [`EngineError`]. The example `settings` shows a complete one.
//!
//! A window that loses its GPU device creates a new one by itself, and draws nothing until it has it.
//! [`Ui::on_platform_event`] then gets [`PlatformEvent::GpuRestored`]: **every texture created before is gone**, and a
//! call with its handle fails with [`EngineError::InvalidHandle`]. Create the textures again there, from data that the
//! application still has, and keep the new handles; a frame follows by itself. [`PlatformEvent::GpuUnavailable`] means
//! that no more attempts follow on their own: the window still gets events but draws nothing, so save the work and tell
//! the user by other means. [`Application::on_error`] hears of the loss of the device, and of this event as
//! [`Error::GpuUnavailable`]. It is not the last word: a window that is focused or shown again gets one more attempt,
//! and [`PlatformEvent::GpuRestored`] can still arrive, for `on_platform_event` only. Only windows recover; the engine
//! tested this with a simulated loss only.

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

// What `UiCx::proxy` returns. An application that starts a thread later keeps it in its state, so it has to name the type.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::scheduler::Proxy;

// What `UiCx::set_clipboard_text` returns and `PlatformEvent::ClipboardText` holds: an application tells "there is no text"
// from "not allowed" by it. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::clipboard::ClipboardError;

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

// The arguments of `Application::frame` and `UiCx::window_command`, for a title bar that the application draws.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::platform::WindowCommand;
#[doc(inline)]
pub use macon_ui::engine::platform::WindowFrame;

/// **Experimental.** The samples for each pixel of a window: what [`Application::msaa`] and [`WindowConfig::with_msaa`]
/// take. `Auto` makes the edges of paths smooth and costs memory only in frames that draw a path. It is
/// `non_exhaustive`, so a `match` needs an arm for other values.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::graphics::msaa::Msaa;

/// **Experimental.** The light or dark mode of the system: what [`UiCx::system_theme`] returns and
/// [`PlatformEvent::SystemThemeChanged`] holds. It is `non_exhaustive`, so a `match` needs an arm for other modes. Not to
/// be confused with [`ThemeMode`](crate::theme::ThemeMode), the mode of a [`Theme`](crate::theme::Theme).
// An application compares it and keeps it in its state. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::platform::SystemTheme;

// What such a title bar finds in `CanvasEvent::PointerButton`, and has to compare: `WindowCommand::Drag` works only while
// the primary button is held. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::input::ButtonState;
#[doc(inline)]
pub use macon_ui::engine::input::PointerButton;

/// **Experimental.** The distance and the direction of a scroll: what
/// [`CanvasEvent::Scroll`](crate::widgets::CanvasEvent::Scroll) and [`PlatformEvent::Scroll`] hold. A mouse wheel counts
/// `Lines`, and a touchpad `Points`, which are logical pixels, so an application that zooms or moves its picture chooses how
/// far one line goes. `y` is positive when the wheel turns away from the user, towards the start of the content.
// Without the name an application cannot `match` on it, so it cannot read `x` and `y`. Defined by the engine, reached
// through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::input::ScrollDelta;

// The textures of the application: what `UiCx::create_texture` and `UiCx::update_texture` take, and what the first
// returns. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::graphics::image::DecodedImage;
#[doc(inline)]
pub use macon_ui::engine::graphics::texture::TextureHandle;

// A `DecodedImage` from the bytes of a PNG file, and the limits that this takes. Without them an application would need a
// decoder of its own for its first picture. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::graphics::image::DecodeLimits;
#[doc(inline)]
pub use macon_ui::engine::graphics::image::decode_png;

// What `PlatformEvent::TextureStatus` holds: the answer of the GPU, and why it failed. Defined by the engine, reached
// through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::graphics::texture::TextureFailure;
#[doc(inline)]
pub use macon_ui::engine::graphics::texture::TextureStatus;

/// **Experimental.** The error of the engine. [`UiCx::create_texture`], [`UiCx::update_texture`],
/// [`UiCx::destroy_texture`], [`UiCx::load_font`], [`UiCx::set_generic`] and [`decode_png`] return it, and
/// [`Error::Platform`] holds it. It is `non_exhaustive`, so a `match` needs an arm for the other variants.
#[doc(inline)]
pub use macon_ui::engine::Error as EngineError;

// What `Error::View` holds, and what its variants hold for the failures that an application can cause: two children with
// one key, a window size that is not valid, and a virtual list whose keys do not match or that is in a row of another one.
// Without the names an application could tell them apart only by their texts, which are not API. `PaintError`, of
// `UiError::Paint`, has no name here: the text is enough for a failure that is not a mistake in the keys or the rows of a
// view.
/// **Experimental.** Why macon-ui rejected a view or could not show it: what [`Error::View`] holds. It is `non_exhaustive`,
/// so a `match` needs an arm for the other variants. Two children with the same key arrive as `Reconcile`, or as `Layout`
/// with a [`LayoutError::Reconcile`] inside: match both.
#[doc(inline)]
pub use macon_ui::app::UiError;
/// **Experimental.** What [`UiError::Layout`] holds, for example the size of a window that is not valid. It is
/// `non_exhaustive`, so a `match` needs an arm for the other variants.
#[doc(inline)]
pub use macon_ui::layouts::LayoutError;
/// **Experimental.** What [`UiError::Reconcile`] and [`LayoutError::Reconcile`] hold: the key that two children of one
/// element have, and the path to that element. It is `non_exhaustive`, so a `match` needs an arm for other variants.
#[doc(inline)]
pub use macon_ui::runtime::ReconcileError;
/// **Experimental.** What [`UiError::VirtualList`] holds. `KeyMismatch` has the index of the row whose key is not the one
/// that the list gave for it. `Nested` has the id of a virtual list, or of the rows of a `Table`, inside a row of another
/// virtual list: the frame is shown, with that inner list empty. It is `non_exhaustive`, so a `match` needs an arm for other
/// variants.
#[doc(inline)]
pub use macon_ui::widgets::virtual_list::VirtualListError;

/// Opens a window and runs `app` until it exits.
///
/// It has none of the additions of [`Application`]. In particular, nothing is reported when a view is rejected, for
/// example because two children have the same key: the window keeps the last good frame.
///
/// # Errors
///
/// [`Error::Platform`] when the application cannot start, for example without a window, a GPU adapter or a font, or with
/// a minimum size, an icon or an `msaa` in `config` that cannot be used.
pub fn run<A: Ui + 'static>(config: WindowConfig, app: A) -> Result<(), Error>
where
    A::Msg: Clone + 'static,
{
    macon_ui::app::run(config, app).map_err(Error::Platform)
}
