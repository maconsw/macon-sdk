//! The application that shows a tree, the screens it runs on, and the comparison of two trees.

use std::fmt;

use macon_ui::components::Element;
use macon_ui::engine::display_list::DisplayList;
use macon_ui::engine::geometry::Size;
use macon_ui::id::WidgetId;
use macon_ui::layouts::{Insets, LayoutTree};
use macon_ui::runtime::Ui;
use macon_ui::testing::{Harness, dump_display_list};
use macon_ui::themes::Theme;

/// Which API builds a tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Api {
    Sdk,
    Upstream,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Press,
    Text(String),
    Notes(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    pub presses: u32,
    pub text: String,
    pub notes: String,
}

/// Shows the tree that `view` builds from the state.
pub struct App<'a> {
    pub state: State,
    view: &'a dyn Fn(&State) -> Element<Msg>,
    dark: bool,
}

impl Ui for App<'_> {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Press => self.state.presses += 1,
            Msg::Text(text) => self.state.text = text,
            Msg::Notes(notes) => self.state.notes = notes,
        }
    }

    fn view(&self) -> Element<Msg> {
        (self.view)(&self.state)
    }

    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub dark: bool,
}

impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let theme = if self.dark { "dark" } else { "light" };
        let Self { width, height, .. } = self;
        write!(f, "{width}x{height} at {} ({theme})", self.scale)
    }
}

/// Large enough for every test tree, so nothing is clamped or clipped.
pub const ROOMY: Screen = Screen {
    width: 800.0,
    height: 600.0,
    scale: 1.0,
    dark: false,
};

/// Roomy, wide, tall and too small for the content, in both themes; one size at a fractional scale.
pub fn screens() -> Vec<Screen> {
    let sizes = [
        (ROOMY.width, ROOMY.height, ROOMY.scale),
        (1280.0, 300.0, 1.5),
        (360.0, 900.0, 1.0),
        (90.0, 70.0, 1.0),
    ];
    let mut screens = Vec::new();
    for (width, height, scale) in sizes {
        for dark in [false, true] {
            screens.push(Screen {
                width,
                height,
                scale,
                dark,
            });
        }
    }
    screens
}

pub fn start<'a>(view: &'a dyn Fn(&State) -> Element<Msg>, screen: Screen) -> Harness<App<'a>> {
    let app = App {
        state: State::default(),
        view,
        dark: screen.dark,
    };
    Harness::builder(app, Size::new(screen.width, screen.height))
        .scale(screen.scale)
        .start()
}

/// What a tree looks like on a screen.
#[derive(PartialEq)]
pub struct Frame {
    pub layout: LayoutTree,
    pub painted: DisplayList,
    pub reachable: Vec<WidgetId>,
}

pub fn frame(ui: &mut Harness<App<'_>>) -> Frame {
    let painted = ui.render().clone();
    // A rejected tree is replaced by a fallback, and two fallbacks are always equal.
    let error = ui.ui_app().last_error();
    assert!(error.is_none(), "the tree was rejected: {error:?}");
    Frame {
        layout: ui.layout().clone(),
        painted,
        reachable: ui.interactive_ids(),
    }
}

pub fn frame_of(tree: &Element<Msg>, screen: Screen) -> Frame {
    frame(&mut start(&|_| tree.clone(), screen))
}

/// The dumps are only for the reader: the comparison is on the values.
pub fn assert_same_frame(what: &str, screen: Screen, sdk: &Frame, upstream: &Frame) {
    let differing = sdk
        .layout
        .nodes()
        .iter()
        .zip(upstream.layout.nodes())
        .find(|(a, b)| a != b);
    assert!(
        sdk.layout == upstream.layout,
        "{what} on {screen}: different layout, first at (sdk, upstream) {differing:#?}"
    );
    assert!(
        sdk.painted == upstream.painted,
        "{what} on {screen}: different painting\nsdk:\n{}upstream:\n{}",
        dump_display_list(&sdk.painted),
        dump_display_list(&upstream.painted)
    );
    assert!(
        sdk.reachable == upstream.reachable,
        "{what} on {screen}: different reachable widgets"
    );
}

pub fn assert_same(what: &str, screens: &[Screen], sdk: &Element<Msg>, upstream: &Element<Msg>) {
    for &screen in screens {
        let (sdk, upstream) = (frame_of(sdk, screen), frame_of(upstream, screen));
        assert_same_frame(what, screen, &sdk, &upstream);
    }
    // Also sees what a frame hides, such as the alignment of an element without children. Callbacks compare by
    // address, so trees with a text field are never equal.
    assert!(
        has_callback(upstream) || sdk == upstream,
        "{what}: same frames, but different elements"
    );
}

fn has_callback(element: &Element<Msg>) -> bool {
    matches!(element.tag(), "text_input" | "text_area")
        || element.children().iter().any(has_callback)
}

/// A constructor that takes children.
pub type Container = fn(Vec<Element<Msg>>) -> Element<Msg>;

/// The containers that the element under test is placed in.
pub const PARENTS: [Container; 3] = [Element::row, Element::column, Element::stack];

/// `element` between two neighbours in a container that fills the window, so it has free space around it.
pub fn placed(parent: Container, element: Element<Msg>) -> Element<Msg> {
    parent(vec![
        Element::label("before"),
        element,
        Element::button("after", Msg::Press),
    ])
    .fill()
    .padding(Insets::all(6.0))
    .gap(5.0)
}

/// The names of the functions declared by the lines of `source` that start with `prefix`, sorted.
pub fn declared<'a>(source: &'a str, prefix: &str) -> Vec<&'a str> {
    let mut names: Vec<_> = source
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .map(|rest| rest.split(['(', '<']).next().unwrap())
        .collect();
    names.sort_unstable();
    names
}
