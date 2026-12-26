//! [`Application`], and the two private types behind it: [`Shell`] on the side of `Ui`, [`Runner`] on the side of the
//! engine.

use std::io::{self, Write};

use macon_ui::app::{UiApp, UiCx, UiError, UiHost};
use macon_ui::components::Element;
use macon_ui::engine::geometry::Size;
use macon_ui::engine::graphics::image::DecodedImage;
use macon_ui::engine::graphics::msaa::Msaa;
use macon_ui::engine::input::Key;
use macon_ui::engine::platform::{self, Context, PlatformEvent, WindowConfig, WindowFrame};
use macon_ui::engine::{self, FrameOutcome};
use macon_ui::layouts::LayoutError;
use macon_ui::runtime::{EventFlow, KeyPress, Ui};
use macon_ui::shortcuts::{ChordKey, KeyChord, Shortcuts};
use macon_ui::themes::Theme;

use super::Error;

/// The size of a window when [`Application::size`] is not called.
const DEFAULT_SIZE: Size = Size::new(800.0, 600.0);

type Title<A> = Box<dyn Fn(&A) -> String>;
type Report = Box<dyn FnMut(&Error)>;

/// An application and its window: a state that implements [`Ui`], and what surrounds it.
///
/// ```no_run
/// use macon::prelude::*;
///
/// struct Editor {
///     file: String,
///     saved: bool,
/// }
///
/// #[derive(Clone)]
/// enum Msg {
///     Save,
/// }
///
/// impl Ui for Editor {
///     type Msg = Msg;
///
///     fn update(&mut self, msg: Msg) {
///         match msg {
///             Msg::Save => self.saved = true,
///         }
///     }
///
///     fn view(&self) -> Element<Msg> {
///         column([label(&self.file), button("Save", Msg::Save)])
///     }
/// }
///
/// fn main() -> Result<(), macon::Error> {
///     let editor = Editor { file: "notes.txt".into(), saved: false };
///     Application::new("Editor", editor)
///         .size(480.0, 320.0)
///         .title(|editor| format!("{}{}", editor.file, if editor.saved { "" } else { " *" }))
///         .shortcut("Ctrl+S", Msg::Save)
///         .run()
/// }
/// ```
///
/// It adds nothing to the contract of [`Ui`]: every method of the state runs as it does with [`run`](super::run).
/// The difference without any option is that failures are reported, see [`on_error`](Self::on_error).
///
/// When an option is set twice, the last call wins. [`shortcut`](Self::shortcut) is not such an option: each call adds
/// one.
#[must_use = "an application does nothing until `run` is called"]
pub struct Application<A: Ui> {
    window: WindowConfig,
    state: A,
    title: Option<Title<A>>,
    report: Report,
    /// The first mistake in a shortcut or in the chord of `focus_escape`, once there is one.
    shortcuts: Result<Shortcuts<A::Msg>, Error>,
    focus_escape: Option<KeyChord>,
    start: Option<A::Msg>,
    close: Option<A::Msg>,
}

