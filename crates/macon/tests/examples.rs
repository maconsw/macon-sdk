//! The examples work: their widgets change the state and the picture. What is in their `main` (title, shortcuts, close)
//! needs the private runner of `Application`, so `src/app/tests.rs` tests it.

use std::time::Duration;

use macon::app::{ButtonState, NamedKey, PlatformEvent, PointerButton, ScrollDelta, WidgetId};
use macon::prelude::*;
use macon::widgets::{
    DockAction, SortOrder, SplitAxis, dock_panel_key, dock_tabs_key, splitter_key,
};
use macon_ui::engine::display_list::{DisplayList, Primitive};
use macon_ui::engine::geometry::{Color, Point, Rect};
use macon_ui::id::Segment;
use macon_ui::testing::{Harness, dump_display_list};

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/chat.rs"]
mod chat;
#[allow(dead_code)]
#[path = "../examples/counter.rs"]
mod counter;
#[allow(dead_code)]
#[path = "../examples/files.rs"]
mod files;
#[allow(dead_code)]
#[path = "../examples/form.rs"]
mod form;
#[allow(dead_code)]
#[path = "../examples/screens.rs"]
mod screens;
#[allow(dead_code)]
#[path = "../examples/settings.rs"]
mod settings;
#[allow(dead_code)]
#[path = "../examples/todo.rs"]
mod todo;
#[allow(dead_code)]
#[path = "../examples/workspace.rs"]
mod workspace;

fn painted<A: Ui>(ui: &mut Harness<A>) -> String
where
    A::Msg: Clone + 'static,
{
    dump_display_list(ui.render())
}

/// The id of the one widget with this key, wherever it is.
fn find<A: Ui>(ui: &Harness<A>, key: &str) -> WidgetId
where
    A::Msg: Clone + 'static,
{
    let mut ids = ui.layout().nodes().iter().map(|node| &node.id);
    let id = ids.find(|id| id.path().last() == Some(&Segment::Keyed(key.into())));
    id.expect("a widget with this key").clone()
}

/// The ids of the widgets of one kind inside `parent`, in the order of the tree.
fn inside<A: Ui>(ui: &Harness<A>, parent: &WidgetId, tag: &str) -> Vec<WidgetId>
where
    A::Msg: Clone + 'static,
{
    let nodes = ui.layout().nodes().iter();
    nodes
        .filter(|node| node.tag == tag && node.id.is_descendant_of(parent))
        .map(|node| node.id.clone())
        .collect()
}

/// The point at these parts of the width and the height of a widget.
fn point<A: Ui>(ui: &Harness<A>, id: &WidgetId, x: f32, y: f32) -> Point
where
    A::Msg: Clone + 'static,
{
    let Rect { origin, size } = ui.rect_of(id).expect("a widget with this id");
    Point::new(origin.x + size.width * x, origin.y + size.height * y)
}

/// Everything that is drawn, also what is inside a clip.
fn primitives(list: &DisplayList) -> Vec<&Primitive> {
    let mut all = Vec::new();
    for primitive in list.iter_flat() {
        match primitive {
            Primitive::Clip(group) => all.extend(primitives(group.content())),
            _ => all.push(primitive),
        }
    }
    all
}

/// Presses the primary button at `from`, moves the pointer to `to` and releases the button there.
fn drag<A: Ui>(ui: &mut Harness<A>, from: Point, to: Point)
where
    A::Msg: Clone + 'static,
{
    let button = |state, position| PlatformEvent::PointerButton {
        button: PointerButton::Primary,
        state,
        position,
    };
    ui.hover(from).send(button(ButtonState::Pressed, from));
    ui.hover(Point::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0));
    ui.hover(to).send(button(ButtonState::Released, to));
}

#[test]
fn the_counter_counts() {
    let window = Size::new(480.0, 320.0);
    let mut ui = Harness::new(counter::Counter::default(), window);
    // The buttons are in a row without a key, after two labels.
    let buttons = WidgetId::root().positional_child(2);
    let steps = [
        ("increment", 1),
        ("increment", 2),
        ("decrement", 1),
        ("reset", 0),
        ("decrement", -1),
    ];
    for (button, count) in steps {
        ui.click(&buttons.keyed_child(button.into()));
        assert_eq!(ui.app().count, count, "after {button}");
        let painted = painted(&mut ui);
        let shown = format!("\"{count}\"");
        assert!(painted.contains(&shown), "{shown} is not in:\n{painted}");
    }
}

fn start_form() -> Harness<form::Form> {
    Harness::new(form::Form::default(), Size::new(480.0, 480.0))
}

