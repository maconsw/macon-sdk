//! An application that names only SDK items builds the context menu of a rich text: a right click opens it, and its
//! items copy the selection. CPU only (the macon-ui test harness).

use macon::app::{ButtonState, NamedKey, PlatformEvent, PointerButton, UiCx, WidgetId};
use macon::drawing::Point;
use macon::prelude::*;
use macon::testing::{Harness, dump_display_list};
use macon::widgets::{Anchor, Menu, MenuItem, RichText, TextRun};

#[derive(Clone)]
enum Msg {
    OpenMenu(Point),
    CloseMenu,
    Copy,
    SelectAll,
}

#[derive(Default)]
struct App {
    menu: Option<Point>,
    copied: Option<String>,
}

fn reply() -> WidgetId {
    WidgetId::from_keys(["reply"])
}

impl Ui for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::OpenMenu(at) => self.menu = Some(at),
            Msg::CloseMenu | Msg::Copy | Msg::SelectAll => self.menu = None,
        }
    }

    fn view(&self) -> Element<Msg> {
        let text = RichText::new([TextRun::new("cargo "), TextRun::new("test").bold()]);
        let mut layers = vec![
            Element::rich_text(text)
                .on_context_menu(Msg::OpenMenu)
                .with_key("reply"),
        ];
        if let Some(at) = self.menu {
            let menu = Menu::new(Anchor::Point(at), Msg::CloseMenu)
                .item(MenuItem::new("copy", "Copy", Msg::Copy))
                .separator()
                .item(MenuItem::new("all", "Select all", Msg::SelectAll));
            layers.push(Element::menu(menu));
        }
        stack(layers)
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Copy => {
                self.copied = cx.selected_text(&reply());
                if let Some(text) = &self.copied {
                    cx.set_clipboard_text(text).expect("the fake clipboard");
                }
            }
            Msg::SelectAll => {
                cx.select_all_text(&reply());
            }
            Msg::OpenMenu(_) | Msg::CloseMenu => {}
        }
        self.update(msg);
    }
}

fn right_click(ui: &mut Harness<App>) {
    let rect = ui.rect_of(&reply()).expect("the reply");
    let position = Point::new(rect.origin.x + 2.0, rect.origin.y + 2.0);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        ui.send(PlatformEvent::PointerButton {
            button: PointerButton::Secondary,
            state,
            position,
        });
    }
}

#[test]
fn a_right_click_opens_a_menu_that_copies_the_selection() {
    let mut ui = Harness::new(App::default(), Size::new(400.0, 300.0));

    right_click(&mut ui);
    assert!(ui.app().menu.is_some(), "the menu was not asked for");
    let painted = dump_display_list(ui.render());
    for label in ["Copy", "Select all"] {
        assert!(painted.contains(label), "`{label}` is not in:\n{painted}");
    }

    // The second item selects the text; the menu opens on the first one.
    ui.key(NamedKey::ArrowDown)
        .key(NamedKey::ArrowDown)
        .key(NamedKey::Enter);
    assert!(ui.app().menu.is_none());

    right_click(&mut ui);
    ui.key(NamedKey::Enter);
    assert_eq!(ui.app().copied.as_deref(), Some("cargo test"));
}

#[test]
fn escape_dismisses_the_menu() {
    let mut ui = Harness::new(App::default(), Size::new(400.0, 300.0));

    right_click(&mut ui);
    ui.key(NamedKey::Escape);
    assert!(ui.app().menu.is_none());
}
