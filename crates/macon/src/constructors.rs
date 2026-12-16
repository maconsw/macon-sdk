//! Free functions that build an [`Element`]: `column([label("Name"), ..])`.
//!
//! Each one is a constructor of macon-ui under a shorter name and returns the same element. They are all in the
//! [`prelude`](crate::prelude).
//!
//! # Children
//!
//! [`column()`], [`row`], [`stack`] and [`panel`] take their children as an array, a `Vec` or any other
//! [`IntoIterator`] of elements, and keep their order:
//!
//! ```
//! use macon::prelude::*;
//!
//! let names = [String::from("Ada"), String::from("Grace")];
//!
//! let array: Element<()> = column([label("Ada"), label("Grace")]);
//! let vector: Element<()> = column(vec![label("Ada"), label("Grace")]);
//! let iterator: Element<()> = column(names.iter().map(label));
//! assert_eq!(array, vector);
//! assert_eq!(array, iterator);
//! ```
//!
//! An iterator goes in as it is. With `.collect()` at its end, the compiler cannot tell what to collect into:
//!
//! ```compile_fail,E0283
//! use macon::prelude::*;
//!
//! let names: Element<()> = column(["Ada", "Grace"].into_iter().map(label).collect());
//! ```
//!
//! A list without children says nothing about the message type, so that has to come from the context, as it does in
//! `view`:
//!
//! ```
//! use macon::prelude::*;
//!
//! let nothing: Element<()> = row([]);
//! assert!(nothing.children().is_empty());
//! ```

use crate::widgets::{Element, TextArea, TextInput};

/// Children from top to bottom.
///
/// The same as [`Element::column`].
///
/// ```
/// use macon::prelude::*;
///
/// let form: Element<()> = column([label("Name"), label("Email")]).gap(8.0);
/// assert_eq!(form.children().len(), 2);
/// assert_eq!(form, Element::column(vec![Element::label("Name"), Element::label("Email")]).gap(8.0));
/// ```
pub fn column<Msg>(children: impl IntoIterator<Item = Element<Msg>>) -> Element<Msg> {
    Element::column(children.into_iter().collect())
}

/// Children from left to right.
///
/// The same as [`Element::row`].
///
/// ```
/// use macon::prelude::*;
///
/// let toolbar: Element<()> = row([label("File"), label("Edit")]);
/// assert_eq!(toolbar, Element::row(vec![Element::label("File"), Element::label("Edit")]));
/// ```
pub fn row<Msg>(children: impl IntoIterator<Item = Element<Msg>>) -> Element<Msg> {
    Element::row(children.into_iter().collect())
}

/// Children on top of each other, the last one in front.
///
/// The same as [`Element::stack`].
///
/// ```
/// use macon::prelude::*;
///
/// let badge: Element<()> = stack([label("Inbox"), label("3")]);
/// assert_eq!(badge, Element::stack(vec![Element::label("Inbox"), Element::label("3")]));
/// ```
pub fn stack<Msg>(children: impl IntoIterator<Item = Element<Msg>>) -> Element<Msg> {
    Element::stack(children.into_iter().collect())
}

/// Children from top to bottom on a surface of the theme, with a default padding.
///
/// The same as [`Element::panel`]. Any explicit padding replaces the default one.
///
/// ```
/// use macon::prelude::*;
///
/// let card: Element<()> = panel([label("Total"), label("42")]);
/// assert_eq!(card, Element::panel(vec![Element::label("Total"), Element::label("42")]));
/// ```
pub fn panel<Msg>(children: impl IntoIterator<Item = Element<Msg>>) -> Element<Msg> {
    Element::panel(children.into_iter().collect())
}

/// A piece of text.
///
/// The same as [`Element::label`]. [`ElementExt`](crate::fluent::ElementExt) has the text roles, such as
/// [`title`](crate::fluent::ElementExt::title).
///
/// ```
/// use macon::prelude::*;
///
/// let count = 3;
/// let text: Element<()> = label(format!("Count: {count}"));
/// assert_eq!(text, Element::label("Count: 3"));
/// ```
pub fn label<Msg>(text: impl Into<String>) -> Element<Msg> {
    Element::label(text)
}

/// A button that sends `on_press` when it is pressed.
///
/// The same as [`Element::button`]. Give it a key with [`Element::with_key`], so that focus follows it when the
/// tree changes.
///
/// ```
/// use macon::prelude::*;
///
/// #[derive(Clone, Debug, PartialEq)]
/// enum Msg {
///     Save,
/// }
///
/// let save = button("Save", Msg::Save).with_key("save");
/// assert_eq!(save, Element::button("Save", Msg::Save).with_key("save"));
/// ```
pub fn button<Msg>(text: impl Into<String>, on_press: Msg) -> Element<Msg> {
    Element::button(text, on_press)
}

/// A text field of one line, as wide as its container.
///
/// The application owns the text: `value` is what the field shows, and every edit sends `on_change` with the whole
/// new text, for `update` to store. Give the field a key with [`Element::with_key`], so that its caret and focus
/// follow it when the tree changes.
///
/// The same as [`Element::text_input`] with [`TextInput::new`]. The options of the field (placeholder, maximum
/// length, what Enter and Escape send) are methods of [`TextInput`], so a field that needs them takes that longer
/// form.
///
/// ```
/// use macon::prelude::*;
/// use macon::widgets::TextInput;
///
/// enum Msg {
///     Name(String),
/// }
///
/// let name = String::from("Ada");
/// let field = input(&name, Msg::Name).with_key("name");
/// assert_eq!(field.tag(), "text_input");
///
/// // With an option:
/// let field = Element::text_input(TextInput::new(&name, Msg::Name).placeholder("Your name"));
/// assert_eq!(field.tag(), "text_input");
/// ```
pub fn input<Msg>(
    value: impl Into<String>,
    on_change: impl Fn(String) -> Msg + Send + Sync + 'static,
) -> Element<Msg> {
    Element::text_input(TextInput::new(value, on_change))
}

/// A text field of several lines, as wide as its container.
///
/// Works like [`input`]: `value` is what the field shows, and every edit sends `on_change` with the whole new text.
///
/// The same as [`Element::text_area`] with [`TextArea::new`]. The options of the field (placeholder, number of rows,
/// wrapping) are methods of [`TextArea`], so a field that needs them takes that longer form.
///
/// ```
/// use macon::prelude::*;
///
/// enum Msg {
///     Notes(String),
/// }
///
/// let notes = textarea("first line\nsecond line", Msg::Notes).with_key("notes");
/// assert_eq!(notes.tag(), "text_area");
/// ```
pub fn textarea<Msg>(
    value: impl Into<String>,
    on_change: impl Fn(String) -> Msg + Send + Sync + 'static,
) -> Element<Msg> {
    Element::text_area(TextArea::new(value, on_change))
}