#[test]
fn the_form_takes_text_and_saves() {
    let mut ui = start_form();
    let path = |keys: &[&str]| WidgetId::from_keys(keys.iter().copied());
    ui.click(&path(&["fields", "name"])).type_text("Ada");
    assert_eq!(ui.app().name, "Ada");
    assert!(ui.app().unsaved, "the new name is not a change");
    assert!(painted(&mut ui).contains("Unsaved changes"));

    ui.click(&path(&["fields", "actions", "save"]));
    assert!(!ui.app().unsaved, "not saved");
    assert!(painted(&mut ui).contains("No unsaved changes"));

    ui.click(&path(&["fields", "notes"]))
        .type_text("first")
        .press("Enter")
        .type_text("second");
    assert_eq!(ui.app().notes, "first\nsecond");
    assert!(ui.app().unsaved, "the new notes are not a change");
    assert_eq!(ui.app().name, "Ada");
}

/// `Close` is the message that `main` gives to `on_close`.
#[test]
fn the_form_asks_before_it_drops_changes() {
    use form::Msg;

    let mut ui = start_form();
    ui.post([Msg::Close]);
    assert!(ui.exited(), "nothing to lose, but the window stayed open");

    let mut ui = start_form();
    let name = WidgetId::from_keys(["fields", "name"]);
    ui.post([Msg::Name("Ada".to_owned())]);
    assert!(ui.app().unsaved, "the new name is not a change");
    ui.click(&name);
    for answer in ["the button", "Escape"] {
        ui.post([Msg::Close]);
        assert!(!ui.exited(), "the changes are lost");
        assert!(painted(&mut ui).contains("Discard the changes?"));
        // The answer that loses nothing has the focus.
        ui.press(if answer == "Escape" {
            "Escape"
        } else {
            "Enter"
        });
        assert!(!ui.app().asking, "{answer}");
        assert!(!ui.exited(), "{answer}");
        assert_eq!(ui.focused().as_ref(), Some(&name), "{answer}");
    }

    // Saving answers the question too, because there is nothing to lose any more.
    ui.post([Msg::Close, Msg::Save]);
    assert!(!ui.app().asking);
    assert!(!ui.exited());

    ui.type_text("!");
    assert!(ui.app().unsaved, "the second change is not a change");
    ui.post([Msg::Close]);
    assert!(ui.app().asking, "no question before the changes are lost");
    assert!(!ui.exited(), "the changes are lost without an answer");
    ui.press("Tab").press("Enter");
    assert!(ui.exited(), "the changes were not discarded");
}

#[test]
fn the_screens_are_reached_and_keep_their_focus_apart() {
    use screens::{Msg, Screen, Screens};

    let mut ui = Harness::new(Screens::default(), Size::new(480.0, 320.0));
    let name = |ui: &Harness<Screens>| find(ui, "name");
    let go = |to: &str| WidgetId::from_keys(["navigation", to]);

    assert!(painted(&mut ui).contains("Hello, stranger!"));
    ui.click(&name(&ui)).type_text("Grace");
    assert!(painted(&mut ui).contains("Hello, Grace!"));

    // A shortcut leaves the focus where it is, unlike a click on the navigation.
    ui.post([Msg::Go(Screen::Settings)]).type_text("Ada");
    assert_eq!(ui.app().host, "", "typed into a field nobody chose");
    ui.click(&name(&ui)).type_text("Ada");
    assert_eq!(ui.app().host, "Ada");

    ui.click(&go("Home"));
    assert_eq!(ui.app().screen, Screen::Home);
    let home = painted(&mut ui);
    assert!(home.contains("Hello, Grace!"), "{home}");
    assert!(home.contains("Ada is glad to see you."), "{home}");
    ui.click(&go("Settings"));
    assert_eq!(ui.app().screen, Screen::Settings);
    assert!(painted(&mut ui).contains("Your name"));
}

/// The text of the button changes with the theme, so this looks at the colours of two things that stay as they are: the
/// background of the window and the label of the field.
#[test]
fn the_screens_change_their_theme() {
    use screens::{Msg, Screen, Screens};

    fn colors(ui: &mut Harness<Screens>) -> [Option<Color>; 2] {
        let list = ui.render();
        let background = list.iter().find_map(|primitive| match primitive {
            Primitive::Rect(rect) => Some(rect.fill),
            _ => None,
        });
        let label = list.iter().find_map(|primitive| match primitive {
            Primitive::Text(text) if text.text == "Your name" => Some(text.color),
            _ => None,
        });
        [background, label]
    }
    let of = |theme: Theme| [theme.colors.background, theme.colors.on_background].map(Some);
    let (light, dark) = (of(Theme::light()), of(Theme::dark()));
    assert!(light[0] != dark[0] && light[1] != dark[1]);

    let mut ui = Harness::new(Screens::default(), Size::new(480.0, 320.0));
    ui.post([Msg::Go(Screen::Settings)]);
    assert_eq!(colors(&mut ui), light);
    let button = find(&ui, "theme");
    ui.click(&button);
    assert_eq!(colors(&mut ui), dark);
    ui.click(&button);
    assert_eq!(colors(&mut ui), light);
}