impl<A: Ui> Application<A>
where
    A::Msg: Clone + 'static,
{
    /// An application with the given state, in a window with the given title and of 800 by 600.
    pub fn new(title: impl Into<String>, state: A) -> Self {
        Self {
            window: WindowConfig::new(title, DEFAULT_SIZE),
            state,
            title: None,
            report: Box::new(report_on_standard_error),
            shortcuts: Ok(Shortcuts::new()),
            focus_escape: None,
            start: None,
            close: None,
        }
    }

    /// The size of the content of the window when it opens, in logical pixels.
    ///
    /// Unlike [`min_size`](Self::min_size), it is not checked: with a side that is negative or not a finite number the window
    /// can open with a size of 0, and [`run`](Self::run) returns no error for it. So check a size that comes from a file.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.window.size = Size::new(width, height);
        self
    }

    /// **Experimental.** The smallest size of the content of the window that the user can drag to, in logical pixels.
    /// There is none by default.
    ///
    /// A side of 0 has no limit. A window whose [`size`](Self::size) is smaller opens at the minimum. A side that is
    /// negative or not a finite number is an error of [`run`](Self::run).
    ///
    /// This limits the user, it is no promise: the view can still get less room, for example from a tiling window manager
    /// on Linux.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.window.min_size = Some(Size::new(width, height));
        self
    }

    /// **Experimental.** Whether the user can change the size of the window, which is the default.
    ///
    /// With `false` the window cannot be maximized either: its button is off, and
    /// [`WindowCommand::Maximize`](super::WindowCommand::Maximize) does nothing. The size can still change when the window
    /// moves to a screen with another scale. On Linux, the window manager Xfwm4 lets the user change the size of a window
    /// with the title bar of the system anyway.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.window.resizable = resizable;
        self
    }

    /// **Experimental.** The icon of the window. Without it the system chooses one.
    ///
    /// The picture has to be a square of 16 to 256 pixels; another one is an error of [`run`](Self::run). The system
    /// scales it for every place, so a large one is sharper. [`decode_png`](super::decode_png) reads it from a PNG file:
    ///
    /// ```no_run
    /// use macon::app::{DecodeLimits, decode_png};
    /// use macon::prelude::*;
    ///
    /// # struct Editor;
    /// # impl Ui for Editor {
    /// #     type Msg = ();
    /// #     fn update(&mut self, (): ()) {}
    /// #     fn view(&self) -> Element<()> { label("") }
    /// # }
    /// fn open(png: &[u8]) -> Result<(), macon::Error> {
    ///     let icon = decode_png(png, &DecodeLimits::default()).map_err(macon::Error::Platform)?;
    ///     Application::new("Editor", Editor).icon(icon).run()
    /// }
    /// ```
    ///
    /// Windows shows it in the title bar, the task bar and Alt+Tab, and Linux with X11 where the window manager does.
    /// macOS takes the icon from the application bundle and Wayland from the `.desktop` file, so it does nothing there.
    pub fn icon(mut self, icon: DecodedImage) -> Self {
        self.window.icon = Some(icon);
        self
    }

    /// **Experimental.** How many samples the window takes for each pixel. The default is [`Msaa::Off`], which is one, and
    /// the edges of paths in a [`Canvas`](crate::widgets::Canvas) are jagged.
    ///
    /// Give it [`Msaa::Auto`] when the view draws paths: a frame with a path takes four samples, and a frame without one is
    /// drawn as before. [`Msaa::X4`] takes four in every frame. Rectangles, text and shadows are smooth without it and gain
    /// nothing.
    ///
    /// ```no_run
    /// use macon::app::Msaa;
    /// use macon::prelude::*;
    ///
    /// # struct Chart;
    /// # impl Ui for Chart {
    /// #     type Msg = ();
    /// #     fn update(&mut self, (): ()) {}
    /// #     fn view(&self) -> Element<()> { label("") }
    /// # }
    /// fn main() -> Result<(), macon::Error> {
    ///     Application::new("Rain", Chart).msaa(Msaa::Auto).run()
    /// }
    /// ```
    ///
    /// **It costs memory of the GPU**: the width times the height of the window in physical pixels, times four samples,
    /// times the bytes of a pixel. With the usual 4 bytes that is 31.6 MiB at 1920 x 1080 and 56.3 MiB at 2560 x 1440, and
    /// twice as much on a screen whose format has 8 bytes. One small path costs as much as many, because the samples are
    /// those of the whole window. With `Auto`, a frame without a path asks for none of it.
    ///
    /// The memory counts towards the resource budget of the engine. A frame that has no room for it is drawn with one
    /// sample, so its paths are jagged, and nothing is reported. A GPU that cannot take four samples is an error of
    /// [`run`](Self::run), [`EngineError::Unsupported`](super::EngineError::Unsupported) in [`Error::Platform`]: there is
    /// no silent way back to `Off`.
    pub fn msaa(mut self, msaa: Msaa) -> Self {
        self.window.msaa = msaa;
        self
    }

    /// Who draws the title bar and the border of the window: the system, which is the default, or the application.
    ///
    /// With [`WindowFrame::Custom`](super::WindowFrame::Custom) the view draws the title bar, and
    /// [`UiCx::window_command`](super::UiCx::window_command) moves, minimizes and maximizes the window. Everything else
    /// stays: shortcuts, messages, reports, and the [`title`](Self::title), which the system still shows outside the
    /// window, for example in the task bar.
    ///
    /// Give the message of your close button to [`on_close`](Self::on_close) too:
    ///
    /// ```no_run
    /// use macon::app::{UiCx, WindowFrame};
    /// use macon::prelude::*;
    ///
    /// #[derive(Default)]
    /// struct Editor {
    ///     unsaved: bool,
    ///     asking: bool,
    /// }
    ///
    /// #[derive(Clone)]
    /// enum Msg {
    ///     Close,
    /// }
    ///
    /// impl Ui for Editor {
    ///     type Msg = Msg;
    ///
    ///     fn update(&mut self, _: Msg) {}
    ///
    ///     fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
    ///         match msg {
    ///             Msg::Close if self.unsaved => self.asking = true,
    ///             Msg::Close => cx.exit(),
    ///         }
    ///     }
    ///
    ///     fn view(&self) -> Element<Msg> {
    ///         let title = if self.asking { "Close without saving?" } else { "Editor" };
    ///         row([label(title), button("Close", Msg::Close)])
    ///     }
    /// }
    ///
    /// fn main() -> Result<(), macon::Error> {
    ///     Application::new("Editor", Editor::default())
    ///         .frame(WindowFrame::Custom)
    ///         .on_close(Msg::Close)
    ///         .run()
    /// }
    /// ```
    ///
    /// The system still asks to close such a window, for example with Alt+F4. The button does not go that way, and
    /// [`UiCx::exit`](super::UiCx::exit) closes the window without a request, so only the shared message asks about
    /// unsaved work both times. The example `header` shows a complete title bar.
    ///
    /// On macOS the system keeps its three buttons, over the top left corner of the view: leave room for them and draw none
    /// of your own there. This was not checked on a Mac.
    pub fn frame(mut self, frame: WindowFrame) -> Self {
        self.window.frame = frame;
        self
    }

    /// Computes the title of the window from the state.
    ///
    /// The window opens with the title given to [`new`](Self::new). Then `title` is called after each [`view`](Ui::view),
    /// and the window changes when the text did.
    ///
    /// A window that is minimized or covered builds no view. So `title` is also called after each event that
    /// [`Ui::on_platform_event`] receives and that is no input of the user: a wake-up from a thread, a timer, a request to
    /// close and so on. The number of unread messages in the task bar stays right that way, without a call of
    /// [`UiCx::request_redraw`](super::UiCx::request_redraw). After the mouse, the keyboard or an input method, the title
    /// waits for the next view.
    pub fn title(mut self, title: impl Fn(&A) -> String + 'static) -> Self {
        self.title = Some(Box::new(title));
        self
    }

    /// Sends `msg` when the user presses `chord`.
    ///
    /// A chord is a key behind its modifiers, such as `"Ctrl+S"`, `"Ctrl+Shift+F"`, `"Alt+Enter"` or `"F2"`.
    /// The key is one character or has a name: `Enter`, `Escape`, `Space`, `ArrowUp`, `PageDown`, `F1` to `F12` and so
    /// on. The modifiers are `Ctrl`, `Shift`, `Alt` and `Logo`, which is the Windows or the Command key. Upper and lower
    /// case are the same, in the chord and on the keyboard. The rules of the text are those of
    /// [`KeyChord::parse`](super::KeyChord::parse).
    ///
    /// - The modifiers have to match exactly: `Ctrl+S` is not pressed while Shift is held too.
    /// - A chord that is held down sends one message.
    /// - [`Ui::on_key`] of the application comes first. What it handles is no shortcut.
    /// - The focus does not matter. In a text field the shortcut works and types nothing, so a chord that the field
    ///   uses is lost to it: `Ctrl+A`, a key of undo and redo (`Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`), or a key of the
    ///   clipboard (`Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+Insert`, `Shift+Delete`, `Shift+Insert`). While a
    ///   [`Modal`](crate::widgets::Modal) is open shortcuts work too, and the modal does not see a bound `Escape`.
    /// - The message goes to [`Ui::on_message`], like the one of a button.
    ///
    /// A character without Ctrl, Alt or the logo key, such as `"N"` or `"Shift+N"`, is rejected, because nobody could
    /// type it any more. Keys with a name are accepted alone, also those that a text field uses: with `"Space"` bound,
    /// text fields get no spaces.
    ///
    /// Two limits come from the platform. Some systems report AltGr as Ctrl and Alt, so `"Ctrl+Alt+E"` can take a
    /// character from layouts that type it with AltGr. And a digit or a sign with Shift, such as `"Ctrl+Shift+1"`, may
    /// never match, because the system can report `!`.
    ///
    /// A chord that cannot be read, that is bound already or that is a plain character is an error of
    /// [`run`](Self::run), which returns the first one.
    pub fn shortcut(mut self, chord: impl Into<String>, msg: A::Msg) -> Self {
        self.shortcuts = self
            .shortcuts
            .and_then(|shortcuts| bind(shortcuts, chord.into(), msg));
        self
    }

    /// **Experimental.** The chord that takes the focus out of a widget, also out of one that keeps Tab for itself with a
    /// [`KeyCapture`](crate::widgets::KeyCapture). The default is `Ctrl+Shift+F6`.
    ///
    /// Change it when a widget needs that chord, for example a terminal that passes it to the program inside. The old chord
    /// then goes to the widget like any other key. Tell the users the new one: without it, somebody who has only a keyboard
    /// cannot leave a widget that keeps Tab.
    ///
    /// The chord is written as for [`shortcut`](Self::shortcut), and the same mistakes are errors of [`run`](Self::run). A
    /// chord that is also a shortcut sends the message of the shortcut and leaves the focus where it is.
    pub fn focus_escape(mut self, chord: impl Into<String>) -> Self {
        self.shortcuts = self.shortcuts.and_then(|shortcuts| {
            // A table of its own, only to have the chord read and checked like a shortcut.
            let table = bind(Shortcuts::new(), chord.into(), ())?;
            self.focus_escape = table.iter().next().map(|(chord, ())| chord.clone());
            Ok(shortcuts)
        });
        self
    }

    /// Sends `msg` once, when the window has its size and before the first [`view`](Ui::view).
    ///
    /// The first frame already shows what the message changed. It goes to [`Ui::on_message`], where
    /// [`UiCx`](super::UiCx) can set a timer, hand out a proxy for a thread or focus a widget of the first view.
    /// [`Ui::on_platform_event`] gets the event of the first size before the message.
    pub fn on_start(mut self, msg: A::Msg) -> Self {
        self.start = Some(msg);
        self
    }

    /// Sends `msg` when the user asks to close the window, **instead of closing it**.
    ///
    /// The window stays open until the application calls [`UiCx::exit`](super::UiCx::exit), for example in
    /// [`Ui::on_message`]: at once, or after a question about unsaved work. The message comes again when the user asks
    /// again.
    ///
    /// [`Ui::on_platform_event`] of the application comes first, with and without `on_close`. When it handles
    /// [`CloseRequested`](super::PlatformEvent::CloseRequested), the window stays open and no message is sent. When it
    /// answers [`EventFlow::Continue`](super::EventFlow::Continue), as it does by default, `msg` is sent, or the window
    /// closes if there is no `on_close`.
    ///
    /// **A question in a minimized window is not seen.** The system can ask to close such a window, for example from the
    /// task bar. The message comes, but the window draws nothing until the user opens it, and the application cannot open
    /// it: [`WindowCommand`](super::WindowCommand) has no command for that, and a minimized window ignores all but
    /// `Minimize`. To the user it looks as if closing did nothing. A [`title`](Self::title) that asks as well is seen in
    /// the task bar.
    ///
    /// `UiCx::exit` is not a request to close and sends no message. A close button that the application draws sends `msg`
    /// itself, see [`frame`](Self::frame).
    pub fn on_close(mut self, msg: A::Msg) -> Self {
        self.close = Some(msg);
        self
    }

    /// Receives the failures that do not end the application, instead of standard error.
    ///
    /// By default each failure is one line on standard error, also in a release build:
    ///
    /// ```text
    /// macon: two children of / have the key `k`; the window keeps the last good frame
    /// ```
    ///
    /// A line break in the text of the error, for example from a key, is written as `\n` or `\r`. The error that
    /// `report` receives is unchanged.
    ///
    /// A failure is reported when it starts, not again at every frame, and again when it comes back after a good
    /// frame. An error of the GPU is reported too, and the application keeps running, perhaps without a picture. So is a
    /// frame that runs out of GPU memory or does not fit the resource limits, as [`Error::ResourceExhausted`]; one long
    /// shortage can be reported more than once. After `PlatformEvent::GpuRestored`, an error of the GPU is a new failure.
    ///
    /// When the engine stops trying to get a GPU back, the report is [`Error::GpuUnavailable`]. That can end later:
    /// `PlatformEvent::GpuRestored` still comes when an attempt at the next focus or show of the window works.
    /// `report` does not hear of it; [`Ui::on_platform_event`] does.
    /// `on_error(|_| {})` turns the reports off.
    ///
    /// **A release build for Windows that opens no console usually has no standard error**, so nobody sees the default reports. The
    /// guide shows how to write them to a file, in "A release for Windows".
    pub fn on_error(mut self, report: impl FnMut(&Error) + 'static) -> Self {
        self.report = Box::new(report);
        self
    }

    /// Opens the window and runs the application until it exits.
    ///
    /// # Errors
    ///
    /// [`Error::Platform`] when the application cannot start, for example without a window, a GPU adapter or a font. A
    /// [`min_size`](Self::min_size) or an [`icon`](Self::icon) that cannot be used is one too, before the window opens,
    /// and so is an [`msaa`](Self::msaa) that the GPU does not support, when the window is created.
    /// [`Error::Shortcut`] and [`Error::PlainShortcut`] for a mistake in a [`shortcut`](Self::shortcut) or in the chord of
    /// [`focus_escape`](Self::focus_escape), before the window opens.
    pub fn run(self) -> Result<(), Error> {
        let (window, runner) = self.into_parts()?;
        platform::run(window, runner).map_err(Error::Platform)
    }

    pub(super) fn into_parts(self) -> Result<(WindowConfig, Runner<A>), Error> {
        let shell = Shell {
            state: self.state,
            shortcuts: self.shortcuts?,
            start: self.start,
            close: self.close,
            background_events: 0,
        };
        let mut ui = UiApp::new(shell);
        if self.focus_escape.is_some() {
            ui = ui.with_focus_escape(self.focus_escape);
        }
        let runner = Runner {
            ui,
            title: self.title,
            shown_title: self.window.title.clone(),
            titled_views: 0,
            titled_events: 0,
            report: self.report,
            frame_error: None,
            settle_error: None,
            gpu_error: None,
            exhausted_error: None,
            frame_failed: false,
        };
        Ok((self.window, runner))
    }
}

