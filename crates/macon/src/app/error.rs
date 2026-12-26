//! The error type of the SDK.

use std::fmt;

use macon_ui::app::UiError;
use macon_ui::engine;
use macon_ui::layouts::LayoutError;
use macon_ui::runtime::ReconcileError;
use macon_ui::shortcuts::ChordParseError;
use macon_ui::widgets::virtual_list::VirtualListError;

/// What can go wrong while an application starts or runs.
///
/// The text says what happened and is made for developers: it is not API, and it is not in the language of the user. It
/// repeats texts of the platform and keys of the application as they are, so it can have line breaks. The default
/// report of [`Application`](super::Application::on_error) escapes them.
///
/// The variants hold the error of the layer below. That error is part of the text, so
/// [`source`](std::error::Error::source) does not return it again.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The platform failed. Returned by [`run`](super::run) and [`Application::run`](super::Application::run) when the
    /// application cannot start, for example without a window, a GPU adapter or a font. Reported to
    /// [`Application::on_error`](super::Application::on_error) when the GPU fails while the application runs.
    Platform(engine::Error),
    /// The engine lost the GPU, or cannot use it for the window, and no more attempts to get it back follow on their own:
    /// the window still gets events but draws nothing, so save the work and tell the user by other means. It holds the
    /// error of the last attempt, or of the loss. Only reported to
    /// [`Application::on_error`](super::Application::on_error): the application keeps running.
    ///
    /// Not the last word: a window that is focused or shown again gets one more attempt. When it works,
    /// [`Ui::on_platform_event`](super::Ui::on_platform_event) gets
    /// [`PlatformEvent::GpuRestored`](super::PlatformEvent::GpuRestored), which `on_error` does not hear of. When it
    /// fails, nothing more is said.
    GpuUnavailable(engine::Error),
    /// **Experimental.** A frame ran out of GPU memory or did not fit the resource limits of the engine, so parts of the
    /// picture can be missing. Only reported to [`Application::on_error`](super::Application::on_error): the application
    /// keeps running. Destroy textures that are not needed, and ask for a frame with
    /// [`UiCx::request_redraw`](super::UiCx::request_redraw).
    ResourceExhausted,
    /// macon-ui rejected what [`Ui::view`](super::Ui::view) returned or could not show it, for example because two
    /// children of one element have the same key. Or it stopped a loop of focus changes
    /// ([`UiError::SettleLimit`]), when [`Ui::on_message`](super::Ui::on_message) answers each change with another one.
    /// Only reported to [`Application::on_error`](super::Application::on_error): the application keeps running.
    ///
    /// To tell these failures apart, match on the [`UiError`](super::UiError), which is experimental, and not on the text:
    ///
    /// ```
    /// use macon::app::{LayoutError, ReconcileError, UiError};
    ///
    /// fn is_duplicate_key(error: &macon::Error) -> bool {
    ///     matches!(
    ///         error,
    ///         macon::Error::View(
    ///             UiError::Reconcile(ReconcileError::DuplicateKey { .. })
    ///                 | UiError::Layout(LayoutError::Reconcile(ReconcileError::DuplicateKey { .. }))
    ///         )
    ///     )
    /// }
    /// ```
    View(UiError),
    /// The chord of an [`Application::shortcut`](super::Application::shortcut) cannot be read or is bound already, or that of
    /// [`Application::focus_escape`](super::Application::focus_escape) cannot be read. Returned by
    /// [`Application::run`](super::Application::run) before the window opens.
    Shortcut {
        /// The chord as the application wrote it.
        chord: String,
        /// What is wrong with it.
        reason: ChordParseError,
    },
    /// The chord of an [`Application::shortcut`](super::Application::shortcut) is a character without Ctrl, Alt or the
    /// logo key, so nobody could type it in a text field any more. The same goes for
    /// [`Application::focus_escape`](super::Application::focus_escape). Returned by
    /// [`Application::run`](super::Application::run) before the window opens.
    PlainShortcut {
        /// The chord as the application wrote it.
        chord: String,
    },
}

/// What macon-ui shows after it rejected a view or the size of the window.
const KEPT: &str = "the window keeps the last good frame";

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Platform(error) => write!(f, "{error}"),
            Self::GpuUnavailable(error) => write!(
                f,
                "the GPU is not available and the window draws nothing; no more attempts follow on their own: {error}"
            ),
            Self::ResourceExhausted => {
                f.write_str("a frame ran out of GPU memory or did not fit the resource limits")
            }
            // The next four are the failures that an application can cause with the names of the SDK, so their texts name
            // these and say what the window shows. The others keep the text of macon-ui.
            Self::View(
                UiError::Reconcile(ReconcileError::DuplicateKey { parent, key })
                | UiError::Layout(LayoutError::Reconcile(ReconcileError::DuplicateKey {
                    parent,
                    key,
                })),
            ) => write!(
                f,
                "two children of {parent} have the key `{}`; {KEPT}",
                key.as_str()
            ),
            Self::View(UiError::Layout(LayoutError::InvalidViewport(size))) => write!(
                f,
                "the window size {} x {} is not valid; {KEPT}",
                size.width, size.height
            ),
            // Not `KEPT`: rows that the list needs only after a scroll are refused with the frame already shown.
            Self::View(UiError::VirtualList(VirtualListError::KeyMismatch { index })) => write!(
                f,
                "in a virtual list, `key_of({index})` differs from the key of `row({index})`; the window keeps the last \
                 good frame or leaves rows of the list empty"
            ),
            Self::View(UiError::SettleLimit { limit }) => write!(
                f,
                "`Ui::on_message` keeps moving the focus between canvases; macon-ui stopped after {limit} rounds"
            ),
            Self::View(error) => write!(f, "{error}"),
            Self::Shortcut { chord, reason } => {
                write!(f, "the shortcut `{chord}` cannot be used: ")?;
                match reason {
                    ChordParseError::Empty => f.write_str("it names no key"),
                    ChordParseError::EmptySegment => {
                        f.write_str("there is nothing between two `+`")
                    }
                    ChordParseError::UnknownKey(name) => {
                        write!(f, "`{name}` is not a key or a modifier")
                    }
                    ChordParseError::DuplicateModifier(name) => {
                        write!(f, "`{name}` is there twice")
                    }
                    ChordParseError::Duplicate(label) => write!(f, "`{label}` is bound already"),
                    // A reason that a later macon-ui adds.
                    reason => write!(f, "{reason}"),
                }
            }
            Self::PlainShortcut { chord } => write!(
                f,
                "the shortcut `{chord}` cannot be used: text fields need this key; add Ctrl, Alt or the logo key, or \
                 handle it in `Ui::on_key`"
            ),
        }
    }
}

impl std::error::Error for Error {}