#[test]
fn the_settings_are_changed_one_by_one_and_together() {
    use settings::Settings;

    let mut ui = Harness::new(Settings::default(), Size::new(320.0, 360.0));
    let painted = painted(&mut ui);
    for text in ["All", "Show the picture", "Smooth pixels", "Fill the frame"] {
        assert!(painted.contains(text), "`{text}` is not in:\n{painted}");
    }

    // Only some are on, so the box above them is mixed, and it turns on the rest first.
    assert_eq!(ui.app().on, [true, false, false]);
    let all = find(&ui, "all");
    ui.click(&all);
    assert_eq!(ui.app().on, [true; 3]);
    ui.click(&all);
    assert_eq!(ui.app().on, [false; 3]);

    let smooth = find(&ui, "Smooth pixels");
    ui.click(&smooth);
    assert_eq!(ui.app().on, [false, true, false]);
    // The click gave the box the focus. Space changes it, Enter does not.
    ui.press("Enter");
    assert_eq!(ui.app().on, [false, true, false]);
    ui.press("Space");
    assert_eq!(ui.app().on, [false; 3]);
}

/// The host of the harness has no renderer, so it refuses every texture. `src/app/tests.rs` shows the picture with one.
#[test]
fn the_settings_keep_the_place_of_a_picture_that_cannot_be_created() {
    use settings::{Msg, Picture, Settings};

    let mut ui = Harness::new(Settings::default(), Size::new(320.0, 360.0));
    let picture = find(&ui, "picture");
    let place = ui.rect_of(&picture).expect("a place for the picture");
    assert_eq!(place.size, Size::new(240.0, 120.0));

    ui.post([Msg::Load]);
    assert!(matches!(ui.app().picture, Picture::Failed(_)));
    let painted = painted(&mut ui);
    assert!(painted.contains("No picture: "), "{painted}");
    assert_eq!(ui.rect_of(&picture), Some(place));
}

/// A new GPU device has none of the old textures. Without a start message the picture is still `Loading`, and the host
/// of the harness refuses the texture, so `Failed` shows that the example asked for one.
#[test]
fn the_settings_create_the_picture_again_when_the_gpu_is_back() {
    use settings::{Picture, Settings};

    let mut ui = Harness::new(Settings::default(), Size::new(320.0, 360.0));
    assert_eq!(ui.app().picture, Picture::Loading);

    ui.send(PlatformEvent::GpuRestored);
    assert!(
        matches!(ui.app().picture, Picture::Failed(_)),
        "{:?}",
        ui.app().picture
    );
}

fn start_files() -> Harness<files::Files> {
    Harness::new(files::Files::default(), Size::new(820.0, 520.0))
}

/// The files whose rows are built, from the top.
fn rows(ui: &Harness<files::Files>) -> Vec<usize> {
    let rows = inside(ui, &find(ui, "files"), "list_entry");
    let file = |id: &WidgetId| match id.path().last() {
        Some(Segment::Keyed(key)) => key.as_str().strip_prefix("file-")?.parse().ok(),
        _ => None,
    };
    rows.iter()
        .map(|id| file(id).expect("the row of a file"))
        .collect()
}

/// The files whose rows are drawn as selected, and those whose boxes are drawn with a mark.
fn highlighted(ui: &mut Harness<files::Files>) -> [Vec<usize>; 2] {
    let selection = Theme::light().colors.selection;
    let (mut fills, mut marks) = (Vec::new(), Vec::new());
    for primitive in primitives(ui.render()) {
        match primitive {
            Primitive::Rect(rect) if rect.fill == selection => fills.push(rect.rect),
            Primitive::Path(path) => marks.push(path.offset),
            _ => {}
        }
    }
    let place = |key: String| ui.rect_of(&find(ui, &key)).expect("a place");
    let shown = rows(ui).into_iter();
    let selected = |at: &usize| fills.contains(&place(format!("file-{at}")));
    let marked = |at: &usize| {
        let Rect { origin, size } = place(format!("mark-{at}"));
        marks.iter().any(|mark| {
            (origin.x..origin.x + size.width).contains(&mark.x)
                && (origin.y..origin.y + size.height).contains(&mark.y)
        })
    };
    [
        shown.clone().filter(selected).collect(),
        shown.filter(marked).collect(),
    ]
}