/// One line, so line breaks in the text are escaped. A windowed program may have no standard error, so a failure to
/// write is ignored.
fn report_on_standard_error(error: &Error) {
    let error = error.to_string().replace('\r', "\\r").replace('\n', "\\n");
    let _ = writeln!(io::stderr(), "macon: {error}");
}

/// Adds a chord, unless it would take a plain character from every text field.
fn bind<Msg>(shortcuts: Shortcuts<Msg>, chord: String, msg: Msg) -> Result<Shortcuts<Msg>, Error> {
    let is_plain = |chord: &KeyChord| {
        matches!(chord.key(), ChordKey::Char(_)) && !(chord.ctrl() || chord.alt() || chord.logo())
    };
    if KeyChord::parse(&chord).is_ok_and(|chord| is_plain(&chord)) {
        return Err(Error::PlainShortcut { chord });
    }
    shortcuts
        .bind(&chord, msg)
        .map_err(|reason| Error::Shortcut { chord, reason })
}

/// The message of the shortcut that was pressed: [`Shortcuts::lookup`] without its cost. `KeyChord::matches` makes a
/// copy of the pressed character for each chord with the same modifiers, so it is not asked about another ASCII
/// character.
fn message_of<Msg: Clone>(shortcuts: &Shortcuts<Msg>, press: &KeyPress) -> Option<Msg> {
    let is_other_character = |chord: &KeyChord| match (chord.key(), &press.key) {
        (ChordKey::Char(bound), Key::Character(pressed)) => {
            bound.is_ascii() && pressed.is_ascii() && !bound.eq_ignore_ascii_case(pressed)
        }
        _ => false,
    };
    shortcuts
        .iter()
        .find(|(chord, _)| !is_other_character(chord) && chord.matches(&press.key, press.modifiers))
        .map(|(_, msg)| msg.clone())
}

