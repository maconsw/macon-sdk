//! A meter that the application draws in a `Canvas`: a bar, a line at the limit and the text below it.
//!
//! Run: `cargo run -p macon-sdk --example meter`.

use macon::drawing::{DisplayList, Point, Rect, RectPrimitive, TextPrimitive};
use macon::prelude::*;
use macon::widgets::{Canvas, CanvasPaint};

/// Above this many percent the bar has the colour of an error.
const LIMIT: u8 = 80;
/// The height of the bar. The line and the text need the rest of the canvas.
const BAR: f32 = 24.0;

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// Ten percent less.
    Less,
    /// Ten percent more.
    More,
}

/// The state of the application.
pub struct Meter {
    /// From 0 to 100.
    pub percent: u8,
}

/// The painter. It sees only its arguments, so `paint_key` has to change with `percent`.
fn paint(percent: u8, canvas: &CanvasPaint<'_>) -> DisplayList {
    // The rectangle of the canvas in the window: every place starts from its corner.
    let Point { x, y } = canvas.rect.origin;
    let width = canvas.rect.size.width;
    let part = |percent: u8| width * f32::from(percent) / 100.0;
    let bar = |width| Rect::new(Point::new(x, y), Size::new(width, BAR));

    let colors = &canvas.theme.colors;
    let level = if percent > LIMIT {
        colors.error
    } else {
        colors.primary
    };
    let mut list = DisplayList::new();
    list.push_rect(RectPrimitive::new(bar(width), colors.surface).bordered(1.0, colors.outline));
    list.push_rect(RectPrimitive::new(bar(part(percent)), level));

    // A line is a thin rectangle.
    let limit = x + part(LIMIT);
    let line = Rect::new(Point::new(limit, y), Size::new(2.0, BAR + 8.0));
    list.push_rect(RectPrimitive::new(line, colors.outline));

    let style = canvas.theme.typography.style_for(TextRole::Caption);
    // From the left edge: beside the line there is no room for it in a narrow window.
    let place = Point::new(x, y + BAR + 2.0);
    let text = format!("Limit: {LIMIT} %");
    list.push_text(TextPrimitive::new(place, text, colors.on_background, style));
    list
}

impl Ui for Meter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        self.percent = match msg {
            Msg::Less => self.percent.saturating_sub(10),
            Msg::More => (self.percent + 10).min(100),
        };
    }

    fn view(&self) -> Element<Msg> {
        let percent = self.percent;
        let canvas =
            Canvas::new(move |canvas| paint(percent, canvas)).paint_key(u64::from(percent));
        column([
            // Also as text: a screen reader gets nothing from a canvas.
            label(format!("The disk is {percent} % full"))
                .title()
                .wrap(true),
            Element::canvas(canvas)
                .height(Length::Fixed(48.0))
                .with_key("meter"),
            row([
                button("Less", Msg::Less).with_key("less"),
                button("More", Msg::More).with_key("more"),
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
    Application::new("Meter", Meter { percent: 40 })
        .size(480.0, 240.0)
        .run()
}