#[test]
fn the_files_are_sorted_by_a_click_on_a_title() {
    use files::{MODIFIED, NAME, SIZE};

    let mut ui = start_files();
    let titles = inside(&ui, &find(&ui, "files"), "button");
    assert_eq!(titles.len(), 3, "the marks cannot be sorted");
    let all = ui.app().files.clone();
    let sizes = |ui: &Harness<files::Files>| -> Vec<usize> {
        rows(ui).iter().map(|&at| all[at].size).collect()
    };

    let first = rows(&ui);
    assert!((10..40).contains(&first.len()), "{} rows", first.len());
    assert!(first.iter().map(|&at| &all[at].name).is_sorted());
    assert!(painted(&mut ui).contains("Name \u{25B4}"));

    ui.click(&titles[SIZE]);
    let ascending = sizes(&ui);
    assert!(ascending.is_sorted(), "{ascending:?}");
    assert_eq!(ascending.first(), all.iter().map(|file| &file.size).min());
    assert!(painted(&mut ui).contains("Size \u{25B4}"));

    ui.click(&titles[SIZE]);
    let descending = sizes(&ui);
    assert!(descending.is_sorted_by(|a, b| a >= b), "{descending:?}");
    assert_eq!(descending.first(), all.iter().map(|file| &file.size).max());
    assert!(painted(&mut ui).contains("Size \u{25BE}"));

    // Another title starts from the lowest again.
    ui.click(&titles[MODIFIED]);
    assert_eq!(ui.app().sorted, (MODIFIED, SortOrder::Ascending));
    assert!(rows(&ui).iter().map(|&at| all[at].modified).is_sorted());
    ui.click(&titles[NAME]);
    // The first frame does not know the height of the table yet and builds a few more rows.
    assert_eq!(rows(&ui)[..10], first[..10]);
}

#[test]
fn the_selection_and_the_marks_stay_on_their_files() {
    let mut ui = start_files();
    assert!(painted(&mut ui).contains("No file selected"));
    let shown = rows(&ui);
    let (selected, marked) = (shown[2], shown[4]);
    ui.click(&find(&ui, &format!("file-{selected}")));
    assert_eq!(ui.app().selected, Some(selected));
    assert!(!painted(&mut ui).contains("No file selected"));

    // The checkbox takes the click, so its row is not selected.
    ui.click(&find(&ui, &format!("mark-{marked}")));
    assert!(ui.app().marked.iter().eq([&marked]));
    assert_eq!(ui.app().selected, Some(selected));
    assert!(painted(&mut ui).contains("1 marked"));
    let expected = [vec![selected], vec![marked]];
    assert_eq!(highlighted(&mut ui), expected);

    let titles = inside(&ui, &find(&ui, "files"), "button");
    ui.click(&titles[files::NAME]);
    assert_ne!(rows(&ui)[2], selected, "not sorted");
    assert_eq!(ui.app().selected, Some(selected));
    assert!(ui.app().marked.iter().eq([&marked]));
    // The first files are the last ones now. No row at the top took over their colour or their mark.
    assert_eq!(highlighted(&mut ui), [vec![], vec![]]);
    let table = point(&ui, &find(&ui, "files"), 0.5, 0.5);
    ui.scroll_at(table, -1e6);
    assert_eq!(highlighted(&mut ui), expected);
    ui.scroll_at(table, 1e6);

    ui.click(&titles[files::NAME]);
    assert_eq!(highlighted(&mut ui), expected);
    let mark = find(&ui, &format!("mark-{marked}"));
    ui.click(&mark);
    assert!(ui.app().marked.is_empty(), "the second click marks again");
    ui.click(&mark);
    assert!(!ui.app().marked.is_empty(), "nothing to clear");
    ui.click(&find(&ui, "clear"));
    assert!(ui.app().marked.is_empty(), "not cleared");
}

#[test]
fn the_columns_and_the_panes_keep_the_sizes_that_the_user_drags() {
    let mut ui = start_files();
    let columns = inside(&ui, &find(&ui, "files"), "splitter");
    assert_eq!(columns.len(), 3);
    let panes = WidgetId::root().keyed_child(splitter_key(0));

    for (splitter, by) in [(&columns[0], -50.0), (&panes, 60.0)] {
        let from = point(&ui, splitter, 0.5, 0.5);
        let to = Point::new(from.x + by, from.y);
        drag(&mut ui, from, to);
        // The widget forgets the drag at its end, so the splitter is there only when the application kept the sizes.
        let now = point(&ui, splitter, 0.5, 0.5);
        assert!((now.x - to.x).abs() < 1.0, "{now:?} and not {to:?}");
    }
    let width = ui.app().columns[files::SIZE];
    assert!((width - 140.0).abs() < 1.0, "{width}");
    let width = ui.app().panes[0];
    assert!((width - 260.0).abs() < 1.0, "{width}");

    ui.click(&find(&ui, "sizes"));
    let first = files::Files::default();
    assert_eq!(ui.app().columns, first.columns);
    assert_eq!(ui.app().panes, first.panes);
}