/// The state of the application, as macon-ui sees it. It forwards every method of [`Ui`], and adds the messages of the
/// facade. The method of the application always comes first.
pub(super) struct Shell<A: Ui> {
    pub(super) state: A,
    shortcuts: Shortcuts<A::Msg>,
    /// The start message, until it is sent.
    start: Option<A::Msg>,
    close: Option<A::Msg>,
    /// How many events other than input the application received. Each can change the state while no view is built.
    background_events: usize,
}

// A method with a default body that is missing here would compile, and the one of the application would never run.
// The lint makes it an error in CI when a new macon-ui adds one.
#[warn(clippy::missing_trait_methods)]
impl<A: Ui> Ui for Shell<A>
where
    A::Msg: Clone,
{
    type Msg = A::Msg;

    fn update(&mut self, msg: A::Msg) {
        self.state.update(msg);
    }

    fn view(&self) -> Element<A::Msg> {
        self.state.view()
    }

    fn theme(&self) -> Theme {
        self.state.theme()
    }

    fn on_message(&mut self, msg: A::Msg, cx: &mut UiCx<'_>) {
        self.state.on_message(msg, cx);
    }

    fn on_key(&mut self, key: &KeyPress, cx: &mut UiCx<'_>) -> EventFlow {
        let flow = self.state.on_key(key, cx);
        // macon-ui drops the repeats of a key that was handled.
        if flow != EventFlow::Continue || key.repeat {
            return flow;
        }
        let Some(msg) = message_of(&self.shortcuts, key) else {
            return flow;
        };
        self.state.on_message(msg, cx);
        EventFlow::Handled
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        let flow = self.state.on_platform_event(event, cx);
        if !is_input(event) {
            self.background_events += 1;
        }
        match event {
            // The first event of every window. macon-ui builds the first view at the next one.
            PlatformEvent::Resized { .. } => {
                if let Some(msg) = self.start.take() {
                    self.state.on_message(msg, cx);
                }
                flow
            }
            PlatformEvent::CloseRequested if flow == EventFlow::Continue => {
                let Some(msg) = self.close.clone() else {
                    return flow;
                };
                self.state.on_message(msg, cx);
                // macon-ui asks for a frame after the message of a widget, and not after this event.
                cx.request_redraw();
                EventFlow::Handled
            }
            _ => flow,
        }
    }
}

