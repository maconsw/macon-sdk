//! Drawing in a [`Canvas`](crate::widgets::Canvas): rectangles, lines and text. Experimental.
//!
//! A canvas has a painter, a function from [`CanvasPaint`](crate::widgets::CanvasPaint) to a [`DisplayList`]. What is
//! pushed last is on top, and what is outside the canvas is cut off.
//!
//! ```
//! use macon::drawing::{DisplayList, Point, Rect, RectPrimitive, TextPrimitive};
//! use macon::prelude::*;
//! use macon::widgets::{Canvas, CanvasPaint};
//!
//! fn paint(percent: u8, canvas: &CanvasPaint<'_>) -> DisplayList {
//!     let Rect { origin, size } = canvas.rect;
//!     let colors = &canvas.theme.colors;
//!     let level = Size::new(size.width * f32::from(percent) / 100.0, size.height);
//!     let style = canvas.theme.typography.style_for(TextRole::Caption);
//!
//!     let mut list = DisplayList::new();
//!     list.push_rect(RectPrimitive::new(canvas.rect, colors.surface).bordered(1.0, colors.outline));
//!     list.push_rect(RectPrimitive::new(Rect::new(origin, level), colors.selection));
//!     let place = Point::new(origin.x + 8.0, origin.y + 4.0);
//!     list.push_text(TextPrimitive::new(place, format!("{percent} %"), colors.on_surface, style));
//!     list
//! }
//!
//! fn meter(percent: u8) -> Element<()> {
//!     let canvas = Canvas::new(move |canvas| paint(percent, canvas)).paint_key(u64::from(percent));
//!     Element::canvas(canvas).height(Length::Fixed(24.0))
//! }
//! ```
//!
//! - **Coordinates belong to the window, not to the canvas.** Start from `canvas.rect.origin`. Only the positions in a
//!   [`CanvasEvent`](crate::widgets::CanvasEvent) start at the corner of the canvas.
//! - **Set `paint_key` to a number that changes with everything the painter takes from the state.** The painter does not
//!   run for each frame. It runs again when the key, the place or size of the canvas, the scale or fonts of the window,
//!   the theme, the focus of the canvas or the window, or the hover or press changes. A new closure, `request_redraw`
//!   and the passing of time do not count: without a new key the old picture stays. For several values, hash them into
//!   one number.
//! - A horizontal or vertical line is a thin rectangle. There is no name for a slanted line or a curve yet.
//! - The place of a text is its upper left corner. To centre a text or to align it to the right, ask for its size with
//!   [`CanvasPaint::text_size`](crate::widgets::CanvasPaint::text_size).
//! - Take the colours from `canvas.theme.colors`, and they fit the light and the dark theme.
//! - Nothing in a canvas reaches a screen reader. Say what matters in a label as well.
//!
//! The example `meter` is a whole application.

// What a painter returns.
#[doc(inline)]
pub use macon_ui::engine::display_list::DisplayList;

// What `DisplayList::push_rect` and `DisplayList::push_text` take. The colours and the text style in them come from the
// theme and need no name.
#[doc(inline)]
pub use macon_ui::engine::display_list::RectPrimitive;
#[doc(inline)]
pub use macon_ui::engine::display_list::TextPrimitive;

// Where they are: `CanvasPaint::rect`, and the arguments of the two above. `Size` is in `macon::layout`.
#[doc(inline)]
pub use macon_ui::engine::geometry::Point;
#[doc(inline)]
pub use macon_ui::engine::geometry::Rect;
