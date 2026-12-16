//! The names almost every Macon application needs: `use macon::prelude::*;`.
//!
//! The list is short on purpose: adding a name later is compatible, removing one is not. Names that only
//! some applications need stay in their module ([`app`](crate::app), [`layout`](crate::layout),
//! [`theme`](crate::theme), [`widgets`](crate::widgets)).

// One name per line, so that `tests/prelude.rs` can check that each of them has a type check.

// The contract, the tree it returns, and the two ways to run it.
pub use crate::app::Application;
pub use crate::app::Ui;
pub use crate::app::WindowConfig;
pub use crate::app::run;
pub use crate::widgets::Element;

// The constructors that `Ui::view` builds the tree with.
pub use crate::constructors::button;
pub use crate::constructors::column;
pub use crate::constructors::input;
pub use crate::constructors::label;
pub use crate::constructors::panel;
pub use crate::constructors::row;
pub use crate::constructors::screen;
pub use crate::constructors::stack;
pub use crate::constructors::textarea;

// The fluent methods of `Element`: a trait has to be in scope for its methods to be called.
pub use crate::fluent::ElementExt;

// Arguments of the layout builders; `Size` also sizes the window.
pub use crate::layout::Align;
pub use crate::layout::Insets;
pub use crate::layout::Justify;
pub use crate::layout::Length;
pub use crate::layout::Size;

// The return type of `Ui::theme`, and the two roles that labels and buttons pick from it.
pub use crate::theme::TextRole;
pub use crate::theme::Theme;
pub use crate::theme::Tone;