/// Whether the user did this with the mouse, the keyboard or an input method. It comes often and to a window that draws,
/// so the title can wait for the view.
fn is_input(event: &PlatformEvent) -> bool {
    matches!(
        event,
        PlatformEvent::PointerMoved { .. }
            | PlatformEvent::PointerLeft
            | PlatformEvent::PointerButton { .. }
            | PlatformEvent::Scroll { .. }
            | PlatformEvent::Key { .. }
            | PlatformEvent::ModifiersChanged(_)
            | PlatformEvent::TextInput(_)
            | PlatformEvent::ImeEnabled
            | PlatformEvent::ImePreedit { .. }
            | PlatformEvent::ImeDisabled
    )
}

/// What the runner needs from the window. The `Context` of the engine cannot be built outside the engine, so the
/// tests use a window of their own.
pub(super) trait Window {
    fn set_title(&mut self, title: &str);
    fn host(&mut self) -> &mut dyn UiHost;
}

impl Window for Context<'_> {
    fn set_title(&mut self, title: &str) {
        Context::set_title(self, title);
    }

    fn host(&mut self) -> &mut dyn UiHost {
        self
    }
}

/// Gives the events of the engine to macon-ui, then looks at what changed.
pub(super) struct Runner<A: Ui>
where
    A::Msg: Clone,
{
    pub(super) ui: UiApp<Shell<A>>,
    title: Option<Title<A>>,
    /// The title of the window.
    shown_title: String,
    /// How many views were built when the title was computed last.
    titled_views: usize,
    /// The `background_events` of the shell at that time.
    titled_events: usize,
    report: Report,
    /// The failures that started and are not over.
    frame_error: Option<Error>,
    settle_error: Option<Error>,
    gpu_error: Option<Error>,
    /// Kept apart from `gpu_error`, so that neither failure starts again when the other one comes in between.
    exhausted_error: Option<Error>,
    /// The engine said that the current frame is not a good one.
    frame_failed: bool,
}

