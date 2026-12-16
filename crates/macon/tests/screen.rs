//! `screen` keeps the screens of an application apart: what macon-ui remembers about a widget, such as the focus, does
//! not move to the widget at the same place of the next screen. CPU only (the macon-ui test harness).

use macon::app::{UiCx, WidgetId};
use macon::prelude::*;
use macon_ui::id::Segment;
use macon_ui::testing::Harness;

const WINDOW: Size = Size::new(400.0, 300.0);

/// How a screen becomes the root of the view.
type Wrap = fn(&'static str, Element<Msg>) -> Element<Msg>;

#[derive(Clone)]
enum Msg {
    Go(&'static str),
    GoAndFocus(&'static str, WidgetId),
    Text(String),
}

/// Two screens of one shape, `"one"` and `"two"`: a text field above a long list that scrolls.
struct Pages {
    wrap: Wrap,
    shown: &'static str,
    one: String,
    two: String,
}

impl Pages {
    fn start(wrap: Wrap) -> Harness<Self> {
        let pages = Self {
            wrap,
            shown: "one",
            one: String::new(),
            two: String::new(),
        };
        Harness::new(pages, WINDOW)
    }

    fn text(&self) -> &String {
        if self.shown == "one" {
            &self.one
        } else {
            &self.two
        }
    }
}

impl Ui for Pages {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Go(screen) | Msg::GoAndFocus(screen, _) => self.shown = screen,
            Msg::Text(text) if self.shown == "one" => self.one = text,
            Msg::Text(text) => self.two = text,
        }
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        if let Msg::GoAndFocus(_, id) = &msg {
            cx.focus(id);
        }
        self.update(msg);
    }

    fn view(&self) -> Element<Msg> {
        let lines = (0..40).map(|line| label(format!("line {line}"))).collect();
        let content = column([
            input(self.text(), Msg::Text).with_key("field"),
            Element::scroll_view(lines).fill().with_key("list"),
        ]);
        (self.wrap)(self.shown, content)
    }
}

/// The id of the one widget with this key, wherever it is.
fn find(ui: &Harness<Pages>, key: &str) -> WidgetId {
    let mut ids = ui.layout().nodes().iter().map(|node| &node.id);
    let id = ids.find(|id| id.path().last() == Some(&Segment::Keyed(key.into())));
    id.expect("a widget with this key").clone()
}

/// The two forms that look right and are not: macon-ui ignores the key of the root element.
#[test]
fn without_screen_the_next_screen_inherits_the_focus_and_the_scroll_position() {
    let forms: [(&str, Wrap); 2] = [
        ("no key", |_, content| content),
        ("a key on the root", |key, content| content.with_key(key)),
    ];
    for (what, wrap) in forms {
        let mut ui = Pages::start(wrap);
        let [field, list] = ["field", "list"].map(|key| WidgetId::from_keys([key]));
        ui.click(&field).type_text("a");
        let middle = ui.rect_of(&list).expect("the list").origin;
        ui.scroll_at(middle, -3.0);
        let scrolled = ui.ui_app().runtime().scroll_offset(&list);
        assert!(scrolled > Some(0.0), "{what}: {scrolled:?}");

        ui.post([Msg::Go("two")]);
        assert_eq!(ui.focused(), Some(field), "{what}");
        let offset = ui.ui_app().runtime().scroll_offset(&list);
        assert_eq!(offset, scrolled, "{what}");
        ui.type_text("b");
        assert_eq!(ui.app().two, "b", "{what}: typed into the next screen");
    }
}

#[test]
fn screen_keeps_the_focus_and_the_scroll_position_apart() {
    let mut ui = Pages::start(screen);
    let field = find(&ui, "field");
    ui.click(&field).type_text("a");
    assert_eq!(ui.app().one, "a");
    let list = find(&ui, "list");
    let middle = ui.rect_of(&list).expect("the list").origin;
    ui.scroll_at(middle, -3.0);
    let offset = |ui: &Harness<Pages>| ui.ui_app().runtime().scroll_offset(&find(ui, "list"));
    assert!(offset(&ui) > Some(0.0));

    ui.post([Msg::Go("two")]).type_text("b");
    assert_eq!(ui.focused(), None);
    assert_eq!(ui.app().two, "", "typed into a screen without a focus");
    assert_eq!(offset(&ui), Some(0.0));

    // A screen that was left starts again. What has to stay is in the state of the application.
    ui.post([Msg::Go("one")]);
    assert_eq!(ui.focused(), None);
    assert_eq!(offset(&ui), Some(0.0));
    assert_eq!(ui.app().one, "a");
}

/// Puts the caret of the first screen inside its text, and types a digit. Then it goes to the second screen and back,
/// gives the field there the focus without a click, which would move the caret, and types another digit each time. The
/// texts of both screens at the end.
fn type_on_both_screens(wrap: Wrap) -> [String; 2] {
    let mut ui = Pages::start(wrap);
    ui.app_mut().two = "xyz".to_owned();
    let field = find(&ui, "field");
    ui.click(&field).type_text("abc");
    ui.press("Home").press("Right").type_text("1");
    assert_eq!(ui.app().one, "a1bc", "the caret is not inside the text");
    for (screen, digit) in [("two", "2"), ("one", "3")] {
        ui.post([Msg::Go(screen)]);
        let field = find(&ui, "field");
        ui.post([Msg::GoAndFocus(screen, field)]).type_text(digit);
    }
    [ui.app().one.clone(), ui.app().two.clone()]
}

#[test]
fn without_screen_the_next_screen_inherits_the_caret() {
    let forms: [(&str, Wrap); 2] = [
        ("no key", |_, content| content),
        ("a key on the root", |key, content| content.with_key(key)),
    ];
    for (what, wrap) in forms {
        assert_eq!(type_on_both_screens(wrap), ["a1b3c", "xy2z"], "{what}");
    }
}

/// The caret of a screen that comes back is at the end of the text, like the one of a new screen.
#[test]
fn screen_keeps_the_caret_apart() {
    assert_eq!(type_on_both_screens(screen), ["a1bc3", "xyz2"]);
}

/// The same screen in the next view is the same one.
#[test]
fn a_screen_that_stays_keeps_its_focus() {
    let mut ui = Pages::start(screen);
    let field = find(&ui, "field");
    ui.click(&field);
    for text in ["a", "b", "c"] {
        ui.type_text(text);
    }
    ui.post([Msg::Go("one")]);
    assert_eq!(ui.focused(), Some(field));
    assert_eq!(ui.app().one, "abc");
}

#[test]
fn the_path_to_a_widget_goes_through_the_key_of_its_screen() {
    let field = WidgetId::from_keys(["two", "field"]);
    let mut ui = Pages::start(screen);
    ui.post([Msg::GoAndFocus("two", field.clone())]);
    assert_eq!(ui.focused(), Some(field));
    ui.type_text("b");
    assert_eq!(ui.app().two, "b");

    // The path without `screen` finds nothing.
    let mut ui = Pages::start(screen);
    ui.post([Msg::GoAndFocus("two", WidgetId::from_keys(["field"]))]);
    assert_eq!(ui.focused(), None);
}

/// Below another element the path has the place of the screen, then its key. `with_key` gives the place a name.
#[test]
fn a_screen_below_the_root_has_its_place_in_the_path() {
    let forms: [(Wrap, WidgetId); 2] = [
        (
            |key, content| column([label("navigation"), screen(key, content)]),
            WidgetId::root().positional_child(1),
        ),
        (
            |key, content| column([label("navigation"), screen(key, content).with_key("main")]),
            WidgetId::from_keys(["main"]),
        ),
    ];
    for (wrap, place) in forms {
        let mut ui = Pages::start(wrap);
        let field = place.keyed_child("two".into()).keyed_child("field".into());
        ui.post([Msg::GoAndFocus("two", field.clone())]);
        assert_eq!(ui.focused(), Some(field));
        ui.post([Msg::Go("one")]).type_text("a");
        assert_eq!(ui.focused(), None);
        assert_eq!(ui.app().one, "");
    }
}

/// Shows one tree.
struct Show(fn() -> Element<Msg>);

impl Ui for Show {
    type Msg = Msg;

    fn update(&mut self, _: Msg) {}

    fn view(&self) -> Element<Msg> {
        (self.0)()
    }
}

/// The boxes of every element of the view, with the one of their content, from the root down.
fn boxes(view: fn() -> Element<Msg>) -> Vec<String> {
    let ui = Harness::new(Show(view), WINDOW);
    let nodes = ui.layout().nodes().iter();
    nodes
        .map(|node| format!("{:?} {:?}", node.rect, node.content))
        .collect()
}

#[test]
fn the_content_has_the_rectangles_that_it_has_without_screen() {
    fn page() -> Element<Msg> {
        let fields = column([
            input("", Msg::Text),
            button("Wide", Msg::Go("one")).fill_width(),
        ]);
        column([label("Page").title(), fields.fill_width(), label("below")])
            .padding(Insets::all(16.0))
            .gap(8.0)
            .justify_between()
    }

    // As the root, which fills the window whatever its size says.
    let root = boxes(page);
    assert_eq!(boxes(|| screen("page", page()))[1..], root);
    assert_eq!(boxes(|| screen("page", page().size(10.0, 10.0)))[1..], root);

    // Next to something else, where it takes the rest of the window.
    let filled = boxes(|| column([label("navigation"), page().fill()]));
    let wrapped = boxes(|| column([label("navigation"), screen("page", page())]));
    assert_eq!(wrapped[..2], filled[..2]);
    assert_eq!(wrapped[3..], filled[2..]);
}

/// The root ignores its own limits, and the content of a screen is not the root. The screen fills its container anyway.
#[test]
fn the_limits_of_the_content_still_count() {
    fn page() -> Element<Msg> {
        column([label("Page")]).max_size(Size::new(120.0, 90.0))
    }
    let size = |view, path: &[&'static str]| {
        let ui = Harness::new(Show(view), WINDOW);
        let rect = ui.rect_of(&WidgetId::from_keys(path.iter().copied()));
        rect.map(|rect| rect.size)
    };
    let limited = Some(Size::new(120.0, 90.0));
    assert_eq!(size(|| screen("page", page()), &["page"]), limited);

    let below = || stack([screen("page", page()).with_key("main")]);
    assert_eq!(size(below, &["main"]), Some(WINDOW));
    assert_eq!(size(below, &["main", "page"]), limited);
}
