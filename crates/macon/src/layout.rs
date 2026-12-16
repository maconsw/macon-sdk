//! The value types that the layout builders of [`Element`](crate::widgets::Element) take.

// `Element::width` and `Element::height`.
#[doc(inline)]
pub use macon_ui::layouts::Length;

// `Element::padding`.
#[doc(inline)]
pub use macon_ui::layouts::Insets;

// `Element::align`: children along the cross axis.
#[doc(inline)]
pub use macon_ui::layouts::Align;

// `Element::justify`: children along the main axis.
#[doc(inline)]
pub use macon_ui::layouts::Justify;

// `Element::min_size`, `Element::max_size` and the window size in `WindowConfig`. Defined by the engine.
#[doc(inline)]
pub use macon_ui::engine::geometry::Size;