impl<A: Ui> Runner<A>
where
    A::Msg: Clone + 'static,
{
    pub(super) fn handle(&mut self, event: PlatformEvent, window: &mut impl Window) {
        let (gpu_failed, exhausted) = self.keep_gpu_error(&event);
        // The engine says this once each time it stops trying, so there is nothing to compare it with.
        let gave_up = match &event {
            PlatformEvent::GpuUnavailable(error) => Some(Error::GpuUnavailable(error.clone())),
            _ => None,
        };
        self.ui.handle(event, window.host());
        self.update_title(window);
        self.report_failures(gpu_failed, exhausted);
        if let Some(error) = gave_up {
            (self.report)(&error);
        }
    }

    fn update_title(&mut self, window: &mut impl Window) {
        let Some(title) = &self.title else {
            return;
        };
        let views = self.ui.view_count();
        let events = self.ui.app().background_events;
        if views == self.titled_views && events == self.titled_events {
            return;
        }
        self.titled_views = views;
        self.titled_events = events;
        let title = title(&self.ui.app().state);
        if title != self.shown_title {
            window.set_title(&title);
            self.shown_title = title;
        }
    }

    fn report_failures(&mut self, gpu_failed: bool, exhausted: bool) {
        let frame_failed = keep_view_error(&mut self.frame_error, self.ui.last_error());
        let settle_failed = keep_view_error(&mut self.settle_error, self.ui.settle_error());
        for (started, error) in [
            (gpu_failed, &self.gpu_error),
            (exhausted, &self.exhausted_error),
            (frame_failed, &self.frame_error),
            (settle_failed, &self.settle_error),
        ] {
            if started && let Some(error) = error {
                (self.report)(error);
            }
        }
    }

    /// Keeps the GPU failure in `event`. Says whether a GPU error starts and whether exhausted resources start: neither
    /// is true when no frame was good since the same failure.
    ///
    /// The engine sends the outcome of a frame right after it, and sends nothing when the frame is drawn and shown. So a
    /// frame counts as good when the next one starts and no outcome came in between. The others do not end an error: a
    /// frame that has to be drawn again, or with parts missing, or not shown because the window is hidden.
    ///
    /// The engine is also silent when it tries a refused frame again. That looks like a good frame here, so one long
    /// failure can be reported twice. No failure is lost, which is why the rule stays this simple.
    ///
    /// A restored GPU ends the GPU error too: the next one is of the new device, and the engine may send it with no
    /// frame before it.
    fn keep_gpu_error(&mut self, event: &PlatformEvent) -> (bool, bool) {
        match event {
            PlatformEvent::RedrawRequested => {
                if !self.frame_failed {
                    self.gpu_error = None;
                    self.exhausted_error = None;
                }
                self.frame_failed = false;
                (false, false)
            }
            PlatformEvent::GpuRestored => {
                self.gpu_error = None;
                (false, false)
            }
            PlatformEvent::Frame(FrameOutcome::GpuError(error)) => {
                self.frame_failed = true;
                if let Some(Error::Platform(current)) = &self.gpu_error
                    && is_same_gpu_error(current, error)
                {
                    return (false, false);
                }
                self.gpu_error = Some(Error::Platform(error.clone()));
                (true, false)
            }
            PlatformEvent::Frame(outcome) => {
                self.frame_failed = *outcome != FrameOutcome::Success { presented: true };
                let starts =
                    *outcome == FrameOutcome::ResourceExhausted && self.exhausted_error.is_none();
                if starts {
                    self.exhausted_error = Some(Error::ResourceExhausted);
                }
                (false, starts)
            }
            _ => (false, false),
        }
    }
}

