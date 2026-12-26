//! A line chart with an icon, both drawn with paths in a `Canvas`.
//!
//! Run: `cargo run -p macon-sdk --example chart`.

use std::hash::{DefaultHasher, Hash, Hasher};

use macon::app::{EngineError, Msaa};
use macon::drawing::{
    DisplayList, FillRule, PathBuilder, PathPrimitive, Point, Rect, RectPrimitive, StrokeStyle,
};
use macon::prelude::*;
use macon::theme::Color;
use macon::widgets::{Canvas, CanvasPaint};

/// The value at the top of the chart, in millimetres.
const TOP: u8 = 40;
/// The chart shows this many days.
const DAYS: usize = 12;
/// The width of the line of the chart.
const LINE: f32 = 2.0;
/// The room for the icon, to the left of the chart.
const ICON: f32 = 32.0;

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// One more day.
    Next,
    /// Forget all days.
    Clear,
}

/// The state of the application.
pub struct Chart {
    /// The rain of each day, from 0 to `TOP`.
    pub rain: Vec<u8>,
}

/// A line through all values. It is an error when there are not two of them: one point is not a line.
fn line(rain: &[u8], area: Rect, color: Color) -> Result<PathPrimitive, EngineError> {
    let step = area.size.width / rain.len().saturating_sub(1).max(1) as f32;
    let mut path = PathBuilder::new();
    for (day, value) in rain.iter().enumerate() {
        let up = area.size.height * f32::from(*value) / f32::from(TOP);
        let point = Point::new(
            area.origin.x + day as f32 * step,
            area.origin.y + area.size.height - up,
        );
        if day == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    Ok(PathPrimitive::stroke(
        path.finish()?,
        StrokeStyle::new(LINE)?,
        color,
    ))
}

/// A drop of water, 16 wide and 21 high, with its tip 12 to the right of `corner` and 2 below it.
fn drop(corner: Point, color: Color) -> Result<PathPrimitive, EngineError> {
    let at = |x, y| Point::new(corner.x + x, corner.y + y);
    let path = PathBuilder::new()
        .move_to(at(12.0, 2.0))
        .cubic_to(at(12.0, 8.0), at(20.0, 11.0), at(20.0, 16.0))
        .cubic_to(at(20.0, 20.0), at(16.0, 23.0), at(12.0, 23.0))
        .cubic_to(at(8.0, 23.0), at(4.0, 20.0), at(4.0, 16.0))
        .cubic_to(at(4.0, 11.0), at(12.0, 8.0), at(12.0, 2.0))
        .close()
        .finish()?;
    Ok(PathPrimitive::fill(path, FillRule::NonZero, color))
}

/// The painter. It sees only its arguments, so `paint_key` has to change with `rain`.
fn paint(rain: &[u8], canvas: &CanvasPaint<'_>) -> DisplayList {
    let Rect { origin, size } = canvas.rect;
    let colors = &canvas.theme.colors;
    // Half of the line is on each side of its points, so it needs some room, or the canvas cuts it off.
    let area = Rect::new(
        Point::new(origin.x + ICON + LINE, origin.y + LINE),
        Size::new(size.width - ICON - 2.0 * LINE, size.height - 2.0 * LINE),
    );

    let mut list = DisplayList::new();
    let bottom = Point::new(origin.x + ICON, origin.y + size.height - 1.0);
    let axis = Rect::new(bottom, Size::new(size.width - ICON, 1.0));
    list.push_rect(RectPrimitive::new(axis, colors.outline));
    // A path that cannot be built is left out, and the rest of the picture stays. Do not `unwrap` in a painter.
    if let Ok(drop) = drop(origin, colors.primary) {
        list.push_path(drop);
    }
    if let Ok(line) = line(rain, area, colors.primary) {
        list.push_path(line);
    }
    list
}

impl Ui for Chart {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Next => {
                // Not a forecast: any number that looks like weather.
                let last = self.rain.last().map_or(5, |mm| u32::from(*mm));
                self.rain.push(((last * 7 + 9) % 41) as u8);
                if self.rain.len() > DAYS {
                    self.rain.remove(0);
                }
            }
            Msg::Clear => self.rain.clear(),
        }
    }

    fn view(&self) -> Element<Msg> {
        // All days in one number, as `paint_key` needs it. Two states with the same number would show the same picture, so
        // a sum or a small polynomial of the values is not enough.
        let mut key = DefaultHasher::new();
        self.rain.hash(&mut key);
        let rain = self.rain.clone();
        let canvas = Canvas::new(move |canvas| paint(&rain, canvas)).paint_key(key.finish());
        // Also as text: a screen reader gets nothing from a canvas. And the painter cannot say why there is no line.
        let text = match self.rain.as_slice() {
            [] => "No rain measured yet".to_owned(),
            [only] => format!("Rain: {only} mm. The line starts with the second day"),
            [.., last] => format!("Rain: {last} mm on the last day"),
        };
        column([
            label(text).title().wrap(true),
            Element::canvas(canvas)
                .height(Length::Fixed(120.0))
                .with_key("chart"),
            row([
                button("Next day", Msg::Next).with_key("next"),
                button("Clear", Msg::Clear).with_key("clear"),
            ])
            .gap(8.0)
            .with_key("buttons"),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(16.0)
    }
}

fn main() -> Result<(), macon::Error> {
    let rain = vec![4, 12, 9, 22, 31, 18, 6];
    Application::new("Rain", Chart { rain })
        .size(480.0, 280.0)
        // Smooth edges for the line and the icon. It costs memory of the GPU for the whole window.
        .msaa(Msaa::Auto)
        .run()
}
