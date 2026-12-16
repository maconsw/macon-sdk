//! The error type of the SDK.

use std::fmt;

use macon_ui::app::UiError;
use macon_ui::engine;
use macon_ui::layouts::LayoutError;
use macon_ui::runtime::ReconcileError;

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
    /// macon-ui rejected what [`Ui::view`](super::Ui::view) returned or could not show it, for example because two
    /// children of one element have the same key. Or it stopped a loop of focus changes
    /// ([`UiError::SettleLimit`]), when [`Ui::on_message`](super::Ui::on_message) answers each change with another one.
    /// Only reported to [`Application::on_error`](super::Application::on_error): the application keeps running.
    View(UiError),
}

/// What macon-ui shows after it rejected a view or the size of the window.
const KEPT: &str = "the window keeps the last good frame";

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Platform(error) => write!(f, "{error}"),
            // The texts of macon-ui are Vietnamese. These are the failures that an application can cause with the
            // names of the SDK; the others keep the text of macon-ui.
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
            Self::View(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Error {}
