//! The `Ui` contract works for an application that names only SDK items: it is laid out and painted, its
//! messages reach `update`, and `on_message` can use the context. CPU only (the macon-ui test harness).

use std::time::Duration;

use macon::app::{
    ChordParseError, EventFlow, Key, KeyPress, Modifiers, NamedKey, PlatformEvent, Shortcuts,
    TimerId, UiCx,
};
use macon::prelude::*;
use macon::widgets::{Modal, Tab, TabBar, TextArea, TextInput};
use macon_ui::id::WidgetId;
use macon_ui::testing::{Harness, dump_display_list};

#[derive(Clone)]
enum Msg {
    Increment,
    Name(String),
    Notes(String),
    Quit,
}

#[derive(Default)]
struct App {
    count: u32,
    name: String,
    notes: String,
}

impl Ui for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Increment => self.count += 1,
            Msg::Name(name) => self.name = name,
            Msg::Notes(notes) => self.notes = notes,
            Msg::Quit => {}
        }
    }

    fn view(&self) -> Element<Msg> {
        Element::column(vec![
            Element::label(format!("Count: {}", self.count)).text_role(TextRole::Title),
            Element::button("Increment", Msg::Increment)
                .tone(Tone::Primary)
                .with_key("increment"),
            Element::text_input(TextInput::new(self.name.clone(), Msg::Name)).with_key("name"),
            Element::text_area(TextArea::new(self.notes.clone(), Msg::Notes)).with_key("notes"),
            Element::button("Quit", Msg::Quit).with_key("quit"),
        ])
        .padding(Insets::symmetric(16.0, 8.0))
        .gap(8.0)
        .width(Length::Fill(1.0))
    }

    fn theme(&self) -> Theme {
        Theme::dark()
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        if matches!(msg, Msg::Quit) {
            cx.exit();
        }
        self.update(msg);
    }
}

#[test]
fn an_application_written_with_sdk_names_runs() {
    let id = |key: &str| WidgetId::from_keys([key]);
    let mut ui = Harness::new(App::default(), Size::new(400.0, 400.0));

    ui.click(&id("increment")).click(&id("increment"));
    ui.click(&id("name")).type_text("Ada");
    ui.click(&id("notes")).type_text("first line");
    assert_eq!(ui.app().count, 2);
    assert_eq!(ui.app().name, "Ada");
    assert_eq!(ui.app().notes, "first line");

    let painted = dump_display_list(ui.render());
    for text in ["Count: 2", "Ada", "first line"] {
        assert!(painted.contains(text), "`{text}` is not in:\n{painted}");
    }

    assert!(!ui.exited());
    ui.click(&id("quit"));
    assert!(ui.exited());
}

/// Keys, a timer, the close request, tabs and a modal: what an application handles itself.
struct Workspace {
    shortcuts: Shortcuts<Action>,
    tab: &'static str,
    asking: bool,
    timer: Option<TimerId>,
    ticks: u32,
}

#[derive(Clone)]
enum Action {
    Select(&'static str),
    Stay,
}

impl Workspace {
    fn new() -> Result<Self, ChordParseError> {
        let shortcuts = Shortcuts::new().bind("Ctrl+2", Action::Select("log"))?;
        Ok(Self {
            shortcuts,
            tab: "files",
            asking: false,
            timer: None,
            ticks: 0,
        })
    }
}

impl Ui for Workspace {
    type Msg = Action;

    fn update(&mut self, action: Action) {
        match action {
            Action::Select(tab) => self.tab = tab,
            Action::Stay => self.asking = false,
        }
    }

    fn view(&self) -> Element<Action> {
        let tabs = ["files", "log"].map(|tab| Tab::new(tab, tab, Action::Select(tab)));
        let tabs = Element::tab_bar(TabBar::new(tabs.into()).selected(self.tab));
        let mut layers = vec![column([tabs, label(format!("Showing {}", self.tab))])];
        if self.asking {
            let question = Modal::new(label("Leave?")).on_dismiss(Action::Stay);
            layers.push(Element::modal(question));
        }
        stack(layers)
    }

    fn on_key(&mut self, press: &KeyPress, cx: &mut UiCx<'_>) -> EventFlow {
        if press.key == Key::Named(NamedKey::F5) && press.modifiers == Modifiers::default() {
            self.timer = cx.set_timer_after(Duration::from_millis(10)).ok();
            return EventFlow::Handled;
        }
        match self.shortcuts.lookup(&press.key, press.modifiers) {
            Some(action) => {
                self.update(action);
                EventFlow::Handled
            }
            None => EventFlow::Continue,
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        match event {
            PlatformEvent::Timer(id) if Some(*id) == self.timer => self.ticks += 1,
            PlatformEvent::CloseRequested if !self.asking => {
                self.asking = true;
                cx.request_redraw();
                return EventFlow::Handled;
            }
            _ => {}
        }
        EventFlow::Continue
    }
}

#[test]
fn an_application_handles_keys_and_events_with_sdk_names() {
    let workspace = Workspace::new().expect("a valid chord");
    let mut ui = Harness::new(workspace, Size::new(400.0, 400.0));

    ui.press("Ctrl+2");
    assert_eq!(ui.app().tab, "log");

    ui.key(NamedKey::F5);
    ui.advance(Duration::from_millis(20));
    assert_eq!(ui.app().ticks, 1);

    ui.send(PlatformEvent::CloseRequested);
    assert!(!ui.exited());
    assert!(dump_display_list(ui.render()).contains("Leave?"));
    ui.key(NamedKey::Escape);
    assert!(!ui.app().asking, "the modal was not dismissed");
}
