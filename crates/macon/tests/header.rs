//! The example `header`: what the user does in the title bar becomes the right commands for the window. The host of the
//! test records them, so no window opens; what the system makes of a command is not tested here. The window itself and
//! `on_close` belong to `Application`: `src/app/tests.rs` tests them with this example.

use std::time::Duration;

use macon::app::{ButtonState, PlatformEvent, PointerButton, WidgetId, WindowCommand};
use macon::prelude::Size;
use macon_ui::app::{UiApp, UiHost};
use macon_ui::engine::Error;
use macon_ui::engine::display_list::{ClipShape, DisplayList, Primitive};
use macon_ui::engine::geometry::{Point, Rect};
use macon_ui::engine::input::CursorIcon;
use macon_ui::engine::platform::RedrawMode;
use macon_ui::engine::scheduler::{Proxy, TimerId};
use macon_ui::engine::text::TextStyle;
use macon_ui::testing::FakeHost;

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/header.rs"]
mod header;

/// The size of the window that the example opens.
const WINDOW: Size = Size::new(640.0, 400.0);
/// A place in the empty part of the title bar.
const BAR: Point = Point { x: 200.0, y: 20.0 };

/// The `FakeHost` of macon-ui ignores window commands; this one keeps them.
#[derive(Default)]
struct WindowHost {
    inner: FakeHost,
    commands: Vec<WindowCommand>,
}

impl UiHost for WindowHost {
    fn measure_text(&mut self, text: &str, style: &TextStyle) -> Size {
        self.inner.measure_text(text, style)
    }
    fn request_redraw(&mut self) {
        self.inner.request_redraw();
    }
    fn request_redraw_after(&mut self, delay: Duration) -> Result<TimerId, Error> {
        self.inner.request_redraw_after(delay)
    }
    fn set_timer_after(&mut self, delay: Duration) -> Result<TimerId, Error> {
        self.inner.set_timer_after(delay)
    }
    fn cancel_timer(&mut self, id: TimerId) -> bool {
        self.inner.cancel_timer(id)
    }
    fn set_redraw_mode(&mut self, mode: RedrawMode) {
        self.inner.set_redraw_mode(mode);
    }
    fn draw(&mut self, list: DisplayList) {
        self.inner.draw(list);
    }
    fn set_cursor(&mut self, icon: CursorIcon) {
        self.inner.set_cursor(icon);
    }
    fn set_ime_cursor_area(&mut self, area: Rect) -> Result<(), Error> {
        self.inner.set_ime_cursor_area(area)
    }
    fn proxy(&self) -> Option<Proxy> {
        None
    }
    fn exit(&mut self) {
        self.inner.exit();
    }
    fn window_command(&mut self, command: WindowCommand) {
        self.commands.push(command);
    }
}

struct Window {
    ui: UiApp<header::Header>,
    host: WindowHost,
}

impl Window {
    fn open() -> Self {
        let mut window = Self {
            ui: UiApp::new(header::Header::default()),
            host: WindowHost::default(),
        };
        window.send(PlatformEvent::Resized {
            size: WINDOW,
            scale_factor: 1.0,
        });
        window
    }

    /// Delivers an event and draws a frame, unless the application is gone.
    fn send(&mut self, event: PlatformEvent) {
        self.ui.handle(event, &mut self.host);
        if !self.exited() {
            self.ui
                .handle(PlatformEvent::RedrawRequested, &mut self.host);
        }
        let error = self.ui.last_error();
        assert!(error.is_none(), "{error:?}");
    }

    fn move_to(&mut self, x: f32, y: f32) {
        let position = Point::new(x, y);
        self.send(PlatformEvent::PointerMoved { position });
    }

    fn button(&mut self, button: PointerButton, state: ButtonState, position: Point) {
        self.send(PlatformEvent::PointerButton {
            button,
            state,
            position,
        });
    }

    fn click_at(&mut self, at: Point) {
        self.move_to(at.x, at.y);
        self.button(PointerButton::Primary, ButtonState::Pressed, at);
        self.button(PointerButton::Primary, ButtonState::Released, at);
    }

    fn click(&mut self, path: &[&str]) {
        let id = WidgetId::from_keys(path.iter().copied());
        let node = self.ui.layout().get(&id);
        let rect = node.unwrap_or_else(|| panic!("no widget {path:?}")).rect;
        self.click_at(Point::new(
            rect.origin.x + rect.size.width / 2.0,
            rect.origin.y + rect.size.height / 2.0,
        ));
    }

    /// The commands since the last call.
    fn commands(&mut self) -> Vec<WindowCommand> {
        std::mem::take(&mut self.host.commands)
    }

    fn exited(&self) -> bool {
        self.host.inner.exited()
    }
}

#[test]
fn a_drag_of_the_title_bar_moves_the_window_once_for_each_press() {
    let mut window = Window::open();
    window.move_to(BAR.x, BAR.y);
    window.move_to(BAR.x + 30.0, BAR.y);
    assert_eq!(window.commands(), [], "no button is held");

    window.button(PointerButton::Primary, ButtonState::Pressed, BAR);
    window.move_to(BAR.x + 2.0, BAR.y);
    assert_eq!(window.commands(), [], "not far enough");
    window.move_to(BAR.x + 10.0, BAR.y);
    window.move_to(BAR.x + 20.0, BAR.y);
    assert_eq!(window.commands(), [WindowCommand::Drag]);

    // The engine releases the button when the drag starts. The next click is not the second half of a double click.
    window.button(PointerButton::Primary, ButtonState::Released, BAR);
    window.click_at(BAR);
    assert_eq!(window.commands(), []);
}

