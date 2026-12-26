//! Drawing in a canvas with names of the SDK: the example `meter`, and when a painter runs again.

use macon::app::WidgetId;
use macon::drawing::{DisplayList, Point, Rect, TextPrimitive};
use macon::prelude::*;
use macon::widgets::{Canvas, CanvasPaint};
use macon_ui::engine::display_list::{ClipShape, Primitive};
use macon_ui::layouts::{FixedAdvanceMeasure, TextMeasure};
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

/// The texts of a picture that do not fit into `area` or into a clip around them, and how many texts there are. The
/// widths are those of the harness, which has no fonts.
fn cut_texts(list: &DisplayList, area: Rect, cut: &mut Vec<String>) -> usize {
    let mut texts = 0;
    for primitive in list.iter_flat() {
        match primitive {
            Primitive::Text(text) => {
                texts += 1;
                let size = FixedAdvanceMeasure::default().measure(&text.text, &text.style);
                let (right, bottom) = (text.origin.x + size.width, text.origin.y + size.height);
                if text.origin.x < area.origin.x
                    || text.origin.y < area.origin.y
                    || right > area.origin.x + area.size.width + 0.01
                    || bottom > area.origin.y + area.size.height + 0.01
                {
                    cut.push(format!("{:?} to {right},{bottom} in {area:?}", text.text));
                }
            }
            Primitive::Clip(group) => {
                let ClipShape::Rect(clip) = group.shape() else {
                    panic!("a clip that is not a rectangle");
                };
                let left = clip.origin.x.max(area.origin.x);
                let top = clip.origin.y.max(area.origin.y);
                let right = (clip.origin.x + clip.size.width).min(area.origin.x + area.size.width);
                let bottom =
                    (clip.origin.y + clip.size.height).min(area.origin.y + area.size.height);
                let clip = Rect::new(Point::new(left, top), Size::new(right - left, bottom - top));
                texts += cut_texts(group.content(), clip, cut);
            }
            _ => {}
        }
    }
    texts
}

#[test]
fn a_narrow_window_cuts_no_text_of_the_meter() {
    let window = Size::new(180.0, 240.0);
    let area = Rect::new(Point::new(0.0, 0.0), window);
    // One, two and three digits in the title.
    for percent in [0, 60, 100] {
        let mut ui = Harness::new(meter::Meter { percent }, window);
        let mut cut = Vec::new();
        let texts = cut_texts(ui.render(), area, &mut cut);
        // The title, the limit and the two buttons.
        assert_eq!(texts, 4, "{}", painted(&mut ui));
        assert!(cut.is_empty(), "{cut:#?} in:\n{}", painted(&mut ui));
    }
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
        // Around the whole bar, and 2 wide at 80 % of 448, from the top of the bar to 8 below it.
        let border = format!(
            "rect 16.00,{:.2} 448.00x24.00 fill=#FFFFFFFF r=0.00 border=1.00/#767676FF",
            origin.y
        );
        let limit = format!("rect 374.40,{:.2} 2.00x32.00 fill=#767676FF ", origin.y);
        for part in [border.as_str(), &limit, "\"Limit: 80 %\""] {
            assert!(painted.contains(part), "{part} is not in:\n{painted}");
        }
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
