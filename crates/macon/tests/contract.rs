//! The `Ui` contract works for an application that names only SDK items: it is laid out and painted, its
//! messages reach `update`, and `on_message` can use the context. CPU only (the macon-ui test harness).

use macon::app::UiCx;
use macon::prelude::*;
use macon::widgets::{TextArea, TextInput};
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