#[test]
fn a_drag_of_the_content_does_not_move_the_window() {
    let mut window = Window::open();
    let content = Point::new(300.0, 300.0);
    window.move_to(content.x, content.y);
    window.button(PointerButton::Primary, ButtonState::Pressed, content);
    window.move_to(content.x + 50.0, content.y);
    assert_eq!(window.commands(), []);
}

#[test]
fn a_double_click_maximizes_and_a_right_click_opens_the_menu() {
    let mut window = Window::open();
    window.click_at(BAR);
    assert_eq!(window.commands(), []);
    window.click_at(BAR);
    assert_eq!(window.commands(), [WindowCommand::ToggleMaximize]);

    window.button(PointerButton::Secondary, ButtonState::Pressed, BAR);
    assert_eq!(window.commands(), [], "the menu would take the release");
    window.button(PointerButton::Secondary, ButtonState::Released, BAR);
    assert_eq!(window.commands(), [WindowCommand::show_menu(BAR)]);
}

#[test]
fn the_buttons_minimize_and_maximize() {
    let mut window = Window::open();
    window.click(&["title-bar", "buttons", "minimize"]);
    assert_eq!(window.commands(), [WindowCommand::Minimize]);
    window.click(&["title-bar", "buttons", "maximize"]);
    assert_eq!(window.commands(), [WindowCommand::ToggleMaximize]);

    assert!(!window.ui.app().maximized);
    window.send(PlatformEvent::MaximizedChanged(true));
    assert!(window.ui.app().maximized);
}

#[test]
fn the_close_button_asks_about_changes() {
    let close = ["title-bar", "buttons", "close"];
    let mut window = Window::open();
    window.click(&close);
    assert!(window.exited(), "nothing to lose, but the window is open");

    let mut window = Window::open();
    window.click(&["content", "edit"]);
    assert!(window.ui.app().unsaved);
    window.click(&close);
    assert!(window.ui.app().asking && !window.exited());
    window.click(&["content", "keep"]);
    assert!(!window.ui.app().asking && !window.exited());
    window.click(&close);
    assert!(window.ui.app().asking && !window.exited());
    window.click(&["content", "discard"]);
    assert!(window.exited(), "the changes were not discarded");
}

/// This window has no `Application` around the state, so nobody sends the message of `on_close`. A state that answered the
/// request itself would have a second way to close, beside the message of the button.
#[test]
fn the_state_leaves_the_close_request_of_the_system_to_on_close() {
    let mut window = Window::open();
    window.click(&["content", "edit"]);
    window.send(PlatformEvent::CloseRequested);
    assert!(!window.ui.app().asking, "the state answered the request");
    assert!(window.exited());
}

#[test]
fn the_buttons_stay_inside_a_narrow_window() {
    let mut window = Window::open();
    // "Maximize" is wider than "Restore", so the window is not maximized.
    window.send(PlatformEvent::Resized {
        size: Size::new(200.0, 120.0),
        scale_factor: 1.0,
    });
    for key in ["minimize", "maximize", "close"] {
        let id = WidgetId::from_keys(["title-bar", "buttons", key]);
        let rect = window.ui.layout().get(&id).expect(key).rect;
        let right = rect.origin.x + rect.size.width;
        assert!(
            rect.origin.x >= 0.0 && right <= 200.0,
            "{key} reaches from {} to {right}",
            rect.origin.x
        );
    }
}

/// The horizontal parts of the title that reach the screen, cut by every clip around the text: the left edge, the right
/// edge and the width of the whole text.
fn title_spans(
    list: &DisplayList,
    clip: (f32, f32),
    host: &mut FakeHost,
    spans: &mut Vec<(f32, f32, f32)>,
) {
    for primitive in list.iter_flat() {
        match primitive {
            Primitive::Text(text) if text.text == "Header" => {
                let width = host.measure_text(&text.text, &text.style).width;
                let span = (
                    text.origin.x.max(clip.0),
                    (text.origin.x + width).min(clip.1),
                );
                if span.0 < span.1 {
                    spans.push((span.0, span.1, width));
                }
            }
            Primitive::Clip(group) => {
                let rect = match group.shape() {
                    ClipShape::Rect(rect) => *rect,
                    other => panic!("unexpected clip {other:?}"),
                };
                let inner = (
                    clip.0.max(rect.origin.x),
                    clip.1.min(rect.origin.x + rect.size.width),
                );
                title_spans(group.content(), inner, host, spans);
            }
            _ => {}
        }
    }
}

#[test]
fn the_title_ends_before_the_buttons_in_a_narrow_window() {
    // 200 is the width of the report; the others leave a part of the title and all of it.
    for width in [200.0, 280.0, 640.0] {
        let mut window = Window::open();
        window.send(PlatformEvent::Resized {
            size: Size::new(width, 120.0),
            scale_factor: 1.0,
        });
        let id = WidgetId::from_keys(["title-bar", "buttons", "minimize"]);
        let minimize = window.ui.layout().get(&id).expect("minimize").rect.origin.x;
        let list = window.host.inner.take_draw().expect("a frame");
        let mut spans = Vec::new();
        let all = (0.0, width);
        title_spans(&list, all, &mut window.host.inner, &mut spans);
        for &(_, right, _) in &spans {
            assert!(
                right <= minimize,
                "width {width}: the title reaches {right}, Minimize starts at {minimize}"
            );
        }
        if width == 640.0 {
            assert_eq!(spans.len(), 1, "the title is shown");
            let (left, right, whole) = spans[0];
            assert_eq!(right - left, whole, "and is not cut");
        }
    }
}
