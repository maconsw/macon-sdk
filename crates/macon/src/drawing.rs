//! Drawing in a [`Canvas`](crate::widgets::Canvas): rectangles, lines, paths and text. Experimental.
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
//! - A horizontal or vertical line is a thin rectangle. A slanted line, a curve or an icon is a path, see below.
//! - The place of a text is its upper left corner. To centre a text or to align it to the right, ask for its size with
//!   [`CanvasPaint::text_size`](crate::widgets::CanvasPaint::text_size).
//! - Take the colours from `canvas.theme.colors`, and they fit the light and the dark theme.
//! - Nothing in a canvas reaches a screen reader. Say what matters in a label as well.
//!
//! # Paths
//!
//! [`PathBuilder`] collects lines and curves, and [`PathPrimitive`] draws the result: `stroke` along it with a
//! [`StrokeStyle`], or `fill` inside it with a [`FillRule`].
//!
//! ```
//! use macon::app::EngineError;
//! use macon::drawing::{DisplayList, FillRule, PathBuilder, PathPrimitive, Point, StrokeStyle};
//! use macon::theme::Color;
//! use macon::widgets::CanvasPaint;
//!
//! /// A line through all points.
//! fn line(points: &[Point], color: Color) -> Result<PathPrimitive, EngineError> {
//!     let mut path = PathBuilder::new();
//!     for (i, point) in points.iter().enumerate() {
//!         if i == 0 { path.move_to(*point) } else { path.line_to(*point) };
//!     }
//!     Ok(PathPrimitive::stroke(path.finish()?, StrokeStyle::new(2.0)?, color))
//! }
//!
//! /// An icon: a triangle that points down.
//! fn arrow(Point { x, y }: Point, color: Color) -> Result<PathPrimitive, EngineError> {
//!     let path = PathBuilder::new()
//!         .move_to(Point::new(x, y))
//!         .line_to(Point::new(x + 12.0, y))
//!         .line_to(Point::new(x + 6.0, y + 8.0))
//!         .close()
//!         .finish()?;
//!     Ok(PathPrimitive::fill(path, FillRule::NonZero, color))
//! }
//!
//! fn paint(points: &[Point], canvas: &CanvasPaint<'_>) -> DisplayList {
//!     let color = canvas.theme.colors.primary;
//!     let mut list = DisplayList::new();
//!     // What cannot be built is left out. The rest is drawn.
//!     if let Ok(line) = line(points, color) {
//!         list.push_path(line);
//!     }
//!     if let Ok(arrow) = arrow(canvas.rect.origin, color) {
//!         list.push_path(arrow);
//!     }
//!     list
//! }
//! ```
//!
//! - **Building a path can fail, so leave out the path, not the picture.** `PathBuilder::finish` returns an error for a
//!   place that is not a finite number or is more than a million away from zero, a line before the first `move_to`, more
//!   than 100 000 parts, and a path without a line or with all points at one place, such as a chart with one value.
//!   `StrokeStyle::new` returns one for a width that is not above zero or not finite. A painter cannot report an error,
//!   and a panic in it, for example from `unwrap`, ends the application. Where the user should know, check the values in
//!   `view` and say it in a label.
//! - **A path that was built can still be missing.** The renderer leaves out one that it cannot draw, for example when it
//!   is too large at the scale of the window or over the resource budget of the engine. The rest is drawn, and nothing is
//!   reported.
//! - The edges of a path are jagged, because a window takes one sample for each pixel.
//!   [`Application::msaa`](crate::app::Application::msaa) with [`Msaa::Auto`](crate::app::Msaa::Auto) makes them smooth
//!   and costs memory of the GPU for the whole window.
//! - The canvas cuts off what is outside, and half of a line is on each side of its points. Leave room at the edges.
//!
//! The example `meter` is a whole application with rectangles and text, and `chart` is one with paths.

// What a painter returns.
#[doc(inline)]
pub use macon_ui::engine::display_list::DisplayList;

// What `DisplayList::push_rect` and `DisplayList::push_text` take. The colours and the text style in them come from the
// theme and need no name.
#[doc(inline)]
pub use macon_ui::engine::display_list::RectPrimitive;
#[doc(inline)]
pub use macon_ui::engine::display_list::TextPrimitive;

// What `DisplayList::push_path` takes, and the arguments of its two constructors. `PathBuilder::finish` makes the first one,
// whose type needs no name. The error is `macon::app::EngineError`.
#[doc(inline)]
pub use macon_ui::engine::display_list::PathPrimitive;
#[doc(inline)]
pub use macon_ui::engine::graphics::path::FillRule;
#[doc(inline)]
pub use macon_ui::engine::graphics::path::PathBuilder;
#[doc(inline)]
pub use macon_ui::engine::graphics::path::StrokeStyle;

// Where they are: `CanvasPaint::rect`, and the arguments of all the above. `Size` is in `macon::layout`.
#[doc(inline)]
pub use macon_ui::engine::geometry::Point;
#[doc(inline)]
pub use macon_ui::engine::geometry::Rect;