/// In a narrow window the columns keep their widths, and the last one is reached by scrolling to the side.
#[test]
fn the_table_of_the_files_scrolls_to_the_side() {
    let mut ui = Harness::new(files::Files::default(), Size::new(480.0, 520.0));
    let table = find(&ui, "files");
    let node = |ui: &Harness<files::Files>| {
        let node = ui.layout().get(&table).expect("the table");
        (node.rect, node.clip.expect("a pane that cuts it off"))
    };
    let (whole, seen) = node(&ui);
    assert!(whole.size.width > seen.size.width, "{whole:?} in {seen:?}");

    let position = Point::new(seen.origin.x + 20.0, 200.0);
    let delta = ScrollDelta::Lines { x: -1e3, y: 0.0 };
    ui.send(PlatformEvent::Scroll { delta, position });
    let right = node(&ui).0.origin.x + whole.size.width;
    assert!(
        (right - 480.0).abs() < 1.0,
        "the last column ends at {right}"
    );
}

fn start_workspace() -> Harness<workspace::Workspace> {
    let workspace = workspace::Workspace::new().expect("the first layout");
    Harness::new(workspace, Size::new(960.0, 600.0))
}

/// Every text that is drawn, and where.
fn drawn_texts(ui: &mut Harness<workspace::Workspace>) -> Vec<(String, Point)> {
    let all = primitives(ui.render()).into_iter();
    all.filter_map(|primitive| match primitive {
        Primitive::Text(text) => Some((text.text.to_string(), text.origin)),
        _ => None,
    })
    .collect()
}

/// A point on the tab with this title.
fn tab(ui: &mut Harness<workspace::Workspace>, title: &str) -> Point {
    let texts = drawn_texts(ui);
    let found = texts.iter().find(|(text, _)| text == title);
    let (_, at) = found.unwrap_or_else(|| panic!("no tab `{title}` in {texts:?}"));
    Point::new(at.x + 3.0, at.y + 3.0)
}

/// The id of the content of a panel.
fn content(ui: &Harness<workspace::Workspace>, panel: &str) -> WidgetId {
    find(ui, "dock").keyed_child(dock_panel_key(&panel.into()))
}

/// The button that moves a panel. It is in the two areas that scroll the panel.
fn move_right(ui: &Harness<workspace::Workspace>, panel: &str) -> WidgetId {
    let scrolled = content(ui, panel).positional_child(0);
    scrolled.keyed_child("right".into())
}

#[test]
fn a_tab_of_the_workspace_is_dragged_and_the_layout_is_reset() {
    let mut ui = start_workspace();
    let first = ui.app().tree.to_spec();
    let group = |ui: &Harness<workspace::Workspace>, panel: &str| {
        let group = ui.app().tree.group_of(&panel.into());
        group.expect("the group of a panel")
    };
    assert_eq!(group(&ui, "lib"), group(&ui, "main"));

    // Near the right side of another panel: that group is split.
    let from = tab(&mut ui, "lib.rs");
    let to = point(&ui, &content(&ui, "build"), 0.85, 0.5);
    drag(&mut ui, from, to);
    assert_ne!(
        group(&ui, "lib"),
        group(&ui, "main"),
        "the tab did not move"
    );
    let build = point(&ui, &content(&ui, "build"), 1.0, 0.0);
    let lib = point(&ui, &content(&ui, "lib"), 0.0, 0.0);
    assert!(lib.x >= build.x && lib.y == build.y, "{lib:?}, {build:?}");
    assert!(painted(&mut ui).contains("Layout changed"));

    // On the tabs of another group: the tab joins them.
    let from = tab(&mut ui, "Notes");
    let folder = find(&ui, "dock").keyed_child(dock_tabs_key(group(&ui, "folder")));
    let to = point(&ui, &folder, 0.9, 0.5);
    drag(&mut ui, from, to);
    assert_eq!(group(&ui, "notes"), group(&ui, "folder"));

    ui.click(&find(&ui, "reset"));
    assert_eq!(ui.app().tree.to_spec(), first);
    assert!(painted(&mut ui).contains("Layout reset"));
}