impl<A: Ui> platform::App for Runner<A>
where
    A::Msg: Clone + 'static,
{
    fn event(&mut self, event: PlatformEvent, ctx: &mut Context<'_>) {
        self.handle(event, ctx);
    }
}

/// Keeps `now` as the current failure. True when it starts, and not when it was the current one already.
fn keep_view_error(current: &mut Option<Error>, now: Option<&UiError>) -> bool {
    match (&*current, now) {
        (None, None) => false,
        (Some(Error::View(current)), Some(now)) if is_same_view_error(current, now) => false,
        _ => {
            *current = now.cloned().map(Error::View);
            current.is_some()
        }
    }
}

/// A surface that cannot be used is one failure: the text of the engine counts the failed frames.
fn is_same_gpu_error(a: &engine::Error, b: &engine::Error) -> bool {
    use engine::Error::Surface;
    a == b || matches!((a, b), (Surface(_), Surface(_)))
}

/// An invalid window size is one failure whatever the size: a size of NaN is not even equal to itself.
fn is_same_view_error(a: &UiError, b: &UiError) -> bool {
    let invalid_size =
        |error: &UiError| matches!(error, UiError::Layout(LayoutError::InvalidViewport(_)));
    a == b || (invalid_size(a) && invalid_size(b))
}
