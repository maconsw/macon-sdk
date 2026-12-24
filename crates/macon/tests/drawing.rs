//! Drawing in a canvas with names of the SDK: the example `meter`, and when a painter runs again.

use macon::app::WidgetId;
use macon::drawing::{DisplayList, Rect, TextPrimitive};
use macon::prelude::*;
use macon::widgets::{Canvas, CanvasPaint};
use macon_ui::testing::{Harness, dump_display_list};

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/meter.rs"]
mod meter;

const WINDOW: Size = Size::new(480.0, 240.0);

fn painted<A: Ui>(ui: &mut Harness<A>) -> String
where
    A::Msg: Clone + 'static,
{
    dump_display_list(ui.render())
}

/// The rectangle of the canvas of the example.
fn canvas(ui: &Harness<meter::Meter>) -> Rect {
    let id = WidgetId::from_keys(["meter"]);
    ui.rect_of(&id).expect("the canvas")
}

#[test]
fn the_meter_draws_its_state_in_the_colours_of_the_theme() {
    let mut ui = Harness::new(meter::Meter { percent: 60 }, WINDOW);
    let Rect { origin, size } = canvas(&ui);
    // The padding of the page and the title: the painter gets a place in the window.
    assert_eq!((origin.x, size.width), (16.0, 448.0));
    assert!(origin.y > 16.0);

    let more = WidgetId::from_keys(["buttons", "more"]);
    // `primary` up to the limit, then `error`.
    for (percent, color) in [
        (60, "1A56DB"),
        (70, "1A56DB"),
        (80, "1A56DB"),
        (90, "B3261E"),
    ] {
        assert_eq!(ui.app().percent, percent);
        let width = size.width * f32::from(percent) / 100.0;
        let bar = format!(
            "rect 16.00,{:.2} {width:.2}x24.00 fill=#{color}FF",
            origin.y
        );
        let painted = painted(&mut ui);
        assert!(painted.contains(&bar), "{bar} is not in:\n{painted}");
        assert!(painted.contains("\"80 %\""), "no text in:\n{painted}");
        ui.click(&more);
    }
}

/// A canvas that shows a number, with or without telling macon-ui that it changed.
struct Level {
    level: u8,
    dark: bool,
    keyed: bool,
}

fn paint(level: u8, canvas: &CanvasPaint<'_>) -> DisplayList {
    let style = canvas.theme.typography.style_for(TextRole::Body);
    let color = canvas.theme.colors.on_surface;
    let mut list = DisplayList::new();
    let text = format!("level {level}");
    list.push_text(TextPrimitive::new(canvas.rect.origin, text, color, style));
    list
}

impl Ui for Level {
    type Msg = ();

    fn update(&mut self, (): ()) {
        self.level += 1;
    }

    fn view(&self) -> Element<()> {
        let level = self.level;
        let mut canvas = Canvas::new(move |canvas| paint(level, canvas));
        if self.keyed {
            canvas = canvas.paint_key(u64::from(level));
        }
        column([button("More", ()).with_key("more"), Element::canvas(canvas)]).fill()
    }

    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

fn start(keyed: bool) -> Harness<Level> {
    let app = Level {
        level: 1,
        dark: false,
        keyed,
    };
    Harness::new(app, WINDOW)
}

#[test]
fn a_new_paint_key_shows_the_new_state() {
    let mut ui = start(true);
    assert!(painted(&mut ui).contains("\"level 1\""));
    ui.click(&WidgetId::from_keys(["more"]));
    assert!(painted(&mut ui).contains("\"level 2\""));
}

/// What the documentation warns of. The theme is one of the things that need no key.
#[test]
fn without_a_new_paint_key_the_old_picture_stays() {
    let mut ui = start(false);
    ui.click(&WidgetId::from_keys(["more"]));
    assert_eq!(ui.app().level, 2);
    assert!(painted(&mut ui).contains("\"level 1\""));

    ui.app_mut().dark = true;
    assert!(painted(&mut ui).contains("\"level 2\""));
}