#[test]
fn the_tabs_of_the_workspace_close_and_open_again() {
    let mut ui = start_workspace();
    let first = ui.app().tree.to_spec();
    for (panel, title) in [
        ("lib", "lib.rs"),
        ("main", "main.rs"),
        ("notes", "Notes"),
        ("folder", "Folder"),
        ("build", "Build"),
    ] {
        let at = tab(&mut ui, title);
        ui.click_at(at).press("Delete");
        assert_eq!(ui.app().tree.group_of(&panel.into()), None, "{title}");
    }
    assert!(painted(&mut ui).contains("All panels are closed"));
    ui.click(&find(&ui, "open"));
    assert_eq!(ui.app().tree.to_spec(), first);
}

#[test]
fn the_layout_of_the_workspace_is_saved_and_loaded() {
    let mut ui = start_workspace();
    let first = ui.app().tree.to_spec();
    ui.click(&find(&ui, "load"));
    assert_eq!(ui.app().status, "", "there is nothing to load");

    // The button moves the panel without a drag.
    ui.click(&move_right(&ui, "main"));
    let changed = ui.app().tree.to_spec();
    assert_ne!(changed, first);
    ui.click(&find(&ui, "save"));
    ui.click(&find(&ui, "reset"));
    assert_eq!(ui.app().tree.to_spec(), first);
    ui.click(&find(&ui, "load"));
    assert_eq!(ui.app().tree.to_spec(), changed);
}

#[test]
fn the_layout_of_the_workspace_stays_after_an_error() {
    let mut ui = start_workspace();
    let first = ui.app().tree.to_spec();
    ui.post([workspace::Msg::Dock(DockAction::Close("nothing".into()))]);
    assert_eq!(ui.app().tree.to_spec(), first);
    assert!(painted(&mut ui).contains("The layout did not change: UnknownPanel"));
}

