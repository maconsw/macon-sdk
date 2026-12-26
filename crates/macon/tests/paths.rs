//! Paths in a canvas with names of the SDK: the example `chart`, and paths that cannot be built.

use macon::app::{EngineError, WidgetId};
use macon::drawing::{
    DisplayList, FillRule, PathBuilder, PathPrimitive, Point, Rect, RectPrimitive, StrokeStyle,
};
use macon::prelude::*;
use macon::widgets::Canvas;
use macon_ui::engine::display_list::Primitive;
use macon_ui::testing::Harness;

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/chart.rs"]
mod chart;

const WINDOW: Size = Size::new(480.0, 280.0);

/// All paths and the places of all rectangles of a picture, also inside a clip.
fn drawn(list: &DisplayList) -> (Vec<PathPrimitive>, Vec<Rect>) {
    let (mut paths, mut rects) = (Vec::new(), Vec::new());
    for primitive in list.iter_flat() {
        match primitive {
            Primitive::Path(path) => paths.push(path.clone()),
            Primitive::Rect(rect) => rects.push(rect.rect),
            Primitive::Clip(group) => {
                let (more, inside) = drawn(group.content());
                paths.extend(more);
                rects.extend(inside);
            }
            _ => {}
        }
    }
    (paths, rects)
}

/// The line that the chart has to draw through `points`.
fn stroke(points: &[Point], theme: &Theme) -> PathPrimitive {
    let mut path = PathBuilder::new();
    path.move_to(points[0]);
    for point in &points[1..] {
        path.line_to(*point);
    }
    PathPrimitive::stroke(
        path.finish().expect("a line"),
        StrokeStyle::new(2.0).expect("a width"),
        theme.colors.primary,
    )
}

#[test]
fn the_chart_draws_its_icon_and_a_line_through_its_values() {
    let rain = vec![0, 40, 20];
    let mut ui = Harness::new(chart::Chart { rain }, WINDOW);
    let theme = ui.app().theme();
    let id = WidgetId::from_keys(["chart"]);
    let Rect { origin, size } = ui.rect_of(&id).expect("the canvas");
    let (paths, _) = drawn(ui.render());
    let [icon, line] = paths.as_slice() else {
        panic!("not an icon and a line: {paths:?}");
    };

    // The icon has four curves between its start and its end.
    assert_eq!(icon.path.segment_count(), 6);
    assert_eq!(icon.color, theme.colors.primary);

    // From the room of the icon to the right edge, less the width of the line on every side.
    let (left, right) = (origin.x + 34.0, origin.x + size.width - 2.0);
    let (top, bottom) = (origin.y + 2.0, origin.y + size.height - 2.0);
    let points = [
        Point::new(left, bottom),
        Point::new((left + right) / 2.0, top),
        Point::new(right, (top + bottom) / 2.0),
    ];
    assert_eq!(*line, stroke(&points, &theme));
}

#[test]
fn a_chart_without_a_line_keeps_the_rest_of_its_picture() {
    let rain = vec![3, 14];
    let mut ui = Harness::new(chart::Chart { rain }, WINDOW);
    let id = WidgetId::from_keys(["chart"]);
    let Rect { origin, size } = ui.rect_of(&id).expect("the canvas");
    let axis = Rect::new(
        Point::new(origin.x + 32.0, origin.y + size.height - 1.0),
        Size::new(size.width - 32.0, 1.0),
    );
    let (whole, rects) = drawn(ui.render());
    assert_eq!(whole.len(), 2);
    assert!(rects.contains(&axis));

    // Without a value and with one there is no line. The icon and the axis are still there.
    ui.click(&WidgetId::from_keys(["buttons", "clear"]));
    for values in 0..2 {
        assert_eq!(ui.app().rain.len(), values);
        let (paths, rects) = drawn(ui.render());
        assert_eq!(paths, whole[..1], "{values} values");
        assert!(rects.contains(&axis), "{values} values");
        ui.click(&WidgetId::from_keys(["buttons", "next"]));
    }
    assert_eq!(ui.app().rain.len(), 2);
    assert_eq!(drawn(ui.render()).0.len(), 2);
}

/// The painter runs only for a new `paint_key`, so two states with one key would show the picture of the first.
#[test]
fn the_chart_draws_new_values_whatever_they_are() {
    let start = |rain| Harness::new(chart::Chart { rain }, WINDOW);
    let line = |ui: &mut Harness<chart::Chart>| drawn(ui.render()).0.pop();
    let mut ui = start(vec![0, 35]);
    let before = line(&mut ui);
    let expected = line(&mut start(vec![1, 4]));
    assert_ne!(before, expected);
    // A key such as `31 * first + second` is the same for both.
    ui.app_mut().rain = vec![1, 4];
    assert_eq!(line(&mut ui), expected, "the old line stays");
}

/// What the documentation of `macon::drawing` says about paths that cannot be built: an error, and no panic.
#[test]
fn a_path_that_cannot_be_built_is_an_error() {
    let at = Point::new;
    let line = |from, to| PathBuilder::new().move_to(from).line_to(to).finish();
    assert!(line(at(0.0, 0.0), at(1.0, 1.0)).is_ok());

    for (what, path) in [
        ("nothing", PathBuilder::new().finish()),
        (
            "no start",
            PathBuilder::new().line_to(at(1.0, 1.0)).finish(),
        ),
        ("a start", PathBuilder::new().move_to(at(1.0, 1.0)).finish()),
        ("one place", line(at(1.0, 1.0), at(1.0, 1.0))),
        ("NaN", line(at(0.0, 0.0), at(f32::NAN, 1.0))),
        ("infinity", line(at(0.0, 0.0), at(1.0, f32::INFINITY))),
        ("far away", line(at(0.0, 0.0), at(1.1e6, 0.0))),
    ] {
        assert!(
            matches!(path, Err(EngineError::InvalidPath(_))),
            "{what}: {path:?}"
        );
    }
    for width in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let stroke = StrokeStyle::new(width);
        assert!(
            matches!(stroke, Err(EngineError::InvalidPath(_))),
            "{width}: {stroke:?}"
        );
    }
}

/// What the painter below draws beside its paths. Nothing else in the window has this place.
const MARK: Rect = Rect::new(Point::new(3.0, 4.0), Size::new(5.0, 6.0));

/// An application whose painter gets a value that is not a number.
struct Broken;

impl Ui for Broken {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        Element::canvas(Canvas::new(|canvas| {
            let color = canvas.theme.colors.primary;
            let mut list = DisplayList::new();
            list.push_rect(RectPrimitive::new(MARK, color));
            for x in [f32::NAN, 9.0] {
                let mut path = PathBuilder::new();
                path.move_to(canvas.rect.origin).line_to(Point::new(x, 9.0));
                if let Ok(path) = path.finish() {
                    list.push_path(PathPrimitive::fill(path, FillRule::EvenOdd, color));
                }
            }
            list
        }))
        .height(Length::Fixed(48.0))
    }
}

#[test]
fn only_the_broken_path_is_missing() {
    let mut ui = Harness::new(Broken, WINDOW);
    let (paths, rects) = drawn(ui.render());
    assert_eq!(paths.len(), 1);
    assert!(rects.contains(&MARK), "{rects:?}");
}
