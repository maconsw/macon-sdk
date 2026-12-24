//! The examples work: their widgets change the state and the picture. What is in their `main` (title, shortcuts, close)
//! needs the private runner of `Application`, so `src/app/tests.rs` tests it.

use macon::app::{NamedKey, WidgetId};
use macon::prelude::*;
use macon_ui::engine::display_list::Primitive;
use macon_ui::engine::geometry::Color;
use macon_ui::id::Segment;
use macon_ui::testing::{Harness, dump_display_list};

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/counter.rs"]
mod counter;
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

    ui.send(macon::app::PlatformEvent::GpuRestored);
    assert!(
        matches!(ui.app().picture, Picture::Failed(_)),
        "{:?}",
        ui.app().picture
    );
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