/// Every button is in the window, or the areas around it scroll far enough to show all of it.
#[test]
fn every_button_of_the_workspace_is_reached_in_a_small_window() {
    for (width, height) in [(960.0, 600.0), (480.0, 400.0), (320.0, 400.0)] {
        for panel in ["main", "lib", "notes"] {
            let workspace = workspace::Workspace::new().expect("the first layout");
            let mut ui = Harness::new(workspace, Size::new(width, height));
            let show = DockAction::Activate(panel.into());
            ui.post([workspace::Msg::Dock(show), workspace::Msg::Save]);
            // The status is in the window, whatever the buttons beside it need.
            let texts = drawn_texts(&mut ui);
            let status = texts.iter().find(|(text, _)| text == "Layout saved");
            let (_, at) = status.expect("the status");
            assert!(at.x < 20.0, "{width}x{height}: the status is at {at:?}");

            let buttons = inside(&ui, &WidgetId::root(), "button");
            assert_eq!(buttons.len(), 7, "{buttons:?}");
            for id in buttons {
                let node = ui.layout().get(&id).expect("a button");
                let all = Rect::new(Point::new(0.0, 0.0), Size::new(width, height));
                let (rect, clip) = (node.rect, node.clip.unwrap_or(all));
                // How far the areas can scroll back, and how far on: across, then down.
                let (mut back, mut on) = ([0.0; 2], [0.0; 2]);
                for area in ui.layout().nodes() {
                    if let Some(scroll) = area.scroll.filter(|_| id.is_descendant_of(&area.id)) {
                        let axis = usize::from(scroll.axis == SplitAxis::Column);
                        back[axis] += scroll.offset;
                        on[axis] += scroll.max_offset - scroll.offset;
                    }
                }
                let sides = |rect: Rect| {
                    let Rect { origin, size } = rect;
                    [(origin.x, size.width), (origin.y, size.height)]
                };
                let window = [width, height];
                for (axis, (at, length)) in sides(rect).into_iter().enumerate() {
                    let (from, seen) = sides(clip)[axis];
                    let to = (from + seen).min(window[axis]);
                    assert!(
                        at + back[axis] >= from && at + length - on[axis] <= to,
                        "{width}x{height}: {id} at {rect:?} is cut off by {clip:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_workspace_shows_the_state_of_the_build_and_keeps_the_notes() {
    let mut ui = start_workspace();
    let shows = |ui: &mut Harness<workspace::Workspace>, badge: &str| {
        drawn_texts(ui).iter().any(|(text, _)| text == badge)
    };
    assert!(shows(&mut ui, "2 errors") && !shows(&mut ui, "done"));
    ui.click(&find(&ui, "again"));
    assert!(shows(&mut ui, "done") && !shows(&mut ui, "2 errors"));

    // The field is gone while another tab is selected.
    let at = tab(&mut ui, "Notes");
    ui.click_at(at);
    ui.click(&find(&ui, "text")).type_text("Buy milk");
    let at = tab(&mut ui, "main.rs");
    ui.click_at(at);
    assert!(!painted(&mut ui).contains("Buy milk"));
    let at = tab(&mut ui, "Notes");
    ui.click_at(at);
    assert!(painted(&mut ui).contains("Buy milk"));
}

fn start_todo(lines: &[&str]) -> Harness<todo::Todo> {
    let mut ui = Harness::new(todo::Todo::default(), Size::new(560.0, 480.0));
    for line in lines {
        ui.post([todo::Msg::Draft((*line).to_owned()), todo::Msg::Add]);
    }
    ui
}

fn texts(ui: &Harness<todo::Todo>) -> Vec<&str> {
    ui.app()
        .tasks
        .iter()
        .map(|task| task.text.as_str())
        .collect()
}

/// The button and Enter add the text of the field, and the tabs show the tasks that they name.
#[test]
fn the_todo_adds_tasks_and_filters_them_with_tabs() {
    let mut ui = start_todo(&[]);
    let (field, add) = (find(&ui, "draft"), find(&ui, "add"));
    ui.click(&field).type_text("Milk");
    ui.click(&add);
    ui.click(&field).type_text("Bread").key(NamedKey::Enter);
    ui.click(&add); // an empty field adds nothing
    assert_eq!(texts(&ui), ["Milk", "Bread"]);
    assert_eq!(ui.app().draft, "");

    let milk = find(&ui, "0");
    ui.click(&milk);
    let shown = |ui: &mut Harness<todo::Todo>| {
        let picture = painted(ui);
        ["Milk", "Bread"].map(|text| picture.contains(text))
    };
    assert_eq!(shown(&mut ui), [true, true]);
    // The arrow keys move between the tabs: Open, then Done.
    let tabs = find(&ui, "tabs");
    ui.click(&tabs);
    ui.post([todo::Msg::Show(todo::Filter::All)]);
    ui.key(NamedKey::ArrowRight);
    assert_eq!(shown(&mut ui), [false, true]);
    ui.key(NamedKey::ArrowRight);
    assert_eq!(shown(&mut ui), [true, false]);
}

/// The list has the height that is left, so a long one scrolls and leaves the buttons in the window.
#[test]
fn the_todo_scrolls_a_long_list() {
    let lines: Vec<_> = (0..100).map(|i| format!("Task {i}")).collect();
    let lines: Vec<_> = lines.iter().map(String::as_str).collect();
    let mut ui = start_todo(&lines);
    let bottom = |ui: &Harness<todo::Todo>, key| {
        let rect = ui.rect_of(&find(ui, key)).expect("a place");
        rect.origin.y + rect.size.height
    };
    assert!(bottom(&ui, "actions") < 480.0);
    assert!(bottom(&ui, "99") > 480.0);
    let list = ui.rect_of(&find(&ui, "list")).expect("a place");
    ui.scroll_at(list.origin, -1000.0);
    assert!(bottom(&ui, "99") <= list.origin.y + list.size.height);
}

/// Escape keeps the tasks, and the red button removes those that are done.
#[test]
fn the_todo_asks_before_it_removes_tasks() {
    let mut ui = start_todo(&["Milk", "Bread"]);
    ui.post([todo::Msg::Toggle(0)]);
    let clear = find(&ui, "clear");
    ui.click(&clear);
    assert!(painted(&mut ui).contains("that are done (1)?"));
    ui.key(NamedKey::Escape);
    assert!(!ui.app().asking);
    assert_eq!(texts(&ui), ["Milk", "Bread"]);

    ui.click(&clear);
    let remove = find(&ui, "remove");
    ui.click(&remove);
    assert!(!ui.app().asking);
    assert_eq!(texts(&ui), ["Bread"]);
}

/// A notice goes away by itself, and a new one starts its time again.
#[test]
fn the_todo_copies_pastes_and_shows_notices_for_a_while() {
    let mut ui = start_todo(&["Milk", "Bread"]);
    let (copy, paste) = (find(&ui, "copy"), find(&ui, "paste"));
    ui.click(&paste);
    assert_eq!(ui.app().notice, "There is no text to paste");
    ui.advance(todo::NOTICE_TIME / 2);
    ui.click(&copy);
    assert_eq!(ui.host().clipboard(), Some("Milk\nBread"));
    ui.advance(todo::NOTICE_TIME / 2);
    assert!(
        painted(&mut ui).contains("Copied"),
        "the old timer ended it"
    );
    ui.advance(todo::NOTICE_TIME / 2);
    assert!(!painted(&mut ui).contains("Copied"));

    ui.put_clipboard("Eggs\n\nTea");
    ui.click(&paste);
    assert_eq!(texts(&ui), ["Milk", "Bread", "Eggs", "Tea"]);
    assert!(painted(&mut ui).contains("New tasks: 2"));
}

#[test]
fn the_todo_changes_its_theme() {
    let mut ui = start_todo(&[]);
    assert!(ui.app().theme() == Theme::light());
    let theme = find(&ui, "theme");
    ui.click(&theme);
    assert!(ui.app().theme() == Theme::dark());
}

fn start_chat() -> Harness<chat::Chat> {
    Harness::new(chat::Chat::new(), Size::new(480.0, 480.0))
}

/// The place of the text of a message, when all of it is in view.
fn seen(ui: &Harness<chat::Chat>, id: u64) -> Option<Rect> {
    let area = ui.rect_of(&find(ui, "chat")).expect("the chat");
    let rect = ui.rect_of(&chat::text_of(id))?;
    let bottom = area.origin.y + area.size.height;
    (rect.origin.y >= area.origin.y && rect.origin.y + rect.size.height <= bottom).then_some(rect)
}

fn newest(ui: &Harness<chat::Chat>) -> u64 {
    ui.app().messages.last().expect("a message").id
}

/// Scrolls back by some messages.
fn scroll_back(ui: &mut Harness<chat::Chat>) {
    let middle = point(ui, &find(ui, "chat"), 0.5, 0.5);
    ui.scroll_at(middle, 20.0);
    assert_eq!(seen(ui, newest(ui)), None, "not scrolled");
}

#[test]
fn the_rows_of_the_chat_are_as_tall_as_their_texts() {
    let ui = start_chat();
    assert_eq!(ui.ui_app().last_error(), None);
    let rows = inside(&ui, &find(&ui, "messages"), "list_entry");
    assert!((2..60).contains(&rows.len()), "{} rows", rows.len());
    let height = |id| ui.rect_of(id).expect("a place").size.height;
    let heights: Vec<_> = rows.iter().map(height).collect();
    let lowest = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let highest = heights.iter().copied().fold(0.0, f32::max);
    assert!(highest > lowest + 20.0, "{heights:?}");
}

#[test]
fn the_chat_follows_its_end_until_the_user_scrolls_back() {
    let mut ui = start_chat();
    let receive = find(&ui, "receive");
    for _ in 0..3 {
        assert!(seen(&ui, newest(&ui)).is_some(), "not at the end");
        assert!(!painted(&mut ui).contains("Latest"));
        ui.click(&receive);
    }

    scroll_back(&mut ui);
    let read = (0..newest(&ui)).find(|id| seen(&ui, *id).is_some());
    let read = read.expect("a message in view");
    let place = seen(&ui, read);
    ui.click(&receive);
    assert_eq!(seen(&ui, read), place, "the text moved away");
    assert_eq!(seen(&ui, newest(&ui)), None);

    ui.click(&find(&ui, "latest"));
    assert!(seen(&ui, newest(&ui)).is_some(), "not at the end again");
    assert!(!painted(&mut ui).contains("Latest"));
    ui.click(&receive);
    assert!(seen(&ui, newest(&ui)).is_some(), "it follows no more");
}

#[test]
fn a_message_that_the_user_sends_is_shown() {
    let mut ui = start_chat();
    scroll_back(&mut ui);
    let before = newest(&ui);
    ui.click(&find(&ui, "draft"))
        .type_text("Hello")
        .key(NamedKey::Enter);
    assert_eq!(newest(&ui), before + 1);
    assert_eq!(ui.app().draft, "");
    assert!(seen(&ui, before + 1).is_some(), "not in view");
    // An empty field sends nothing.
    ui.key(NamedKey::Enter);
    assert_eq!(newest(&ui), before + 1);
}

#[test]
fn a_message_is_copied_with_its_menu() {
    let mut ui = start_chat();
    let id = newest(&ui);
    let text = ui.app().messages.last().expect("a message").text.clone();
    for item in ["all", "copy"] {
        let position = point(&ui, &chat::text_of(id), 0.5, 0.5);
        ui.hover(position);
        for state in [ButtonState::Pressed, ButtonState::Released] {
            ui.send(PlatformEvent::PointerButton {
                button: PointerButton::Secondary,
                state,
                position,
            });
        }
        assert!(ui.app().menu.is_some(), "no menu for {item}");
        ui.click(&find(&ui, item));
        assert!(ui.app().menu.is_none(), "{item} leaves the menu open");
    }
    assert_eq!(ui.host().clipboard(), Some(text.text()));
}

#[test]
fn a_button_of_the_chat_has_a_tooltip() {
    let mut ui = start_chat();
    let button = point(&ui, &find(&ui, "receive"), 0.5, 0.5);
    let tooltip = "The other side writes";
    ui.hover(button);
    assert!(!painted(&mut ui).contains(tooltip), "without waiting");
    ui.advance(Duration::from_secs(1));
    assert!(painted(&mut ui).contains(tooltip), "{}", painted(&mut ui));
}
