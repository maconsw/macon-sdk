//! The element tree and the descriptions of the widgets that need more than a constructor argument.

// The tree that `Ui::view` returns, with its constructors and builders.
#[doc(inline)]
pub use macon_ui::components::Element;

// The argument of `Element::text_input`.
#[doc(inline)]
pub use macon_ui::widgets::text_input::TextInput;

// The argument of `Element::text_area`.
#[doc(inline)]
pub use macon_ui::widgets::text_area::TextArea;

// The argument of `Element::modal`.
#[doc(inline)]
pub use macon_ui::widgets::modal::Modal;

// The argument of `Element::tab_bar`, and what it is made of.
#[doc(inline)]
pub use macon_ui::widgets::tabs::Tab;
#[doc(inline)]
pub use macon_ui::widgets::tabs::TabBar;
