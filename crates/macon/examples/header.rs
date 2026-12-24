//! A window with a title bar that the application draws: drag it to move the window, double-click it to maximize, and
//! right-click it for the menu of the system.
//!
//! Run: `cargo run -p macon-sdk --example header`.

use macon::app::{
    ButtonState, EventFlow, PlatformEvent, PointerButton, UiCx, WindowCommand, WindowFrame,
};
use macon::prelude::*;
use macon::widgets::{Canvas, CanvasEvent};

/// The height of the title bar.
const BAR: f32 = 44.0;
/// How far the pointer moves with the button held before the window follows. A drag that starts at the press would make
/// a double click impossible.
const DRAG_DISTANCE: f32 = 4.0;

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// Something happened in the empty part of the title bar.
    Bar(CanvasEvent),
    /// The button that minimizes the window.
    Minimize,
    /// The button that maximizes the window, or restores it.
    Maximize,
    /// The button that closes the window.
    Close,
    /// Change the document.
    Edit,
    /// Do not close the window.
    Keep,
    /// Close the window and lose the changes.
    Discard,
}

/// The state of the application.
#[derive(Default)]
pub struct Header {
    /// The window is maximized.
    pub maximized: bool,
    /// The document has changes that are not saved.
    pub unsaved: bool,
    /// The question about the changes is shown.
    pub asking: bool,
    /// Where the primary button went down in the title bar, until the window follows the pointer.
    press: Option<(f32, f32)>,
    /// The last press moved the window, so the next one is not the second half of a double click.
    dragged: bool,
    /// The secondary button went down in the title bar.
    menu: bool,
}

impl Ui for Header {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Edit => self.unsaved = true,
            Msg::Keep => self.asking = false,
            // These need the window, see `on_message`.
            Msg::Bar(_) | Msg::Minimize | Msg::Maximize | Msg::Close | Msg::Discard => {}
        }
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Bar(event) => self.bar_event(&event, cx),
            Msg::Minimize => cx.window_command(WindowCommand::Minimize),
            Msg::Maximize => cx.window_command(WindowCommand::ToggleMaximize),
            // `cx.exit()` alone would skip the question, because it does not send `CloseRequested`.
            Msg::Close => {
                if self.close() == EventFlow::Continue {
                    cx.exit();
                }
            }
            Msg::Discard => cx.exit(),
            msg => self.update(msg),
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        match event {
            // The user can also maximize the window without the button, for example with the keyboard.
            PlatformEvent::MaximizedChanged(maximized) => {
                self.maximized = *maximized;
                cx.request_redraw();
                EventFlow::Continue
            }
            PlatformEvent::CloseRequested => {
                cx.request_redraw();
                self.close()
            }
            _ => EventFlow::Continue,
        }
    }

    fn view(&self) -> Element<Msg> {
        // Not a `Modal`: it would cover the title bar, and the window could not be moved while the question is shown.
        let content = if self.asking {
            column([
                label("Discard the changes?"),
                button("Keep editing", Msg::Keep).primary().with_key("keep"),
                button("Discard", Msg::Discard).danger().with_key("discard"),
            ])
        } else {
            column([
                label(if self.unsaved {
                    "Unsaved changes"
                } else {
                    "No unsaved changes"
                }),
                button("Edit", Msg::Edit).with_key("edit"),
            ])
        };
        column([
            self.title_bar().with_key("title-bar"),
            content
                .fill()
                .padding(Insets::all(16.0))
                .gap(8.0)
                .with_key("content"),
        ])
        .fill()
    }
}

impl Header {
    fn title_bar(&self) -> Element<Msg> {
        let (pressed, menu) = (self.press.is_some(), self.menu);
        // The canvas draws nothing. It lies over the title and receives the mouse.
        let drag_area = Canvas::new(|_| Default::default())
            .on_event(move |event| match event {
                CanvasEvent::PointerButton { .. } | CanvasEvent::CaptureLost => {
                    Some(Msg::Bar(event))
                }
                // Without a button held these change nothing, and a message would build the view again.
                CanvasEvent::PointerMoved { .. } if pressed => Some(Msg::Bar(event)),
                CanvasEvent::PointerLeft if menu => Some(Msg::Bar(event)),
                _ => None,
            })
            .focusable(false);
        // A label does not cut its own text, a `ScrollView` cuts its content: in a narrow window the title ends where the
        // buttons begin. The content is as high as the bar, so there is nothing to scroll.
        let title = Element::scroll_view(vec![
            row([label("Header")])
                .fill_width()
                .height(Length::Fixed(BAR))
                .padding_xy(12.0, 0.0)
                .align_center(),
        ])
        .fill();
        // The margin keeps the buttons out of the edge of the window, where the mouse changes its size.
        // A button does not shrink, and with the padding of the theme the three are wider than a window of 200 dp.
        let window_button =
            |text: &'static str, msg| button(text, msg).ghost().padding_xy(4.0, 4.0);
        let buttons = row([
            window_button("Minimize", Msg::Minimize).with_key("minimize"),
            window_button(
                if self.maximized {
                    "Restore"
                } else {
                    "Maximize"
                },
                Msg::Maximize,
            )
            .with_key("maximize"),
            window_button("Close", Msg::Close).with_key("close"),
        ])
        .padding(Insets::all(4.0))
        .gap(4.0)
        .align_center();
        row([
            stack([title, Element::canvas(drag_area)]).fill(),
            buttons.with_key("buttons"),
        ])
        .fill_width()
        .height(Length::Fixed(BAR))
    }

    fn bar_event(&mut self, event: &CanvasEvent, cx: &mut UiCx<'_>) {
        match event {
            CanvasEvent::PointerButton {
                button: PointerButton::Primary,
                state: ButtonState::Pressed,
                position,
                click_count,
                ..
            } => {
                let after_drag = std::mem::take(&mut self.dragged);
                if *click_count == 2 && !after_drag {
                    self.press = None;
                    cx.window_command(WindowCommand::ToggleMaximize);
                } else {
                    self.press = Some((position.x, position.y));
                }
            }
            CanvasEvent::PointerMoved { position, .. } => {
                let far = self.press.is_some_and(|(x, y)| {
                    (position.x - x).abs() > DRAG_DISTANCE || (position.y - y).abs() > DRAG_DISTANCE
                });
                if far {
                    self.press = None;
                    self.dragged = true;
                    cx.window_command(WindowCommand::Drag);
                }
            }
            CanvasEvent::PointerButton {
                button: PointerButton::Secondary,
                state,
                position,
                ..
            } => {
                self.press = None;
                let pressed = *state == ButtonState::Pressed;
                // At the release, because the menu takes the mouse. The canvas starts in the corner of the window, so its
                // positions are those of the window.
                if std::mem::replace(&mut self.menu, pressed) && !pressed {
                    cx.window_command(WindowCommand::show_menu(*position));
                }
            }
            CanvasEvent::PointerLeft => self.menu = false,
            // The button was released, or the window lost the focus.
            _ => self.press = None,
        }
    }

    /// Answers every request to close the window: from the button in the title bar, and from the system.
    fn close(&mut self) -> EventFlow {
        if self.unsaved {
            self.asking = true;
            EventFlow::Handled
        } else {
            EventFlow::Continue
        }
    }
}

/// The window, without a title bar of the system. The text is for the task bar.
pub fn window() -> WindowConfig {
    WindowConfig::new("Header", Size::new(640.0, 400.0)).with_frame(WindowFrame::Custom)
}

fn main() -> Result<(), macon::Error> {
    run(window(), Header::default())
}
