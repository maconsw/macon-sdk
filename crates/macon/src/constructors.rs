//! Free functions that build an [`Element`]: `column([label("Name"), ..])`.
//!
//! Each one is a constructor of macon-ui under a shorter name and returns the same element, except [`screen`], which
//! puts its content into a stack. They are all in the [`prelude`](crate::prelude).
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

use macon_ui::id::Key;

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

/// One screen of an application that has several.
///
/// macon-ui remembers the focus, the caret and the scroll position of a widget under its place in the tree. When two
/// screens have the same shape, the next one inherits them: the user types into a field that nobody chose. A key on the
/// screen itself does not help when the screen is the root of the view, because macon-ui ignores it there. `screen`
/// gives each screen a place of its own, at the root and anywhere else:
///
/// ```
/// use macon::app::{UiCx, WidgetId};
/// use macon::prelude::*;
///
/// #[derive(Clone)]
/// enum Msg {
///     OpenSettings,
///     Search(String),
///     Name(String),
/// }
///
/// #[derive(Default)]
/// struct App {
///     settings: bool,
///     search: String,
///     name: String,
/// }
///
/// impl Ui for App {
///     type Msg = Msg;
///
///     fn update(&mut self, msg: Msg) {
///         match msg {
///             Msg::OpenSettings => self.settings = true,
///             Msg::Search(text) => self.search = text,
///             Msg::Name(text) => self.name = text,
///         }
///     }
///
///     fn view(&self) -> Element<Msg> {
///         if self.settings {
///             screen("settings", column([input(&self.name, Msg::Name).with_key("name")]))
///         } else {
///             screen("home", column([input(&self.search, Msg::Search).with_key("search")]))
///         }
///     }
///
///     fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
///         if matches!(msg, Msg::OpenSettings) {
///             // The key of the screen is part of the path.
///             cx.focus(&WidgetId::from_keys(["settings", "name"]));
///         }
///         self.update(msg);
///     }
/// }
/// ```
///
/// # Size
///
/// A screen fills its container, and the content fills the screen. As the root that is the window, as it is without
/// `screen`. The width and the height of `content` are replaced; its [`min_size`](Element::min_size) and
/// [`max_size`](Element::max_size) still count.
///
/// # Keys and paths
///
/// `content` gets the key `key`, instead of its own, and is the only child of the element that `screen` returns. So the
/// path to a widget, which [`UiCx::focus`](crate::app::UiCx::focus) takes, has the returned element in it, unless that
/// is the root, and then `key`. Below another element, a key on the returned element makes the path easy to write. Without
/// one it has its position among the children without a key:
///
/// ```
/// use macon::app::WidgetId;
/// use macon::prelude::*;
///
/// let fields = || column([input("", |_| ()).with_key("name")]);
///
/// let view = column([label("Menu"), screen("settings", fields()).with_key("main")]);
/// let name = WidgetId::from_keys(["main", "settings", "name"]);
/// # assert_eq!(view.children()[1].key(), Some(&"main".into()));
///
/// let view = column([label("Menu"), screen("settings", fields())]);
/// let name = WidgetId::root()
///     .positional_child(1)
///     .keyed_child("settings".into())
///     .keyed_child("name".into());
/// # assert_eq!(view.children()[1].key(), None);
/// ```
///
/// # Leaving a screen
///
/// A screen that is not in the view any more is forgotten. When it comes back, nothing in it has the focus, its lists
/// are at the top and the caret of a field is at the end of the text. Texts and choices stay, because they are in the
/// state of the application.
pub fn screen<Msg>(key: impl Into<Key>, content: Element<Msg>) -> Element<Msg> {
    // On the outer element the key would be lost whenever that is the root.
    Element::stack(vec![content.fill().with_key(key)]).fill()
}
