//! The runner behind [`Application`], driven with a window that records what happens to it. CPU only: no window, no
//! GPU and no fonts, except in the tests that say so.

use std::cell::{Cell, RefCell};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use macon_ui::app::{UiApp, UiCx, UiError, UiHost};
use macon_ui::components::{Element, KeyCapture};
use macon_ui::engine::clipboard::{ClipboardError, MAX_CLIPBOARD_TEXT_BYTES};
use macon_ui::engine::display_list::DisplayList;
use macon_ui::engine::geometry::{Point, Rect, Size};
use macon_ui::engine::graphics::image::DecodedImage;
use macon_ui::engine::graphics::msaa::Msaa;
use macon_ui::engine::headless::{HeadlessConfig, HeadlessRunner, InputScript, TimeMode};
use macon_ui::engine::input::{ButtonState, Key, Modifiers, NamedKey, PointerButton, ScrollDelta};
use macon_ui::engine::platform::{
    App, Context, PlatformEvent, SystemTheme, WindowConfig, WindowFrame,
};
use macon_ui::engine::text::{FontFamily, FontId};
use macon_ui::engine::{self, FrameOutcome};
use macon_ui::id::WidgetId;
use macon_ui::layouts::LayoutError;
use macon_ui::runtime::{EventFlow, KeyPress, Ui};
use macon_ui::shortcuts::ChordParseError;
use macon_ui::testing::{FakeClipboardWrite, FakeHost, FiredTimer, dump_display_list};
use macon_ui::themes::Theme;
use macon_ui::widgets::canvas::{Canvas, CanvasEvent};
use macon_ui::widgets::list::ListItem;
use macon_ui::widgets::modal::Modal;
use macon_ui::widgets::text_input::TextInput;
use macon_ui::widgets::virtual_list::{RowHeight, VirtualList, VirtualListError, VirtualRow};

use super::application::{Runner, Window};
use super::{Application, Error};

// Tests cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../../examples/form.rs"]
mod form_example;
#[allow(dead_code)]
#[path = "../../examples/header.rs"]
mod header_example;
#[allow(dead_code)]
#[path = "../../examples/screens.rs"]
mod screens_example;
#[allow(dead_code)]
#[path = "../../examples/settings.rs"]
mod settings_example;
#[allow(dead_code)]
#[path = "../../examples/todo.rs"]
mod todo_example;
#[allow(dead_code)]
#[path = "../../examples/window.rs"]
mod window_example;
#[allow(dead_code)]
#[path = "../../examples/workspace.rs"]
mod workspace_example;

const WINDOW: Size = Size::new(400.0, 300.0);

const NONE: Modifiers = Modifiers {
    shift: false,
    ctrl: false,
    alt: false,
    logo: false,
};
const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..NONE
};
const ALT: Modifiers = Modifiers { alt: true, ..NONE };
/// Some systems report AltGr like this.
const CTRL_ALT: Modifiers = Modifiers { alt: true, ..CTRL };
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..CTRL
};

/// What the report of a rejected [`Form`] view says.
const DUPLICATE_K: &str =
    "two children of / have the key `k`; the window keeps the last good frame";

struct FakeWindow {
    host: FakeHost,
    titles: Vec<String>,
}

impl Window for FakeWindow {
    fn set_title(&mut self, title: &str) {
        self.titles.push(title.to_owned());
    }

    fn host(&mut self) -> &mut dyn UiHost {
        &mut self.host
    }
}

/// The two ways to run an application: macon-ui alone, and the runner of the SDK around it.
trait Driver {
    fn deliver(&mut self, event: PlatformEvent, window: &mut FakeWindow);
}

impl<A: Ui> Driver for UiApp<A>
where
    A::Msg: Clone + 'static,
{
    fn deliver(&mut self, event: PlatformEvent, window: &mut FakeWindow) {
        self.handle(event, &mut window.host);
    }
}

impl<A: Ui> Driver for Runner<A>
where
    A::Msg: Clone + 'static,
{
    fn deliver(&mut self, event: PlatformEvent, window: &mut FakeWindow) {
        self.handle(event, window);
    }
}

/// An application in a fake window.
struct Stage<D> {
    driver: D,
    window: FakeWindow,
    painted: Option<DisplayList>,
}

impl<D: Driver> Stage<D> {
    fn new(driver: D) -> Self {
        let window = FakeWindow {
            host: FakeHost::new(),
            titles: Vec::new(),
        };
        Self {
            driver,
            window,
            painted: None,
        }
    }

    /// Delivers one event, then the frames it asked for, like the engine.
    fn send(&mut self, event: PlatformEvent) -> &mut Self {
        self.deliver(event);
        for _ in 0..8 {
            if self.window.host.exited() || !self.window.host.take_redraw_request() {
                return self;
            }
            self.deliver(PlatformEvent::RedrawRequested);
        }
        panic!("the application asks for frames without end");
    }

    /// Delivers one event, and the answer to a read of the clipboard that it made. Like the engine, the host allows a
    /// read only while a key or a mouse button is handled, and answers right after the event that asked.
    fn deliver(&mut self, event: PlatformEvent) {
        self.window.host.begin_event(&event);
        self.driver.deliver(event.clone(), &mut self.window);
        if let Some(list) = self.window.host.end_event(&event) {
            self.painted = Some(list);
        }
        if let Some(answer) = self.window.host.take_clipboard_answer() {
            self.deliver(PlatformEvent::ClipboardText(answer));
        }
    }

    fn open(&mut self) -> &mut Self {
        self.send(resized(WINDOW))
    }

    fn key(&mut self, key: Key) -> &mut Self {
        self.chord(key, NONE)
    }

    /// Presses and releases `key` while `modifiers` are held.
    fn chord(&mut self, key: Key, modifiers: Modifiers) -> &mut Self {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.send(PlatformEvent::key(key.clone(), state, false, modifiers));
        }
        self
    }

    /// Like [`chord`](Self::chord), for a press that the engine finds the text `text` in.
    fn chord_with_text(&mut self, text: &str, modifiers: Modifiers) -> &mut Self {
        let key = |state| PlatformEvent::key(character(text), state, false, modifiers);
        self.send(key(ButtonState::Pressed).with_text(text))
            .type_text(text)
            .send(key(ButtonState::Released))
    }

    fn type_text(&mut self, text: &str) -> &mut Self {
        self.send(PlatformEvent::TextInput(text.to_owned()))
    }
}

impl<A: Ui> Stage<Runner<A>>
where
    A::Msg: Clone + 'static,
{
    fn of(application: Application<A>) -> Self {
        Self::new(parts(application).1)
    }

    /// The state of the application. Mutable access makes macon-ui build the view again at the next frame.
    fn state(&mut self) -> &mut A {
        &mut self.driver.ui.app_mut().state
    }

    /// A frame that builds the view again.
    fn rebuild(&mut self) -> &mut Self {
        self.driver.ui.app_mut();
        self.send(PlatformEvent::RedrawRequested)
    }
}

fn parts<A: Ui>(application: Application<A>) -> (WindowConfig, Runner<A>)
where
    A::Msg: Clone + 'static,
{
    application.into_parts().expect("valid shortcuts")
}

fn character(text: &str) -> Key {
    Key::Character(text.to_owned())
}

fn resized(size: Size) -> PlatformEvent {
    PlatformEvent::Resized {
        size,
        scale_factor: 1.0,
    }
}

fn pointer(position: Point) -> [PlatformEvent; 3] {
    let button = |state| PlatformEvent::PointerButton {
        button: PointerButton::Primary,
        state,
        position,
    };
    [
        PlatformEvent::PointerMoved { position },
        button(ButtonState::Pressed),
        button(ButtonState::Released),
    ]
}

#[derive(Clone)]
enum Msg {
    Name(String),
    Save,
}

/// A small form. Its view is rejected while `duplicate` names a key that two children get.
#[derive(Debug, Clone, PartialEq, Default)]
struct Form {
    name: String,
    saved: u32,
    duplicate: Option<&'static str>,
}

impl Ui for Form {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(name) => self.name = name,
            Msg::Save => self.saved += 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        let mut children = vec![
            Element::label(format!("{} saved {} times", self.name, self.saved)),
            Element::text_input(TextInput::new(self.name.clone(), Msg::Name)).with_key("name"),
            Element::button("Save", Msg::Save).with_key("save"),
        ];
        if let Some(key) = self.duplicate {
            children.extend([1, 2].map(|_| Element::label("twice").with_key(key)));
        }
        Element::column(children).gap(8.0)
    }
}

fn form() -> Application<Form> {
    Application::new("Form", Form::default())
}

/// Collects the reports of an application.
type Reports = Rc<RefCell<Vec<Error>>>;

fn reporting<A: Ui>(application: Application<A>) -> (Stage<Runner<A>>, Reports)
where
    A::Msg: Clone + 'static,
{
    let reports = Reports::default();
    let log = Rc::clone(&reports);
    let application = application.on_error(move |error| log.borrow_mut().push(error.clone()));
    (Stage::of(application), reports)
}

fn texts(reports: &Reports) -> Vec<String> {
    reports.borrow().iter().map(Error::to_string).collect()
}

// --- The window ---------------------------------------------------------------------------------------------------

#[test]
fn the_window_has_the_given_title_and_a_default_size() {
    let (config, _) = parts(form());
    assert_eq!(config.title, "Form");
    assert_eq!(config.size, Size::new(800.0, 600.0));
}

#[test]
fn size_sets_the_size_of_the_window() {
    let (config, _) = parts(form().size(480.0, 320.0));
    assert_eq!(config.size, Size::new(480.0, 320.0));
}

#[test]
fn frame_sets_who_draws_the_title_bar_and_nothing_else() {
    let (plain, _) = parts(form());
    assert_eq!(plain.frame, WindowFrame::System, "not the default");
    let (custom, _) = parts(form().frame(WindowFrame::Custom));
    assert_eq!(custom, plain.clone().with_frame(WindowFrame::Custom));
    let twice = form().frame(WindowFrame::Custom).frame(WindowFrame::System);
    assert_eq!(parts(twice).0, plain, "the last call does not win");
}

fn square(edge: u32) -> DecodedImage {
    let pixels = [11, 110, 79, 255].repeat((edge * edge) as usize);
    DecodedImage::from_rgba8(edge, edge, pixels).expect("a valid picture")
}

#[test]
fn each_window_option_sets_its_value_and_nothing_else() {
    let config = |application| parts::<Form>(application).0;
    let plain = config(form());
    assert_eq!(plain.min_size, None, "not the default");
    assert!(plain.resizable, "not the default");
    assert_eq!(plain.icon, None, "not the default");
    assert_eq!(plain.msaa, Msaa::Off, "not the default");

    let small = Size::new(320.0, 200.0);
    let limited = plain.clone().with_min_size(small);
    assert_eq!(config(form().min_size(320.0, 200.0)), limited);
    let twice = form().min_size(1.0, 2.0).min_size(320.0, 200.0);
    assert_eq!(config(twice), limited, "the last call does not win");

    let fixed = plain.clone().with_resizable(false);
    assert_eq!(config(form().resizable(false)), fixed);
    let twice = form().resizable(false).resizable(true);
    assert_eq!(config(twice), plain, "the last call does not win");

    let marked = plain.clone().with_icon(square(32));
    assert_eq!(config(form().icon(square(32))), marked);
    let twice = form().icon(square(16)).icon(square(32));
    assert_eq!(config(twice), marked, "the last call does not win");

    for msaa in [Msaa::Auto, Msaa::X4] {
        let smooth = plain.clone().with_msaa(msaa);
        assert_eq!(config(form().msaa(msaa)), smooth);
        let twice = form().msaa(msaa).msaa(Msaa::Off);
        assert_eq!(config(twice), plain, "the last call does not win");
    }
}

/// The engine refuses these before it creates its event loop, which would panic here, outside the main thread.
#[test]
fn window_options_that_cannot_be_used_are_errors_of_run() {
    let refused = |application: Application<Form>| {
        let result = application.run();
        assert!(
            matches!(result, Err(Error::Platform(engine::Error::InvalidSize(_)))),
            "{result:?}"
        );
    };
    refused(form().min_size(-1.0, 200.0));
    refused(form().min_size(320.0, f32::NAN));
    refused(form().icon(square(15)));
    refused(form().icon(square(257)));
}

// --- The contract of `Ui` -----------------------------------------------------------------------------------------

/// A theme of an application, which is none of macon-ui.
fn own_theme() -> Theme {
    let mut theme = Theme::dark();
    theme.spacing.md += 1.0;
    theme
}

/// Records which methods of `Ui` ran. Every method answers something that the default body does not.
#[derive(Default)]
struct Recorder {
    calls: RefCell<Vec<&'static str>>,
}

impl Recorder {
    fn call(&self, name: &'static str) {
        self.calls.borrow_mut().push(name);
    }
}

impl Ui for Recorder {
    type Msg = ();

    fn update(&mut self, (): ()) {
        self.call("update");
    }

    fn view(&self) -> Element<()> {
        self.call("view");
        Element::button("press", ())
    }

    fn theme(&self) -> Theme {
        self.call("theme");
        own_theme()
    }

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        self.call("on_message");
        cx.exit();
    }

    fn on_key(&mut self, _: &KeyPress, _: &mut UiCx<'_>) -> EventFlow {
        self.call("on_key");
        EventFlow::Handled
    }

    fn on_platform_event(&mut self, _: &PlatformEvent, _: &mut UiCx<'_>) -> EventFlow {
        self.call("on_platform_event");
        EventFlow::Handled
    }
}

#[test]
fn every_method_of_ui_is_forwarded() {
    let mut stage = Stage::of(Application::new("Recorder", Recorder::default()));
    let mut calls_of = |event: PlatformEvent| {
        stage.deliver(event);
        let calls = stage.driver.ui.app().state.calls.take();
        (
            calls,
            stage.window.host.take_redraw_request(),
            stage.window.host.exited(),
        )
    };

    let (calls, _, _) = calls_of(resized(WINDOW));
    assert_eq!(calls, ["on_platform_event"]);
    let (calls, _, _) = calls_of(PlatformEvent::RedrawRequested);
    assert_eq!(calls, ["theme", "view"]);

    // The answers come back too: a handled key asks for a frame, and a handled close keeps the window open.
    let key = Key::Character("x".to_owned());
    let (calls, redraw, _) = calls_of(PlatformEvent::key(
        key,
        ButtonState::Pressed,
        false,
        Modifiers::default(),
    ));
    assert_eq!(calls, ["on_key"]);
    assert!(redraw, "the answer of `on_key` was lost");
    let (calls, _, exited) = calls_of(PlatformEvent::CloseRequested);
    assert_eq!(calls, ["on_platform_event"]);
    assert!(!exited, "the answer of `on_platform_event` was lost");

    // `on_message` does not call `update` here, so `update` would only run if the shell called it itself.
    let mut calls = Vec::new();
    for event in pointer(Point::new(200.0, 150.0)) {
        calls.extend(calls_of(event).0);
    }
    assert_eq!(calls, ["on_message"]);
    assert!(stage.window.host.exited(), "`on_message` had no context");
    let theme = stage.driver.ui.app().theme();
    assert_eq!(theme, own_theme(), "the answer of `theme` was lost");
}

#[test]
fn messages_reach_update_without_an_on_message() {
    let mut stage = Stage::of(form());
    stage.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    assert_eq!(stage.state().name, "Ada");
}

/// Everything an application or its user can see after an event.
#[derive(Debug, PartialEq)]
struct Seen {
    state: Form,
    layout: macon_ui::layouts::LayoutTree,
    painted: Option<DisplayList>,
    focused: Option<WidgetId>,
    reachable: Vec<WidgetId>,
    views: usize,
    host: String,
}

fn seen<A: Ui>(ui: &UiApp<A>, state: &Form, stage: &Stage<impl Driver>) -> Seen
where
    A::Msg: Clone + 'static,
{
    assert_eq!(ui.last_error(), None, "two rejected views are always equal");
    Seen {
        state: state.clone(),
        layout: ui.layout().clone(),
        painted: stage.painted.clone(),
        focused: ui.runtime().focused().cloned(),
        reachable: ui.interactive_ids(),
        views: ui.view_count(),
        // Cursor, input method area, timers, redraw mode, exit.
        host: format!("{:?}", stage.window.host),
    }
}

#[test]
fn a_plain_application_behaves_like_the_ui_alone() {
    behaves_like_the_ui_alone(form());
}

/// None of the chords is in the script.
#[test]
fn shortcuts_that_are_not_pressed_change_nothing() {
    let chords = ["Ctrl+S", "Ctrl+Shift+F", "Alt+N", "F5", "Shift+Tab"];
    behaves_like_the_ui_alone(
        chords
            .into_iter()
            .fold(form(), |form, chord| form.shortcut(chord, Msg::Save)),
    );
}

/// Sends the same events to `application` and to its state in macon-ui alone, and compares them after each.
fn behaves_like_the_ui_alone(application: Application<Form>) {
    let mut bare = Stage::new(UiApp::new(Form::default()));
    let mut facade = Stage::of(application);
    bare.open();
    let save = WidgetId::root().keyed_child("save".into());
    let rect = bare.driver.layout().get(&save).expect("the button").rect;
    let on_save = Point::new(
        rect.origin.x + rect.size.width / 2.0,
        rect.origin.y + rect.size.height / 2.0,
    );

    let key = |key: Key, state| PlatformEvent::key(key, state, false, NONE);
    let chord = |key: Key, modifiers, repeat| {
        PlatformEvent::key(key, ButtonState::Pressed, repeat, modifiers)
    };
    let tab = Key::Named(NamedKey::Tab);
    let backspace = Key::Named(NamedKey::Backspace);
    let mut script = vec![resized(WINDOW)];
    script.extend(pointer(on_save));
    script.extend([
        key(tab.clone(), ButtonState::Pressed),
        key(tab, ButtonState::Released),
        key(Key::Character("A".to_owned()), ButtonState::Pressed),
        PlatformEvent::TextInput("A".to_owned()),
        key(Key::Character("A".to_owned()), ButtonState::Released),
        PlatformEvent::TextInput("dax".to_owned()),
        key(backspace.clone(), ButtonState::Pressed),
        key(backspace, ButtonState::Released),
        // Keys with modifiers and keys that are held, all of them next to the chords of the test with shortcuts.
        chord(character("b"), CTRL, false),
        chord(character("b"), CTRL, true),
        chord(character("s"), CTRL_SHIFT, false),
        chord(character("s"), CTRL_ALT, false),
        chord(character("ж"), CTRL, false),
        chord(character("n"), NONE, false),
        chord(Key::Named(NamedKey::F6), NONE, false),
        chord(Key::Named(NamedKey::F5), CTRL, false),
        chord(Key::Unidentified, CTRL, false),
        PlatformEvent::ImeEnabled,
        PlatformEvent::ImePreedit {
            text: "q".to_owned(),
            cursor: Some((1, 1)),
        },
        PlatformEvent::ImeDisabled,
        PlatformEvent::FocusChanged(false),
        PlatformEvent::FocusChanged(true),
        PlatformEvent::ModifiersChanged(Modifiers::default()),
        PlatformEvent::Scroll {
            delta: ScrollDelta::Lines { x: 0.0, y: -1.0 },
            position: on_save,
        },
        PlatformEvent::Woken,
        PlatformEvent::PointerLeft,
        PlatformEvent::Resized {
            size: Size::new(333.0, 222.0),
            scale_factor: 1.5,
        },
    ]);

    let check = |what: &str, bare: &Stage<UiApp<Form>>, facade: &Stage<Runner<Form>>| {
        let old = seen(&bare.driver, bare.driver.app(), bare);
        let ui = &facade.driver.ui;
        let new = seen(ui, &ui.app().state, facade);
        let dump = |seen: &Seen| seen.painted.as_ref().map(dump_display_list);
        assert!(
            old == new,
            "after {what}\nbare: {old:#?}\n{:?}\nfacade: {new:#?}\n{:?}",
            dump(&old),
            dump(&new)
        );
    };
    // `bare` was opened to find the button; opening it again is the first step of the script, so open both.
    facade.open();
    check("opening", &bare, &facade);
    for event in script {
        bare.send(event.clone());
        facade.send(event.clone());
        check(&format!("{event:?}"), &bare, &facade);
    }

    // The caret of the focused field blinks on a timer.
    let mut ticks = 0;
    for _ in 0..4 {
        let due = |stage: &mut FakeWindow| stage.host.advance(Duration::from_millis(400));
        let (old, new) = (due(&mut bare.window), due(&mut facade.window));
        assert_eq!(old, new);
        for timer in old {
            let FiredTimer::Notify(id) = timer else {
                continue;
            };
            ticks += 1;
            bare.send(PlatformEvent::Timer(id));
            facade.send(PlatformEvent::Timer(id));
            check("a timer", &bare, &facade);
        }
    }
    assert!(ticks > 0, "no timer ran");

    // The script did something, so equal means more than untouched.
    assert_eq!(facade.state().name, "Ada");
    assert_eq!(facade.state().saved, 1);
    bare.driver.app_mut();
    for exited in [false, true] {
        assert_eq!(bare.window.host.exited(), exited);
        assert_eq!(facade.window.host.exited(), exited);
        bare.send(PlatformEvent::CloseRequested);
        facade.send(PlatformEvent::CloseRequested);
    }
}

// --- The title ----------------------------------------------------------------------------------------------------

fn name_in_title(form: &Form) -> String {
    format!("Form: {}", form.name)
}

#[test]
fn the_title_follows_the_state() {
    let mut stage = Stage::of(form().title(name_in_title));
    stage.open();
    assert_eq!(stage.window.titles, ["Form: "]);
    stage.key(Key::Named(NamedKey::Tab)).type_text("A");
    assert_eq!(stage.window.titles, ["Form: ", "Form: A"]);
    stage.type_text("da");
    assert_eq!(stage.window.titles, ["Form: ", "Form: A", "Form: Ada"]);
}

#[test]
fn an_unchanged_title_is_not_set_again() {
    let mut stage = Stage::of(form().title(name_in_title));
    stage.open();
    for _ in 0..3 {
        stage.state().saved += 1;
        stage.rebuild();
    }
    assert_eq!(stage.window.titles, ["Form: "]);

    // The window already opened with the title given to `new`.
    let mut stage = Stage::of(form().title(|_| "Form".to_owned()));
    stage.open().rebuild();
    assert_eq!(stage.window.titles, [""; 0]);
}

#[test]
fn the_title_is_computed_once_per_rebuild() {
    let computed = Rc::new(Cell::new(0));
    let count = Rc::clone(&computed);
    let mut stage = Stage::of(form().title(move |form| {
        count.set(count.get() + 1);
        name_in_title(form)
    }));
    stage.open();
    let opened = computed.get();
    let views = stage.driver.ui.view_count();
    assert_eq!(opened, 1 + views, "the first size, then each view");
    for x in 0..5 {
        let position = Point::new(x as f32, 1.0);
        stage.deliver(PlatformEvent::PointerMoved { position });
        stage.deliver(PlatformEvent::RedrawRequested);
    }
    assert_eq!(computed.get(), opened, "computed without a rebuild");
    stage.rebuild();
    assert_eq!(computed.get(), opened + 1);
}

/// Counts the platform events that it received. A wake-up starts a timer.
#[derive(Default)]
struct Inbox {
    unread: usize,
}

impl Ui for Inbox {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        Element::label("")
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        self.unread += 1;
        if *event == PlatformEvent::Woken {
            cx.set_timer_after(Duration::from_secs(1)).expect("a timer");
        }
        EventFlow::Handled
    }
}

/// The engine sends no `RedrawRequested` while the window is minimized or covered, so no view is built.
#[test]
fn the_title_follows_the_state_while_the_window_draws_no_frames() {
    let inbox = Application::new("Chat", Inbox::default());
    let mut stage = Stage::of(inbox.title(|inbox| format!("Chat ({})", inbox.unread)));
    stage.open();
    let views = stage.driver.ui.view_count();
    let check = |stage: &Stage<Runner<Inbox>>, what: &str| {
        let unread = stage.driver.ui.app().state.unread;
        let shown = stage.window.titles.last().cloned();
        assert_eq!(shown, Some(format!("Chat ({unread})")), "after {what}");
    };

    stage.deliver(PlatformEvent::Woken);
    check(&stage, "a wake-up");
    let fired = stage.window.host.advance(Duration::from_secs(1));
    let [FiredTimer::Notify(id)] = fired[..] else {
        panic!("not one timer: {fired:?}");
    };
    stage.deliver(PlatformEvent::Timer(id));
    check(&stage, "a timer");
    stage.deliver(PlatformEvent::FocusChanged(false));
    check(&stage, "the loss of the focus");
    stage.deliver(PlatformEvent::CloseRequested);
    check(&stage, "a request to close");
    assert_eq!(stage.driver.ui.app().state.unread, 5, "with the first size");
    assert_eq!(stage.driver.ui.view_count(), views, "a view was built");
}

#[test]
fn the_title_can_ask_before_closing_while_the_window_draws_no_frames() {
    let asks = |editor: &Editor| if editor.asking { "Quit?" } else { "Editor" }.to_owned();
    let mut stage = Stage::of(editor().on_close(Order::Close).title(asks));
    stage.open().deliver(PlatformEvent::CloseRequested);
    assert_eq!(stage.window.titles, ["Quit?"]);
}

/// The timer of the caret belongs to macon-ui, and the application does not see it.
#[test]
fn a_blinking_caret_does_not_compute_the_title() {
    let computed = Rc::new(Cell::new(0));
    let count = Rc::clone(&computed);
    let mut stage = Stage::editing(editor().title(move |_| {
        count.set(count.get() + 1);
        "Editor".to_owned()
    }));
    let before = computed.get();
    let mut ticks = 0;
    for _ in 0..4 {
        for timer in stage.window.host.advance(Duration::from_millis(400)) {
            if let FiredTimer::Notify(id) = timer {
                ticks += 1;
                stage.send(PlatformEvent::Timer(id));
            }
        }
    }
    assert!(ticks > 0, "no timer ran");
    assert_eq!(computed.get(), before);
}

#[test]
fn without_a_title_function_the_title_is_never_set() {
    let mut stage = Stage::of(form());
    stage.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    assert_eq!(stage.window.titles, [""; 0]);
}

// --- Shortcuts, start and close -----------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Order {
    Text(String),
    Start,
    Save,
    Find,
    Close,
    Stay,
    Quit,
}

/// An application with a text field, which shows the messages that it received.
#[derive(Default)]
struct Editor {
    text: String,
    received: Vec<Order>,
    /// The key that `on_key` handles itself.
    own_key: Option<Key>,
    /// `on_platform_event` handles every event itself.
    own_events: bool,
    asking: bool,
}

impl Ui for Editor {
    type Msg = Order;

    fn update(&mut self, order: Order) {
        match &order {
            Order::Text(text) => self.text.clone_from(text),
            Order::Close => self.asking = true,
            Order::Stay => self.asking = false,
            _ => {}
        }
        self.received.push(order);
    }

    fn view(&self) -> Element<Order> {
        let mut layers = vec![
            Element::label(format!("{:?}", self.received)),
            Element::text_input(TextInput::new(self.text.clone(), Order::Text)).with_key("text"),
        ];
        if self.asking {
            let question = Modal::new(Element::label("Quit?")).on_dismiss(Order::Stay);
            layers.push(Element::modal(question));
        }
        Element::stack(layers)
    }

    fn on_message(&mut self, order: Order, cx: &mut UiCx<'_>) {
        match order {
            Order::Start => {
                cx.focus(&WidgetId::from_keys(["text"]));
            }
            Order::Quit => cx.exit(),
            _ => {}
        }
        self.update(order);
    }

    fn on_key(&mut self, press: &KeyPress, _: &mut UiCx<'_>) -> EventFlow {
        if Some(&press.key) == self.own_key.as_ref() {
            EventFlow::Handled
        } else {
            EventFlow::Continue
        }
    }

    fn on_platform_event(&mut self, _: &PlatformEvent, _: &mut UiCx<'_>) -> EventFlow {
        if self.own_events {
            EventFlow::Handled
        } else {
            EventFlow::Continue
        }
    }
}

fn editor() -> Application<Editor> {
    Application::new("Editor", Editor::default())
}

impl Stage<Runner<Editor>> {
    /// A window whose text field has the focus.
    fn editing(application: Application<Editor>) -> Self {
        let mut stage = Self::of(application);
        stage.open().key(Key::Named(NamedKey::Tab));
        assert!(stage.driver.ui.runtime().focused().is_some(), "no focus");
        stage
    }

    /// The messages since the last call.
    fn received(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.state().received)
    }

    fn painted(&self) -> String {
        dump_display_list(self.painted.as_ref().expect("a frame"))
    }
}

#[test]
fn a_shortcut_sends_its_message_for_its_chord_alone() {
    use Order::{Find, Save, Start};
    let mut stage = Stage::of(
        editor()
            .shortcut("Ctrl+S", Save)
            .shortcut("shift + CONTROL + f", Find)
            .shortcut("F2", Start),
    );
    stage.open();
    let logo = Modifiers { logo: true, ..CTRL };
    let f2 = Key::Named(NamedKey::F2);
    for (key, modifiers, expected) in [
        (character("s"), CTRL, vec![Save]),
        // Caps Lock.
        (character("S"), CTRL, vec![Save]),
        (character("F"), CTRL_SHIFT, vec![Find]),
        (character("f"), CTRL_SHIFT, vec![Find]),
        (f2.clone(), NONE, vec![Start]),
        (character("s"), NONE, vec![]),
        (character("S"), SHIFT, vec![]),
        (character("S"), CTRL_SHIFT, vec![]),
        (character("s"), CTRL_ALT, vec![]),
        (character("s"), logo, vec![]),
        (character("t"), CTRL, vec![]),
        (character("ß"), CTRL, vec![]),
        (character("f"), CTRL, vec![]),
        (f2, CTRL, vec![]),
        (Key::Named(NamedKey::F3), NONE, vec![]),
        (Key::Unidentified, CTRL, vec![]),
    ] {
        stage.chord(key.clone(), modifiers);
        assert_eq!(stage.received(), expected, "{key:?} with {modifiers:?}");
    }
}

/// The lower case of a letter outside ASCII, which macon-ui defines.
#[test]
fn a_shortcut_with_a_letter_of_another_script_works() {
    let mut stage = Stage::of(editor().shortcut("Ctrl+Ж", Order::Save));
    stage.open();
    for text in ["ж", "Ж", "ш", "z"] {
        stage.chord(character(text), CTRL);
    }
    assert_eq!(stage.received(), [Order::Save, Order::Save]);
}

#[test]
fn a_shortcut_works_in_a_text_field_and_types_nothing() {
    let mut stage = Stage::editing(
        editor()
            .shortcut("Ctrl+S", Order::Save)
            .shortcut("Alt+N", Order::Find),
    );
    stage.type_text("Ada").received();
    stage.chord(character("s"), CTRL);
    // Alt with a letter has a text, which is dropped with the key.
    stage.chord_with_text("n", ALT);
    assert_eq!(stage.received(), [Order::Save, Order::Find]);
    assert_eq!(stage.state().text, "Ada");
    assert!(stage.painted().contains("Find"), "no frame after the key");

    stage.chord_with_text("n", NONE);
    assert_eq!(stage.state().text, "Adan", "the field lost the focus");
}

/// AltGr is how some layouts type `@` or `ą`. Only what the engine reports is checked here, not a real layout.
#[test]
fn a_character_typed_with_alt_gr_is_no_shortcut_unless_it_is_bound() {
    let mut stage = Stage::editing(
        editor()
            .shortcut("Ctrl+Q", Order::Quit)
            .shortcut("Ctrl+Alt+A", Order::Save),
    );
    stage
        .chord_with_text("@", CTRL_ALT)
        .chord_with_text("q", CTRL_ALT)
        .chord_with_text("ą", CTRL_ALT);
    assert_eq!(stage.state().text, "@qą");
    assert!(!stage.window.host.exited());
    stage.received();

    // The limit: the same modifiers with the letter itself are the chord.
    stage.chord_with_text("a", CTRL_ALT);
    assert_eq!(stage.received(), [Order::Save]);
    assert_eq!(stage.state().text, "@qą");
}

#[test]
fn a_held_shortcut_fires_once() {
    let mut stage = Stage::editing(editor().shortcut("Ctrl+S", Order::Save));
    let press = |repeat, modifiers| {
        PlatformEvent::key(character("s"), ButtonState::Pressed, repeat, modifiers)
    };
    let release = PlatformEvent::key(character("s"), ButtonState::Released, false, CTRL);
    for pressed in 1..3 {
        for repeat in [false, true, true, true] {
            stage.send(press(repeat, CTRL));
        }
        stage.send(release.clone());
        assert_eq!(stage.state().received, vec![Order::Save; pressed]);
    }

    // The letter was held before Ctrl, so the chord was never pressed.
    stage.received();
    stage.send(press(false, NONE)).send(press(true, CTRL));
    assert_eq!(stage.received(), []);
}

#[test]
fn the_application_sees_a_key_before_the_shortcuts() {
    let mut stage = Stage::of(editor().shortcut("Ctrl+S", Order::Save));
    stage.open();
    stage.state().own_key = Some(character("s"));
    stage.chord(character("s"), CTRL);
    assert_eq!(stage.received(), [], "`on_key` had handled the key");
    stage.state().own_key = None;
    stage.chord(character("s"), CTRL);
    assert_eq!(stage.received(), [Order::Save]);
}

#[test]
fn shortcuts_fire_while_a_modal_is_open_and_can_take_its_escape() {
    let escape = || Key::Named(NamedKey::Escape);
    let mut stage = Stage::of(editor().shortcut("Ctrl+S", Order::Save));
    stage.open().state().asking = true;
    stage.rebuild().chord(character("s"), CTRL).key(escape());
    assert_eq!(stage.received(), [Order::Save, Order::Stay]);

    let mut stage = Stage::of(editor().shortcut("Escape", Order::Find));
    stage.open().state().asking = true;
    stage.rebuild().key(escape());
    assert_eq!(stage.received(), [Order::Find]);
    assert!(stage.state().asking, "the modal got the key as well");
}

/// A canvas that keeps every key, like a terminal, and a button after it.
#[derive(Default)]
struct Terminal {
    /// The keys that were pressed in the canvas.
    keys: Vec<Key>,
}

impl Ui for Terminal {
    type Msg = Key;

    fn update(&mut self, key: Key) {
        self.keys.push(key);
    }

    fn view(&self) -> Element<Key> {
        let canvas = Canvas::new(|_| DisplayList::new())
            .focusable(true)
            .key_capture(KeyCapture::ALL)
            .on_event(|event| match event {
                CanvasEvent::Key {
                    key,
                    state: ButtonState::Pressed,
                    ..
                } => Some(key),
                _ => None,
            });
        Element::column(vec![
            Element::canvas(canvas).fill().with_key("terminal"),
            Element::button("After", Key::Unidentified).with_key("after"),
        ])
        .fill()
    }
}

#[test]
fn focus_escape_changes_the_chord_that_leaves_a_widget() {
    let terminal = || Application::new("Terminal", Terminal::default());
    let (f6, f7) = (Key::Named(NamedKey::F6), Key::Named(NamedKey::F7));
    for (application, kept, leaves) in [
        (terminal(), &f7, &f6),
        (terminal().focus_escape("Ctrl+Shift+F7"), &f6, &f7),
        // The last call wins.
        (
            terminal()
                .focus_escape("Ctrl+F1")
                .focus_escape("Ctrl+Shift+F7"),
            &f6,
            &f7,
        ),
    ] {
        let mut stage = Stage::of(application);
        stage.open().key(Key::Named(NamedKey::Tab));
        let focused =
            |stage: &Stage<Runner<Terminal>>| stage.driver.ui.runtime().focused().cloned();
        let id = |key: &str| Some(WidgetId::from_keys([key]));
        assert_eq!(focused(&stage), id("terminal"));

        stage.chord(kept.clone(), CTRL_SHIFT);
        assert_eq!(focused(&stage), id("terminal"), "{kept:?} left it");
        assert_eq!(stage.state().keys, std::slice::from_ref(kept));
        stage.chord(leaves.clone(), CTRL_SHIFT);
        assert_eq!(focused(&stage), id("after"), "{leaves:?} did not leave it");
        assert_eq!(stage.state().keys, std::slice::from_ref(kept));
    }
}

#[test]
fn a_shortcut_comes_before_the_focus_escape() {
    let sent = Key::Named(NamedKey::Enter);
    let application = Application::new("Terminal", Terminal::default())
        .focus_escape("Ctrl+Shift+F7")
        .shortcut("Ctrl+Shift+F7", sent.clone());
    let mut stage = Stage::of(application);
    stage.open().key(Key::Named(NamedKey::Tab));
    stage.chord(Key::Named(NamedKey::F7), CTRL_SHIFT);
    assert_eq!(stage.state().keys, [sent]);
    let focused = stage.driver.ui.runtime().focused();
    assert_eq!(focused, Some(&WidgetId::from_keys(["terminal"])));
}

#[test]
fn a_focus_escape_that_cannot_be_used_is_an_error_like_a_shortcut() {
    for chord in ["", "Ctrl+Savee", "N", "Shift+N"] {
        let expected = form().shortcut(chord, Msg::Save).into_parts().err();
        assert!(expected.is_some(), "{chord}");
        let error = form().focus_escape(chord).into_parts().err();
        assert_eq!(error, expected, "{chord}");
    }
    // The first mistake counts, whichever method made it.
    let plain = |chord: &str| {
        let chord = chord.to_owned();
        Err(Error::PlainShortcut { chord })
    };
    let ended = form().focus_escape("N").shortcut("O", Msg::Save).run();
    assert_eq!(ended, plain("N"));
    let ended = form().shortcut("O", Msg::Save).focus_escape("N").run();
    assert_eq!(ended, plain("O"));
}

#[test]
fn the_message_of_a_shortcut_can_use_the_context() {
    let mut stage = Stage::of(editor().shortcut("Ctrl+Q", Order::Quit));
    stage.open().chord(character("q"), CTRL);
    assert!(stage.window.host.exited());
}

#[test]
fn a_chord_that_cannot_be_read_is_an_error() {
    for (chord, what) in [
        ("", "it names no key"),
        ("Ctrl+", "it names no key"),
        ("Ctrl++S", "there is nothing between two `+`"),
        ("Ctrl+Control+S", "`Control` is there twice"),
        ("Ctrl+Savee", "`Savee` is not a key or a modifier"),
        ("Strg+S", "`Strg` is not a key or a modifier"),
    ] {
        let error = form().shortcut(chord, Msg::Save).into_parts().err();
        assert!(
            matches!(&error, Some(Error::Shortcut { chord: c, .. }) if c == chord),
            "{chord}: {error:?}"
        );
        assert_eq!(
            error.map(|error| error.to_string()),
            Some(format!("the shortcut `{chord}` cannot be used: {what}"))
        );
    }
}

#[test]
fn a_chord_that_is_bound_twice_is_an_error() {
    let error = form()
        .shortcut("Ctrl+S", Msg::Save)
        .shortcut("F2", Msg::Save)
        .shortcut("control + s", Msg::Save)
        .into_parts()
        .err();
    let chord = "control + s".to_owned();
    let reason = ChordParseError::Duplicate("Ctrl+S".to_owned());
    assert_eq!(error, Some(Error::Shortcut { chord, reason }));
    assert_eq!(
        error.map(|error| error.to_string()).as_deref(),
        Some("the shortcut `control + s` cannot be used: `Ctrl+S` is bound already")
    );
}

#[test]
fn a_shortcut_of_one_plain_character_is_an_error() {
    for chord in ["N", "n", "Shift+N", "1", "+", "Shift+?", "ж"] {
        let error = form().shortcut(chord, Msg::Save).into_parts().err();
        let plain = Error::PlainShortcut {
            chord: chord.to_owned(),
        };
        assert_eq!(error, Some(plain), "{chord}");
    }
    let chord = "N".to_owned();
    assert_eq!(
        Error::PlainShortcut { chord }.to_string(),
        "the shortcut `N` cannot be used: text fields need this key; add Ctrl, Alt or the logo key, or handle it in \
         `Ui::on_key`"
    );

    for chord in [
        "Ctrl+N", "Alt+N", "Logo+N", "F2", "Shift+F2", "Escape", "Space",
    ] {
        let error = form().shortcut(chord, Msg::Save).into_parts().err();
        assert_eq!(error, None, "{chord}");
    }
}

#[test]
fn run_returns_the_first_mistake_in_a_shortcut() {
    let chord = "N".to_owned();
    let ended = form()
        .shortcut("Ctrl+S", Msg::Save)
        .shortcut("N", Msg::Save)
        .shortcut("Ctrl+", Msg::Save)
        .shortcut("Ctrl+O", Msg::Save)
        .run();
    assert_eq!(ended, Err(Error::PlainShortcut { chord }));
}

#[test]
fn the_start_message_is_sent_once_and_before_the_first_view() {
    let mut stage = Stage::of(editor().on_start(Order::Start));
    stage.deliver(resized(WINDOW));
    let ui = &stage.driver.ui;
    assert_eq!(ui.app().state.received, [Order::Start]);
    assert_eq!(ui.view_count(), 0);

    stage.deliver(PlatformEvent::RedrawRequested);
    assert_eq!(stage.driver.ui.view_count(), 1);
    assert!(stage.painted().contains("Start"), "not in the first frame");

    for width in [500.0, 600.0, 400.0] {
        stage.send(resized(Size::new(width, 300.0)));
    }
    stage.send(PlatformEvent::Woken).rebuild();
    assert_eq!(stage.received(), [Order::Start]);
}

/// Nothing is there to get the focus before the first view; macon-ui remembers the request until then.
#[test]
fn the_start_message_can_give_the_focus() {
    let mut stage = Stage::of(editor().on_start(Order::Start));
    stage.open().type_text("Ada");
    assert_eq!(stage.state().text, "Ada");
}

#[test]
fn the_start_message_is_sent_when_the_application_handles_the_event() {
    let own_events = Editor {
        own_events: true,
        ..Editor::default()
    };
    let mut stage = Stage::of(Application::new("Editor", own_events).on_start(Order::Start));
    stage.open();
    assert_eq!(stage.received(), [Order::Start]);
}

/// Records the sizes of the window and the messages, in one list.
struct Arrivals {
    /// What `on_platform_event` answers.
    answer: EventFlow,
    seen: Vec<&'static str>,
}

impl Ui for Arrivals {
    type Msg = &'static str;

    fn update(&mut self, msg: &'static str) {
        self.seen.push(msg);
    }

    fn view(&self) -> Element<&'static str> {
        Element::label("")
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, _: &mut UiCx<'_>) -> EventFlow {
        if matches!(event, PlatformEvent::Resized { .. }) {
            self.seen.push("size");
        }
        self.answer
    }
}

#[test]
fn the_application_sees_the_first_size_before_the_start_message() {
    for answer in [EventFlow::Continue, EventFlow::Handled] {
        let seen = Vec::new();
        let application = Application::new("Arrivals", Arrivals { answer, seen });
        let mut stage = Stage::of(application.on_start("start"));
        stage.deliver(resized(WINDOW));
        assert_eq!(stage.state().seen, ["size", "start"], "{answer:?}");
    }
}

#[test]
fn the_start_message_can_end_the_application() {
    let mut stage = Stage::of(editor().on_start(Order::Quit));
    stage.open();
    assert!(stage.window.host.exited());
    assert_eq!(stage.driver.ui.view_count(), 0);
}

#[test]
fn the_close_message_is_sent_instead_of_closing_the_window() {
    let mut stage = Stage::of(
        editor()
            .on_close(Order::Close)
            .shortcut("Ctrl+Q", Order::Quit),
    );
    stage.open().send(PlatformEvent::CloseRequested);
    assert!(!stage.window.host.exited());
    assert!(stage.painted().contains("Quit?"), "no frame after closing");
    assert_eq!(stage.state().received, [Order::Close]);

    // Again at each request, until the application exits.
    stage.send(PlatformEvent::CloseRequested);
    assert_eq!(stage.received(), [Order::Close, Order::Close]);
    assert!(!stage.window.host.exited());
    stage.chord(character("q"), CTRL);
    assert!(stage.window.host.exited());
}

#[test]
fn the_close_message_can_end_the_application() {
    let mut stage = Stage::of(editor().on_close(Order::Quit));
    stage.open().send(PlatformEvent::CloseRequested);
    assert_eq!(stage.received(), [Order::Quit]);
    assert!(stage.window.host.exited());
}

#[test]
fn a_close_request_that_the_application_handled_sends_no_message() {
    let mut stage = Stage::of(editor().on_close(Order::Close));
    stage.open().state().own_events = true;
    stage.send(PlatformEvent::CloseRequested);
    assert_eq!(stage.received(), []);
    assert!(!stage.window.host.exited());
}

/// A message that counts its copies.
struct Counted(Rc<Cell<usize>>);

impl Clone for Counted {
    fn clone(&self) -> Self {
        self.0.set(self.0.get() + 1);
        Self(Rc::clone(&self.0))
    }
}

/// Counts the messages that it received.
#[derive(Default)]
struct Receiver {
    received: usize,
}

impl Ui for Receiver {
    type Msg = Counted;

    fn update(&mut self, _: Counted) {
        self.received += 1;
    }

    fn view(&self) -> Element<Counted> {
        Element::label("")
    }
}

#[test]
fn a_message_is_copied_only_when_it_is_sent_and_can_come_again() {
    let copies = Rc::new(Cell::new(0));
    let msg = || Counted(Rc::clone(&copies));
    let mut stage = Stage::of(
        Application::new("Receiver", Receiver::default())
            .on_start(msg())
            .on_close(msg())
            .shortcut("Ctrl+S", msg()),
    );
    let mut counts = |event: PlatformEvent| {
        stage.send(event);
        (stage.state().received, copies.get())
    };
    let key = |text, state| PlatformEvent::key(character(text), state, false, CTRL);

    assert_eq!(counts(resized(WINDOW)), (1, 0), "the start message");
    for event in [
        resized(Size::new(500.0, 300.0)),
        PlatformEvent::Woken,
        key("x", ButtonState::Pressed),
        key("x", ButtonState::Released),
    ] {
        assert_eq!(counts(event.clone()), (1, 0), "{event:?}");
    }
    assert_eq!(counts(PlatformEvent::CloseRequested), (2, 1));
    assert_eq!(counts(PlatformEvent::CloseRequested), (3, 2));
    assert_eq!(counts(key("s", ButtonState::Pressed)), (4, 3));
}

// --- Failures -----------------------------------------------------------------------------------------------------

#[test]
fn a_rejected_view_is_reported_once() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    assert_eq!(texts(&reports), [""; 0]);

    stage.state().duplicate = Some("k");
    stage.send(PlatformEvent::RedrawRequested);
    assert_eq!(texts(&reports), [DUPLICATE_K]);
    assert!(matches!(
        reports.borrow()[0],
        Error::View(UiError::Reconcile(_))
    ));

    // The view is still rejected, at more frames and at events without one.
    stage.rebuild().rebuild();
    stage.send(PlatformEvent::Woken);
    stage.deliver(PlatformEvent::PointerMoved {
        position: Point::new(1.0, 1.0),
    });
    assert_eq!(texts(&reports), [DUPLICATE_K]);
    assert!(!stage.window.host.exited());
}

#[test]
fn a_failure_after_a_good_frame_is_reported_again() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    for duplicate in [Some("k"), None, Some("k")] {
        stage.state().duplicate = duplicate;
        stage.send(PlatformEvent::RedrawRequested);
    }
    assert_eq!(texts(&reports), [DUPLICATE_K, DUPLICATE_K]);
}

#[test]
fn a_different_failure_is_reported_without_a_good_frame_between() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    for duplicate in ["k", "other"] {
        stage.state().duplicate = Some(duplicate);
        stage.send(PlatformEvent::RedrawRequested);
    }
    let other = DUPLICATE_K.replace("`k`", "`other`");
    assert_eq!(texts(&reports), [DUPLICATE_K, &other]);
}

/// NaN is not equal to itself, so comparing the errors alone would report this at every event.
#[test]
fn an_invalid_window_size_is_reported_once() {
    let (mut stage, reports) = reporting(form());
    stage.send(resized(Size::new(f32::NAN, 300.0)));
    stage.rebuild().rebuild();
    assert_eq!(
        texts(&reports),
        ["the window size NaN x 300 is not valid; the window keeps the last good frame"]
    );
    assert!(matches!(
        reports.borrow()[0],
        Error::View(UiError::Layout(LayoutError::InvalidViewport(_)))
    ));
}

/// A virtual list whose `key_of` can disagree with the keys of its rows.
struct Log {
    mismatched: bool,
}

impl Ui for Log {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        let mismatched = self.mismatched;
        let list = VirtualList::new(
            3,
            RowHeight::Fixed(28.0),
            move |row| format!("{row}-{}", mismatched && row == 1).into(),
            |row| VirtualRow::Item {
                item: ListItem::new(format!("{row}-false"), "line", ()),
                header: None,
            },
        );
        Element::scroll_view(vec![Element::virtual_list(list).with_key("lines")]).fill()
    }
}

#[test]
fn a_key_of_that_differs_from_its_row_is_reported_in_english() {
    let (mut stage, reports) = reporting(Application::new("Log", Log { mismatched: false }));
    stage.open();
    assert_eq!(texts(&reports), [""; 0]);

    stage.state().mismatched = true;
    stage.send(PlatformEvent::RedrawRequested);
    assert_eq!(
        texts(&reports),
        [
            "in a virtual list, `key_of(1)` differs from the key of `row(1)`; the window keeps the last good frame or \
          leaves rows of the list empty"
        ]
    );
}

/// A virtual list in a row of another one, which macon-ui leaves empty while it draws the rest.
struct Nested;

impl Ui for Nested {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        const HEIGHT: RowHeight = RowHeight::Estimated(28.0);
        let outer = VirtualList::new(
            1,
            HEIGHT,
            |_| "row".into(),
            |_| {
                let row = |_| VirtualRow::content("row", Element::label("in"));
                let inner = VirtualList::new(1, HEIGHT, |_| "row".into(), row);
                VirtualRow::content("row", Element::virtual_list(inner))
            },
        );
        Element::scroll_view(vec![Element::virtual_list(outer).with_key("outer")]).fill()
    }
}

#[test]
fn a_virtual_list_inside_a_row_of_another_is_reported_once() {
    let (mut stage, reports) = reporting(Application::new("Nested", Nested));
    stage.open().rebuild().rebuild();
    let reports = reports.borrow();
    assert!(
        matches!(
            reports[..],
            [Error::View(UiError::VirtualList(
                VirtualListError::Nested { .. }
            ))]
        ),
        "{reports:?}"
    );
}

/// Two canvases that hand the focus to each other for ever, which macon-ui stops after some rounds.
struct PingPong;

impl Ui for PingPong {
    type Msg = &'static str;

    fn update(&mut self, _: &'static str) {}

    fn view(&self) -> Element<&'static str> {
        let canvas = |key: &'static str, other: &'static str| {
            let canvas = Canvas::new(|_| DisplayList::new())
                .focusable(true)
                .on_event(move |event| (event == CanvasEvent::FocusGained).then_some(other));
            Element::canvas(canvas).fill().with_key(key)
        };
        Element::column(vec![canvas("a", "b"), canvas("b", "a")]).fill()
    }

    fn on_message(&mut self, other: &'static str, cx: &mut UiCx<'_>) {
        cx.focus(&WidgetId::from_keys([other]));
    }
}

#[test]
fn a_focus_loop_is_reported_once() {
    let (mut stage, reports) = reporting(Application::new("Ping pong", PingPong));
    stage.deliver(resized(WINDOW));
    stage.deliver(PlatformEvent::RedrawRequested);
    assert_eq!(*reports.borrow(), []);
    let tab = |state| {
        PlatformEvent::key(
            Key::Named(NamedKey::Tab),
            state,
            false,
            Modifiers::default(),
        )
    };
    stage.deliver(tab(ButtonState::Pressed));
    assert!(stage.driver.ui.settle_error().is_some(), "no focus loop");
    stage.deliver(tab(ButtonState::Released));
    assert!(stage.driver.ui.settle_error().is_some(), "no focus loop");
    assert!(
        matches!(
            reports.borrow()[..],
            [Error::View(UiError::SettleLimit { .. })]
        ),
        "{reports:?}"
    );
    assert_eq!(
        texts(&reports),
        [
            "`Ui::on_message` keeps moving the focus between canvases; macon-ui stopped after 8 rounds"
        ]
    );
}

#[test]
fn a_gpu_error_is_reported_once_and_the_application_keeps_running() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    let lost = || engine::Error::Device("lost".to_owned());
    // The engine sends `Frame` right after the frame, and nothing after a frame without a problem.
    let failed = |stage: &mut Stage<Runner<Form>>| {
        stage.send(PlatformEvent::RedrawRequested);
        stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(lost())));
    };
    failed(&mut stage);
    assert_eq!(*reports.borrow(), [Error::Platform(lost())]);
    failed(&mut stage);
    failed(&mut stage);
    assert_eq!(reports.borrow().len(), 1, "reported at every frame");
    assert!(!stage.window.host.exited());

    stage.send(PlatformEvent::RedrawRequested);
    failed(&mut stage);
    assert_eq!(reports.borrow().len(), 2, "not reported after a good frame");
}

/// The engine sends this instead of a GPU error for a frame that runs out of GPU memory, also when it then fails
/// validation.
#[test]
fn a_frame_with_exhausted_resources_is_reported_once() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    let exhausted = |stage: &mut Stage<Runner<Form>>| {
        stage.send(PlatformEvent::RedrawRequested);
        stage.send(PlatformEvent::Frame(FrameOutcome::ResourceExhausted));
    };
    exhausted(&mut stage);
    assert_eq!(*reports.borrow(), [Error::ResourceExhausted]);
    assert_eq!(
        texts(&reports),
        ["a frame ran out of GPU memory or did not fit the resource limits"]
    );
    exhausted(&mut stage);
    exhausted(&mut stage);
    assert_eq!(reports.borrow().len(), 1, "reported at every frame");
    assert!(!stage.window.host.exited());

    stage.send(PlatformEvent::RedrawRequested);
    exhausted(&mut stage);
    assert_eq!(reports.borrow().len(), 2, "not reported after a good frame");
}

/// The engine is silent after a good frame, and also when it tries a refused frame again. The two look the same here, so
/// one long shortage can be reported twice. The other way round a new shortage would be lost.
#[test]
fn exhausted_resources_after_silent_frames_are_reported_again() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    let exhausted = PlatformEvent::Frame(FrameOutcome::ResourceExhausted);
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(exhausted.clone());
    for _ in 0..2 {
        stage.send(PlatformEvent::RedrawRequested);
    }
    assert_eq!(reports.borrow().len(), 1, "reported without an outcome");
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(exhausted);
    assert_eq!(reports.borrow().len(), 2, "a new shortage is lost");
}

/// The engine repeats an error after a frame that was not drawn well: one from a resize waits for the retried frame,
/// and a lost device is noticed again when a hidden window comes back.
#[test]
fn only_a_good_frame_ends_a_gpu_error() {
    let lost = || engine::Error::Device("lost".to_owned());
    for outcome in [
        FrameOutcome::NeedsRetry(engine::RetryReason::SurfaceReconfigured),
        FrameOutcome::ResourceExhausted,
        FrameOutcome::Success { presented: false },
    ] {
        let (mut stage, reports) = reporting(form());
        stage.open();
        for outcome in [
            FrameOutcome::GpuError(lost()),
            outcome.clone(),
            outcome.clone(),
            FrameOutcome::GpuError(lost()),
        ] {
            stage.send(PlatformEvent::RedrawRequested);
            stage.send(PlatformEvent::Frame(outcome));
        }
        // Exhausted resources are a failure of their own, reported once, and do not end the GPU error.
        let own = usize::from(outcome == FrameOutcome::ResourceExhausted);
        assert_eq!(reports.borrow().len(), 1 + own, "after {outcome:?}");
        assert_eq!(reports.borrow()[0], Error::Platform(lost()));
    }
}

/// The engine reports the loss in a frame, tries to replace the device and, when it stops trying, says so once. An
/// application that only has `on_error` must hear of that too, and apart from the loss. A window that is focused or shown
/// again gets one more attempt, so the device can come back and be given up again.
#[test]
fn giving_up_on_the_gpu_is_reported_apart_from_the_loss() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    let lost = || engine::Error::DeviceLost("gone".to_owned());
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(lost())));
    stage.send(PlatformEvent::GpuUnavailable(lost()));
    assert_eq!(reports.borrow().len(), 2, "{reports:?}");
    assert_eq!(reports.borrow()[1], Error::GpuUnavailable(lost()));
    assert!(!stage.window.host.exited());

    stage.send(PlatformEvent::GpuRestored);
    stage.send(PlatformEvent::GpuUnavailable(lost()));
    assert_eq!(reports.borrow().len(), 3, "{reports:?}");
}

/// The engine replaces a lost device and says so. A loss it notices outside a frame comes with no `RedrawRequested`,
/// so an application that stayed idle after one frame on the new device has nothing else that ends the old error.
#[test]
fn a_loss_of_the_new_device_is_reported_again() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    let lost = || engine::Error::DeviceLost("gone".to_owned());
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(lost())));
    stage.send(PlatformEvent::GpuRestored);
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(lost())));
    assert_eq!(*reports.borrow(), [lost(), lost()].map(Error::Platform));
}

/// The text of a surface error counts the failed frames, so comparing the errors alone would report every one.
#[test]
fn an_unusable_surface_is_reported_once() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    for failed in 3..6 {
        let text = format!("surface unusable after {failed} failed frames: timeout");
        stage.send(PlatformEvent::RedrawRequested);
        stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(
            engine::Error::Surface(text),
        )));
    }
    assert_eq!(
        texts(&reports),
        ["surface: surface unusable after 3 failed frames: timeout"]
    );

    // A different error is a failure of its own.
    let lost = engine::Error::Device("lost".to_owned());
    stage.send(PlatformEvent::RedrawRequested);
    stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(lost.clone())));
    assert_eq!(reports.borrow()[1..], [Error::Platform(lost)]);
}

#[test]
fn other_outcomes_of_a_frame_are_not_errors() {
    let (mut stage, reports) = reporting(form());
    stage.open();
    for outcome in [
        FrameOutcome::Success { presented: false },
        FrameOutcome::NeedsRetry(engine::RetryReason::AtlasReset),
    ] {
        stage.send(PlatformEvent::Frame(outcome));
    }
    assert_eq!(*reports.borrow(), []);
}

#[test]
fn the_text_of_a_platform_error_is_the_text_of_the_engine() {
    let error = Error::Platform(engine::Error::NoAdapter("none".to_owned()));
    assert_eq!(error.to_string(), "no suitable GPU adapter: none");
}

/// What a child process may need on a busy machine.
const CHILD_LIMIT: Duration = Duration::from_secs(60);

/// Reads `pipe` to its end while the process at the other end runs: one that fills a pipe waits for a reader.
fn read(mut pipe: impl Read + Send + 'static) -> JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).expect("a readable pipe");
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// A process that runs one test of this binary, where [`in_child`] does the work. Its standard input stays open and
/// empty until it ended.
struct TestProcess {
    child: Child,
    marker: String,
    stdout: Option<JoinHandle<String>>,
    /// None when standard error goes somewhere else.
    stderr: Option<JoinHandle<String>>,
}

impl TestProcess {
    fn start(name: &str, stderr: Stdio) -> Self {
        let marker = format!("{CHILD}{}", std::process::id());
        let binary = std::env::current_exe().expect("the path of the test binary");
        let mut child = Command::new(binary)
            // The marker is a second filter, which no test matches.
            .args(["--exact", &format!("app::tests::{name}"), &marker])
            .arg("--nocapture")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .expect("the test binary starts");
        Self {
            stdout: child.stdout.take().map(read),
            stderr: child.stderr.take().map(read),
            child,
            marker,
        }
    }

    /// What the process wrote to standard error. An error when it had to be stopped, or when not exactly the one test
    /// ran, did its work and passed.
    ///
    /// The state of the process decides, not the clock: one that ended was in time, even when this thread sees it only
    /// after `limit`. One that still runs after `limit` is stopped.
    fn finish(mut self, limit: Duration) -> Result<String, String> {
        let deadline = Instant::now() + limit;
        let stopped = loop {
            // Read before the state, so a process that is stopped was still running after `limit`.
            let late = Instant::now() >= deadline;
            let state = self.child.try_wait().expect("the state of the child");
            if state.is_some() {
                break false;
            }
            if late {
                self.child.kill().expect("the child can be stopped");
                break true;
            }
            thread::sleep(Duration::from_millis(5));
        };

        let status = self.child.wait().expect("the end of the child");
        let [stdout, stderr] = [self.stdout, self.stderr].map(|reader| {
            reader.map_or_else(String::new, |reader| reader.join().expect("the output"))
        });
        let one_test_worked = stdout.lines().any(|line| line == "running 1 test")
            && stdout.contains("test result: ok. 1 passed; 0 failed;")
            && stdout.contains(&self.marker);
        if !stopped && status.success() && one_test_worked {
            return Ok(stderr);
        }
        let end = if stopped { "stopped" } else { "ended" };
        Err(format!("{end}, {status}\n{stdout}\n{stderr}"))
    }
}

/// Runs the test `name` in a [`TestProcess`] that gets as much time as it may need.
fn run_child(name: &str, stderr: Stdio) -> Result<String, String> {
    TestProcess::start(name, stderr).finish(CHILD_LIMIT)
}

/// With the id of the parent, the argument that tells a process that it is a child. Not an environment variable: one
/// that is set already would turn the tests themselves into children, which check nothing.
const CHILD: &str = "child-of-process-";

/// Does the work of a child, if this process is one, and confirms it to the parent.
fn in_child(work: fn()) -> bool {
    let marker = std::env::args().find(|argument| argument.starts_with(CHILD));
    if let Some(marker) = &marker {
        work();
        println!("{marker}");
    }
    marker.is_some()
}

/// Waits for input, which never comes: a parent that works stops this process. `CHILD_LIMIT` is for one that does not,
/// so that its test fails instead of running for ever.
fn wait_for_input() {
    thread::spawn(|| {
        thread::sleep(CHILD_LIMIT);
        std::process::exit(1);
    });
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[test]
fn a_child_that_does_not_finish_its_work_is_an_error() {
    if in_child(wait_for_input) {
        return;
    }
    let name = "a_child_that_does_not_finish_its_work_is_an_error";
    let child = TestProcess::start(name, Stdio::piped());
    let late = child.finish(Duration::from_millis(100));
    // Without the marker: the process did not get to the end of its work before it was stopped.
    assert!(
        late.as_ref()
            .is_err_and(|e| e.starts_with("stopped") && !e.contains(CHILD)),
        "{late:?}"
    );
    // The test binary ends with success when no test has the name.
    let missing = run_child("no_such_test", Stdio::piped());
    assert!(
        missing.as_ref().is_err_and(|e| e.starts_with("ended")),
        "{missing:?}"
    );
}

/// The parent may get no time to look at the child until the limit is over.
#[test]
fn a_child_that_ended_is_in_time_however_late_it_is_seen() {
    if in_child(|| {}) {
        return;
    }
    let name = "a_child_that_ended_is_in_time_however_late_it_is_seen";
    let mut process = TestProcess::start(name, Stdio::piped());
    process.child.wait().expect("the end of the child");
    // With a limit of zero, the first look at the child comes after the limit.
    assert_eq!(process.finish(Duration::ZERO), Ok(String::new()));
}

/// More than a pipe holds. Without privileges that is at most 1 MiB on Linux, and less on Windows.
const MUCH: usize = 2 << 20;

#[test]
fn a_child_that_fills_its_pipes_finishes() {
    let much = || {
        println!("{}", "x".repeat(MUCH));
        eprint!("{}", "x".repeat(MUCH));
    };
    if in_child(much) {
        return;
    }
    let name = "a_child_that_fills_its_pipes_finishes";
    let stderr = run_child(name, Stdio::piped());
    let start = |error: String| error.chars().take(100).collect::<String>();
    assert_eq!(stderr.map(|text| text.len()).map_err(start), Ok(MUCH));
}

/// Two failures of an application that does not call `on_error`.
fn fail_twice() {
    let mut stage = Stage::of(form());
    stage.open();
    for duplicate in [Some("k"), None, Some("k")] {
        stage.state().duplicate = duplicate;
        stage.rebuild().rebuild();
    }
}

#[test]
fn failures_go_to_standard_error_by_default() {
    if in_child(fail_twice) {
        return;
    }
    let name = "failures_go_to_standard_error_by_default";
    let stderr = run_child(name, Stdio::piped());
    let lines = format!("macon: {DUPLICATE_K}\n").repeat(2);
    assert_eq!(stderr, Ok(lines));
}

/// Failures with line breaks in their texts, one from the application and one from the engine.
fn fail_with_line_breaks() {
    let mut stage = Stage::of(form());
    stage.open();
    stage.state().duplicate = Some("a\r\nb");
    stage.send(PlatformEvent::RedrawRequested);
    let error = engine::Error::Surface("timeout\nlost\r".to_owned());
    stage.send(PlatformEvent::Frame(FrameOutcome::GpuError(error)));
}

#[test]
fn a_default_report_is_one_line() {
    if in_child(fail_with_line_breaks) {
        return;
    }
    let stderr = run_child("a_default_report_is_one_line", Stdio::piped());
    let view = DUPLICATE_K.replace("`k`", r"`a\r\nb`");
    let lines = format!("macon: {view}\nmacon: surface: timeout\\nlost\\r\n");
    assert_eq!(stderr, Ok(lines));
}

/// A windowed program may have no usable standard error.
#[cfg(target_os = "linux")]
#[test]
fn a_standard_error_that_cannot_be_written_is_ignored() {
    if in_child(fail_twice) {
        return;
    }
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let name = "a_standard_error_that_cannot_be_written_is_ignored";
    let ended = run_child(name, full.into());
    assert_eq!(ended, Ok(String::new()));
}

// --- The examples -------------------------------------------------------------------------------------------------

/// `tests/examples.rs` tests the rest of the examples. Here it is what `Application` adds to them.
#[test]
fn the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes() {
    let save = |stage: &mut Stage<Runner<form_example::Form>>| {
        // The engine finds no text in Ctrl with a letter.
        stage.chord(character("s"), CTRL);
    };
    let mut stage = Stage::of(form_example::application());
    stage.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    assert_eq!(stage.window.titles, ["Ada *"]);
    save(&mut stage);
    assert_eq!(stage.window.titles, ["Ada *", "Ada"]);
    assert!(!stage.state().unsaved, "not saved");
    assert_eq!(stage.state().name, "Ada", "the shortcut typed a letter");

    stage.type_text("!").send(PlatformEvent::CloseRequested);
    assert!(!stage.window.host.exited(), "the changes are lost");
    assert!(stage.state().asking, "no question");
    save(&mut stage);
    assert!(!stage.state().asking, "still asks after saving");
    stage.send(PlatformEvent::CloseRequested);
    assert!(stage.window.host.exited(), "nothing to lose, still open");
}

/// A minimized window draws no frame, so the question is only in the title. `deliver` draws none either.
#[test]
fn the_titles_of_the_form_and_the_header_example_ask_while_the_window_draws_no_frames() {
    let mut form = Stage::of(form_example::application());
    form.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    form.deliver(PlatformEvent::CloseRequested);
    assert_eq!(
        form.window.titles,
        ["Ada *", "Discard the changes? - Ada *"]
    );
    form.chord(character("s"), CTRL);
    assert_eq!(form.window.titles.last().unwrap(), "Ada");

    let mut header = Stage::of(header_example::application());
    header.open().state().unsaved = true;
    header.deliver(PlatformEvent::CloseRequested);
    assert_eq!(header.window.titles, ["Discard the changes? - Header"]);
}

#[test]
fn the_header_example_opens_a_window_without_the_title_bar_of_the_system() {
    let (config, _) = parts(header_example::application());
    assert_eq!(config.title, "Header");
    assert_eq!(config.size, Size::new(640.0, 400.0));
    assert_eq!(config.frame, WindowFrame::Custom);
}

/// The button in the title bar and the request of the system end in the same message.
#[test]
fn both_ways_to_close_the_header_example_ask_about_changes() {
    type Header = Stage<Runner<header_example::Header>>;
    type Close = fn(&mut Header);
    fn click(stage: &mut Header, path: &[&str]) {
        let id = WidgetId::from_keys(path.iter().copied());
        let node = stage.driver.ui.layout().get(&id);
        let rect = node.unwrap_or_else(|| panic!("no widget {path:?}")).rect;
        let middle = Point::new(
            rect.origin.x + rect.size.width / 2.0,
            rect.origin.y + rect.size.height / 2.0,
        );
        for event in pointer(middle) {
            stage.send(event);
        }
    }
    let ways: [(&str, Close); 2] = [
        ("the button", |stage| {
            click(stage, &["title-bar", "buttons", "close"]);
        }),
        ("the system", |stage| {
            stage.send(PlatformEvent::CloseRequested);
        }),
    ];
    for (way, close) in ways {
        let mut stage = Stage::of(header_example::application());
        close(stage.open());
        assert!(stage.window.host.exited(), "{way}: nothing to lose");

        let mut stage = Stage::of(header_example::application());
        click(stage.open(), &["content", "edit"]);
        assert!(stage.state().unsaved);
        close(&mut stage);
        assert!(!stage.window.host.exited(), "{way}: the changes are lost");
        let painted = dump_display_list(stage.painted.as_ref().expect("a frame"));
        assert!(painted.contains("Discard the changes?"), "{way}");
        click(&mut stage, &["content", "keep"]);
        assert!(!stage.state().asking && !stage.window.host.exited());

        // It asks again, and the answer closes the window.
        close(&mut stage);
        assert!(stage.state().asking && !stage.window.host.exited(), "{way}");
        click(&mut stage, &["content", "discard"]);
        assert!(stage.window.host.exited(), "{way}: not discarded");
    }
}

fn window_example() -> Application<window_example::Window> {
    window_example::application().expect("a valid icon")
}

#[test]
fn the_window_example_opens_with_a_minimum_and_an_icon() {
    let (config, _) = parts(window_example());
    assert_eq!(config.min_size, Some(Size::new(320.0, 200.0)));
    let icon = config.icon.expect("an icon");
    assert_eq!((icon.width(), icon.height()), (64, 64));
    let pixel = |x: usize, y: usize| &icon.rgba()[(y * 64 + x) * 4..][..4];
    assert_eq!(pixel(0, 0), [0; 4], "the corner is not transparent");
    assert_eq!(pixel(32, 32), [11, 110, 79, 255]);
}

/// The first view already has the theme of the system, and a change paints the same as a start in that mode.
#[test]
fn the_window_example_follows_the_theme_of_the_system() {
    let start = |system| {
        let mut stage = Stage::of(window_example());
        stage.window.host.set_system_theme(system);
        stage.deliver(resized(WINDOW));
        stage.deliver(PlatformEvent::RedrawRequested);
        stage
    };
    let shown = |stage: &Stage<Runner<window_example::Window>>| {
        let theme = stage.driver.ui.app().theme();
        (theme, stage.painted.clone().expect("a frame"))
    };
    let light = shown(&start(Some(SystemTheme::Light)));
    let dark = shown(&start(Some(SystemTheme::Dark)));
    assert_eq!(light.0, Theme::light());
    assert_eq!(dark.0, Theme::dark());
    assert_ne!(light.1, dark.1, "the first frame ignores the theme");

    let mut stage = start(None);
    assert_eq!(shown(&stage).0, Theme::light(), "no answer is not dark");
    for (theme, expected) in [
        (SystemTheme::Dark, &dark),
        (SystemTheme::Light, &light),
        (SystemTheme::Dark, &dark),
    ] {
        stage.send(PlatformEvent::SystemThemeChanged { theme });
        assert!(shown(&stage) == *expected, "after a change to {theme:?}");
    }
}

/// Keeps what `UiCx::system_theme` said in the start message.
#[derive(Default)]
struct AsksAtStart(Option<SystemTheme>);

impl Ui for AsksAtStart {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        self.0 = cx.system_theme();
    }

    fn view(&self) -> Element<()> {
        Element::label("theme")
    }
}

#[test]
fn the_start_message_can_read_the_theme_of_the_system() {
    let mut stage = Stage::of(Application::new("Asks", AsksAtStart::default()).on_start(()));
    stage.window.host.set_system_theme(Some(SystemTheme::Dark));
    stage.open();
    assert_eq!(stage.state().0, Some(SystemTheme::Dark));
}

#[test]
fn the_screens_example_has_a_shortcut_for_each_screen_and_for_the_theme() {
    use screens_example::Screen::{Home, Settings};
    let mut stage = Stage::of(screens_example::application());
    stage.open();
    for (text, screen) in [("2", Settings), ("1", Home), ("2", Settings)] {
        stage.chord(character(text), CTRL);
        assert_eq!(stage.state().screen, screen, "after Ctrl+{text}");
    }
    stage.key(Key::Named(NamedKey::F2));
    assert!(stage.state().dark, "F2 changed nothing");
    assert_eq!(stage.state().screen, Settings);
}

#[test]
fn the_workspace_example_has_a_shortcut_to_save_reset_and_load_the_layout() {
    use crate::widgets::DockAction::Close;
    let application = workspace_example::application().expect("the first layout");
    let mut stage = Stage::of(application);
    stage.open();
    let first = stage.state().tree.to_spec();
    let close = workspace_example::Msg::Dock(Close("build".into()));
    stage.state().update(close);
    let changed = stage.state().tree.to_spec();
    assert_ne!(changed, first);

    stage.chord(character("s"), CTRL);
    stage.chord(character("r"), CTRL);
    assert_eq!(stage.state().tree.to_spec(), first, "after Ctrl+R");
    stage.chord(character("l"), CTRL);
    assert_eq!(stage.state().tree.to_spec(), changed, "after Ctrl+L");
}

// --- The clipboard ------------------------------------------------------------------------------------------------

// macon-ui has the rules of the clipboard and tests them. These tests check that the facade passes the keys and the
// answers on, and gives macon-ui the clipboard of the window.

/// The form example, with the focus in its name field.
fn form_example_in_the_name_field() -> Stage<Runner<form_example::Form>> {
    let mut stage = Stage::of(form_example::application());
    stage.open().key(Key::Named(NamedKey::Tab));
    stage
}

#[test]
fn the_form_example_copies_cuts_and_pastes_through_the_facade() {
    let mut stage = form_example_in_the_name_field();
    stage.type_text("Ada");
    stage
        .chord(character("a"), CTRL)
        .chord(character("c"), CTRL);
    assert_eq!(stage.window.host.clipboard(), Some("Ada"), "not copied");
    assert_eq!(stage.state().name, "Ada", "the copy changed the field");

    // The notes are a `TextArea`.
    stage.key(Key::Named(NamedKey::Tab));
    stage
        .chord(character("v"), CTRL)
        .chord(character("v"), CTRL);
    assert_eq!(stage.state().notes, "AdaAda", "not pasted");

    stage
        .chord(character("a"), CTRL)
        .chord(character("x"), CTRL);
    assert_eq!(stage.state().notes, "", "the cut deleted nothing");
    assert_eq!(stage.window.host.clipboard(), Some("AdaAda"), "not cut");
    assert_eq!(
        stage.window.titles.last().map(String::as_str),
        Some("Ada *")
    );
}

/// macon-ui deletes the text of a cut only when it reads back what it wrote, in the same event. The runner has to give
/// it the answer for that.
#[test]
fn a_cut_in_the_form_example_deletes_only_what_the_clipboard_took() {
    let mut stage = form_example_in_the_name_field();
    stage.type_text("Ada").chord(character("a"), CTRL);
    stage.window.host.put_clipboard("Grace");
    // The system drops the write and says nothing.
    stage
        .window
        .host
        .set_clipboard_write(FakeClipboardWrite::Ignore);
    stage.chord(character("x"), CTRL);
    assert_eq!(
        stage.state().name,
        "Ada",
        "deleted what the clipboard does not have"
    );
    assert_eq!(stage.window.host.clipboard(), Some("Grace"));

    stage
        .window
        .host
        .set_clipboard_write(FakeClipboardWrite::Store);
    stage.window.host.set_clipboard_available(false);
    stage.chord(character("x"), CTRL);
    assert_eq!(stage.state().name, "Ada", "deleted without a clipboard");

    stage.window.host.set_clipboard_available(true);
    stage.chord(character("x"), CTRL);
    assert_eq!(stage.state().name, "", "the cut deleted nothing");
    assert_eq!(stage.window.host.clipboard(), Some("Ada"));
}

/// Pasted text takes the way of typed text, through the filter of each field.
#[test]
fn text_pasted_into_the_form_example_is_what_typing_it_gives() {
    let text = "Ada\tLovelace\r\nByron";
    let enter = |stage: &mut Stage<Runner<form_example::Form>>, paste: bool| {
        if paste {
            stage.window.host.put_clipboard(text);
            stage.chord(character("v"), CTRL);
        } else {
            stage.type_text(text);
        }
    };
    let fill = |paste: bool| {
        let mut stage = form_example_in_the_name_field();
        enter(&mut stage, paste);
        stage.key(Key::Named(NamedKey::Tab));
        enter(&mut stage, paste);
        (stage.state().name.clone(), stage.state().notes.clone())
    };
    let (name, notes) = fill(true);
    assert_eq!((name.clone(), notes.clone()), fill(false));
    assert!(
        !name.contains('\n') && notes.contains('\n'),
        "{name:?}, {notes:?}"
    );
}

#[test]
fn text_over_the_limit_of_the_clipboard_is_not_pasted_into_the_form_example() {
    let mut stage = form_example_in_the_name_field();
    stage
        .window
        .host
        .put_clipboard("x".repeat(MAX_CLIPBOARD_TEXT_BYTES + 1));
    stage.chord(character("v"), CTRL);
    assert_eq!(stage.state().name, "", "pasted");
    assert!(!stage.state().unsaved);
}

/// The application's shortcuts come before the field with the focus, also for a key of the clipboard.
#[test]
fn a_shortcut_on_a_key_of_the_clipboard_takes_it_from_the_text_fields() {
    let application = form_example::application().shortcut("Ctrl+V", form_example::Msg::Save);
    let mut stage = Stage::of(application);
    stage.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    stage.window.host.put_clipboard("Grace");
    stage.chord(character("v"), CTRL);
    assert!(!stage.state().unsaved, "the shortcut did not save");
    assert_eq!(stage.state().name, "Ada", "the field pasted as well");
}

#[derive(Clone)]
enum Clip {
    Copy,
    Read,
}

/// An application that uses the clipboard itself, through `UiCx`.
#[derive(Default)]
struct Clipper {
    copied: Vec<Result<(), ClipboardError>>,
    answers: Vec<Result<String, ClipboardError>>,
}

impl Ui for Clipper {
    type Msg = Clip;

    fn update(&mut self, _: Clip) {}

    fn view(&self) -> Element<Clip> {
        Element::label("clipboard")
    }

    fn on_message(&mut self, clip: Clip, cx: &mut UiCx<'_>) {
        match clip {
            Clip::Copy => self.copied.push(cx.set_clipboard_text("Grace")),
            Clip::Read => cx.request_clipboard_text(),
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, _: &mut UiCx<'_>) -> EventFlow {
        if let PlatformEvent::ClipboardText(answer) = event {
            self.answers.push(answer.clone());
        }
        EventFlow::Continue
    }
}

/// The message of a shortcut is sent while its key is handled, so it may read the clipboard. The start and close
/// messages are not sent during a key or a click, and the engine refuses to read then.
#[test]
fn application_code_uses_the_clipboard_through_the_context() {
    use ClipboardError::NotAllowed;
    let application = Application::new("Clipper", Clipper::default())
        .shortcut("Ctrl+Shift+C", Clip::Copy)
        .shortcut("Ctrl+Shift+V", Clip::Read)
        .on_start(Clip::Read)
        .on_close(Clip::Read);
    let mut stage = Stage::of(application);
    stage.open();
    assert_eq!(stage.state().answers, [Err(NotAllowed)]);

    stage.window.host.put_clipboard("Ada");
    stage.chord(character("v"), CTRL_SHIFT);
    stage.chord(character("c"), CTRL_SHIFT);
    assert_eq!(stage.state().copied, [Ok(())]);
    assert_eq!(stage.window.host.clipboard(), Some("Grace"));
    stage
        .chord(character("v"), CTRL_SHIFT)
        .send(PlatformEvent::CloseRequested);
    let expected = [
        Err(NotAllowed),
        Ok("Ada".to_owned()),
        Ok("Grace".to_owned()),
        Err(NotAllowed),
    ];
    assert_eq!(stage.state().answers, expected);
}

// --- The engine ---------------------------------------------------------------------------------------------------

/// For a test whose machine lacks something it needs: fails when `MACON_REQUIRE_GPU` is set, and else says why the test
/// is skipped.
fn skip(missing: &str, reason: &str) {
    let required = std::env::var_os("MACON_REQUIRE_GPU").is_some();
    assert!(!required, "MACON_REQUIRE_GPU is set, but: {reason}");
    println!("SKIPPED: {missing} ({reason})");
}

/// The real event loop and `Context` of the engine, without a window and without drawing. It measures text with the
/// fonts of the system, so it is skipped on a machine that has none, unless `MACON_REQUIRE_GPU` is set.
#[test]
fn the_runner_runs_on_the_event_loop_of_the_engine() {
    let titles = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&titles);
    let (_, mut runner) = parts(form().title(move |form| {
        let title = name_in_title(form);
        log.borrow_mut().push(title.clone());
        title
    }));
    runner.ui = runner.ui.with_draw(false);

    let at = Duration::from_millis;
    let tab = PlatformEvent::key(
        Key::Named(NamedKey::Tab),
        ButtonState::Pressed,
        false,
        Modifiers::default(),
    );
    let script = InputScript::new()
        .with(at(100), tab)
        .and_then(|script| script.with(at(200), PlatformEvent::TextInput("Ada".to_owned())))
        .and_then(|script| script.with(at(300), PlatformEvent::CloseRequested))
        .expect("a valid script");
    // Without a duration, only the exit of the application ends the loop.
    let config = HeadlessConfig::new(WINDOW)
        .with_time(TimeMode::Virtual)
        .with_max_events(1000);
    let ended = HeadlessRunner::new(config)
        .with_script(script)
        .run(runner, |_| {});
    if let Err(engine::Error::Font(reason)) = &ended {
        skip("no system fonts", reason);
        return;
    }
    assert_eq!(ended, Ok(()));
    let titles = titles.borrow();
    assert_eq!(titles.first().map(String::as_str), Some("Form: "));
    assert_eq!(titles.last().map(String::as_str), Some("Form: Ada"));
}

/// Start, typing, a shortcut, the close request and the exit, on the event loop of the engine. Skipped like the test
/// above.
#[test]
fn messages_of_the_facade_arrive_on_the_event_loop_of_the_engine() {
    let received = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&received);
    let application = editor()
        .shortcut("Ctrl+S", Order::Save)
        .shortcut("Ctrl+Q", Order::Quit)
        .on_start(Order::Start)
        .on_close(Order::Close)
        .title(move |editor| {
            log.borrow_mut().clone_from(&editor.received);
            String::new()
        });
    let (_, mut runner) = parts(application);
    runner.ui = runner.ui.with_draw(false);

    let at = Duration::from_millis;
    let ctrl = |text| PlatformEvent::key(character(text), ButtonState::Pressed, false, CTRL);
    let script = [
        (100, PlatformEvent::TextInput("Ada".to_owned())),
        (200, ctrl("s")),
        (300, PlatformEvent::CloseRequested),
        (400, ctrl("q")),
    ]
    .into_iter()
    .try_fold(InputScript::new(), |script, (time, event)| {
        script.with(at(time), event)
    })
    .expect("a valid script");
    let config = HeadlessConfig::new(WINDOW)
        .with_time(TimeMode::Virtual)
        .with_max_events(1000);
    let ended = HeadlessRunner::new(config)
        .with_script(script)
        .run(runner, |_| {});
    if let Err(engine::Error::Font(reason)) = &ended {
        skip("no system fonts", reason);
        return;
    }
    assert_eq!(ended, Ok(()));
    let text = Order::Text("Ada".to_owned());
    let expected = [Order::Start, text, Order::Save, Order::Close];
    assert_eq!(*received.borrow(), expected);
}

/// Loads a font for the start message, and keeps the family that each view is built with.
#[derive(Default)]
struct Branded {
    font: Option<Result<FontId, engine::Error>>,
    views: RefCell<Vec<FontFamily>>,
}

impl Ui for Branded {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        let file = include_bytes!("../../tests/fonts/MaconGallerySymbols.ttf");
        self.font = Some(cx.load_font(file.to_vec()));
    }

    fn view(&self) -> Element<()> {
        self.views.borrow_mut().push(self.theme().typography.family);
        Element::label("Text")
    }

    fn theme(&self) -> Theme {
        let mut theme = Theme::light();
        if let Some(Ok(font)) = self.font {
            theme.typography.family = FontFamily::Font(font);
        }
        theme
    }
}

/// The start message comes before the first view, so no frame has the font of the system. On the event loop of the engine,
/// whose `Context` loads the font. Skipped like the tests above.
#[test]
fn a_font_loaded_for_the_start_message_is_in_the_first_view() {
    let seen = run_on_the_engine(
        Application::new("Branded", Branded::default()).on_start(()),
        |app| (app.font.clone(), app.views.borrow().clone()),
        [],
    );
    let Some(seen) = seen else { return };
    let (font, views) = &seen[0];
    let Some(Ok(font)) = font else {
        panic!("no font: {font:?}")
    };
    assert!(!views.is_empty(), "no view was built");
    assert!(
        views
            .iter()
            .all(|family| *family == FontFamily::Font(*font)),
        "{views:?}"
    );
}

/// A runner that shows the state of its application after each event of a script. The frames and timers that the engine
/// adds are left out.
struct Watched<A: Ui, F>
where
    A::Msg: Clone,
{
    runner: Runner<A>,
    look: F,
}

impl<A: Ui, F: FnMut(&A)> App for Watched<A, F>
where
    A::Msg: Clone + 'static,
{
    fn event(&mut self, event: PlatformEvent, cx: &mut Context<'_>) {
        use PlatformEvent::{CloseRequested, FocusChanged, Key, TextInput};
        let scripted = matches!(
            event,
            Key { .. } | TextInput(_) | CloseRequested | FocusChanged(_)
        );
        self.runner.event(event, cx);
        if scripted {
            (self.look)(&self.runner.ui.app().state);
        }
    }
}

/// Runs `application` on the event loop of the engine, with an event each 100 ms. Returns what `look` sees after each
/// event, up to the one that ends the application. An application that does not end gets one more event, so the list is
/// longer than `events`. None without system fonts.
fn run_on_the_engine<A: Ui + 'static, S>(
    application: Application<A>,
    look: impl Fn(&A) -> S,
    events: impl IntoIterator<Item = PlatformEvent>,
) -> Option<Vec<S>>
where
    A::Msg: Clone + 'static,
{
    let (_, mut runner) = parts(application);
    runner.ui = runner.ui.with_draw(false);
    let mut seen = Vec::new();
    let watched = Watched {
        runner,
        look: |state: &A| seen.push(look(state)),
    };
    let script = (1..)
        .zip(
            events
                .into_iter()
                .chain([PlatformEvent::FocusChanged(true)]),
        )
        .try_fold(InputScript::new(), |script, (i, event)| {
            script.with(Duration::from_millis(100) * i, event)
        })
        .expect("a valid script");
    let config = HeadlessConfig::new(WINDOW)
        .with_time(TimeMode::Virtual)
        .with_duration(Some(Duration::from_secs(10)))
        .with_max_events(1000);
    let ended = HeadlessRunner::new(config)
        .with_script(script)
        .run(watched, |_| {});
    if let Err(engine::Error::Font(reason)) = &ended {
        skip("no system fonts", reason);
        return None;
    }
    assert_eq!(ended, Ok(()));
    Some(seen)
}

/// The window of these tests has no renderer, so the example learns at the start that it gets no texture.
#[test]
fn the_settings_example_loads_its_picture_at_the_start() {
    let mut stage = Stage::of(settings_example::application());
    assert_eq!(
        stage.state().picture,
        settings_example::Picture::Loading,
        "loaded before the start"
    );
    stage.open();
    let picture = &stage.state().picture;
    let failed = matches!(picture, settings_example::Picture::Failed(_));
    assert!(failed, "{picture:?}");
}

/// The first close request of the form opens its question, Ctrl+S saves, and the second one closes the window.
#[test]
fn the_examples_run_on_the_event_loop_of_the_engine() {
    use screens_example::Screen::{Home, Settings};

    let press = |key, modifiers| PlatformEvent::key(key, ButtonState::Pressed, false, modifiers);
    let reports = Reports::default();
    let log = || {
        let reports = Rc::clone(&reports);
        move |error: &Error| reports.borrow_mut().push(error.clone())
    };
    let form = run_on_the_engine(
        form_example::application().on_error(log()),
        |form| (form.name.clone(), form.unsaved, form.asking),
        [
            press(Key::Named(NamedKey::Tab), NONE),
            PlatformEvent::TextInput("Ada".to_owned()),
            PlatformEvent::CloseRequested,
            press(character("s"), CTRL),
            PlatformEvent::CloseRequested,
        ],
    );
    let screens = run_on_the_engine(
        screens_example::application().on_error(log()),
        |screens| (screens.screen, screens.theme() == Theme::dark()),
        [
            press(character("2"), CTRL),
            press(Key::Named(NamedKey::F2), NONE),
            press(character("1"), CTRL),
            PlatformEvent::CloseRequested,
        ],
    );
    let (Some(form), Some(screens)) = (form, screens) else {
        return;
    };
    let expected = [
        ("", false, false),
        ("Ada", true, false),
        ("Ada", true, true),
        ("Ada", false, false),
        ("Ada", false, false),
    ];
    assert_eq!(
        form,
        expected.map(|(name, unsaved, asking)| (name.to_owned(), unsaved, asking))
    );
    let expected = [
        (Settings, false),
        (Settings, true),
        (Home, true),
        (Home, true),
    ];
    assert_eq!(screens, expected);
    assert_eq!(*reports.borrow(), []);
}

/// A runner that ends the event loop when its list has tasks, and counts the wake-ups.
struct UntilImported<'a> {
    runner: Runner<todo_example::Todo>,
    woken: &'a mut usize,
    notice: &'a mut String,
}

impl App for UntilImported<'_> {
    fn event(&mut self, event: PlatformEvent, cx: &mut Context<'_>) {
        *self.woken += usize::from(event == PlatformEvent::Woken);
        self.runner.event(event, cx);
        let state = &self.runner.ui.app().state;
        if !state.tasks.is_empty() {
            state.notice.clone_into(self.notice);
            cx.exit();
        }
    }
}

/// The `todo` example reads its file on a thread, which wakes the event loop of the engine. In real time, because virtual
/// time does not wait for a thread. Skipped like the tests above.
#[test]
fn the_todo_example_imports_a_file_on_a_thread() {
    let file = std::env::temp_dir().join(format!("macon-sdk-todo-{}.txt", std::process::id()));
    std::fs::write(&file, "Milk\n\nBread\n").expect("a temporary file");
    let import = todo_example::application(&file).on_start(todo_example::Msg::Import);
    let (_, mut runner) = parts(import);
    runner.ui = runner.ui.with_draw(false);
    let (mut woken, mut notice) = (0, String::new());
    let app = UntilImported {
        runner,
        woken: &mut woken,
        notice: &mut notice,
    };
    let config = HeadlessConfig::new(WINDOW)
        .with_time(TimeMode::Real)
        .with_duration(Some(Duration::from_secs(30)));
    let ended = HeadlessRunner::new(config).run(app, |_| {});
    std::fs::remove_file(&file).expect("the temporary file");
    if let Err(engine::Error::Font(reason)) = &ended {
        return skip("no system fonts", reason);
    }
    assert_eq!(ended, Ok(()));
    assert_eq!((woken, notice.as_str()), (1, "New tasks: 2"));
}

/// The clipboard of the engine's headless loop is in memory and starts empty. Each answer to a read comes right after
/// the key that asked, so what it changes shows at the next event of the script. Skipped like the tests above.
#[test]
fn the_form_example_copies_cuts_and_pastes_on_the_event_loop_of_the_engine() {
    let press = |key, modifiers| PlatformEvent::key(key, ButtonState::Pressed, false, modifiers);
    let ctrl = |letter| press(character(letter), CTRL);
    let tab = || press(Key::Named(NamedKey::Tab), NONE);
    let seen = run_on_the_engine(
        form_example::application(),
        |form| (form.name.clone(), form.notes.clone()),
        [
            tab(),
            PlatformEvent::TextInput("Ada".to_owned()),
            ctrl("a"),
            ctrl("c"),
            tab(),
            ctrl("v"),
            ctrl("v"),
            ctrl("a"),
            ctrl("x"),
            ctrl("v"),
        ],
    );
    let Some(seen) = seen else {
        return;
    };
    let expected = [
        ("", ""),
        ("Ada", ""),
        ("Ada", ""),
        ("Ada", ""),
        ("Ada", ""),
        ("Ada", ""),
        ("Ada", "Ada"),
        ("Ada", "AdaAda"),
        ("Ada", "AdaAda"),
        // The cut deleted the notes, and the clipboard has them.
        ("Ada", ""),
        ("Ada", "AdaAda"),
    ];
    let expected = expected.map(|(name, notes)| (name.to_owned(), notes.to_owned()));
    assert_eq!(seen, expected);
}

/// Runs the example `settings` until the GPU confirmed its picture and a frame was drawn after that.
struct UntilReady {
    runner: Runner<settings_example::Settings>,
    /// The picture and its place.
    outcome: Rc<RefCell<Option<(settings_example::Picture, Rect)>>>,
}

impl App for UntilReady {
    fn event(&mut self, event: PlatformEvent, cx: &mut Context<'_>) {
        use settings_example::Picture;

        let drew = matches!(event, PlatformEvent::RedrawRequested);
        self.runner.event(event, cx);
        let picture = &self.runner.ui.app().state.picture;
        let ended = match picture {
            Picture::Loading => false,
            Picture::Shown { ready, .. } => *ready,
            Picture::Failed(_) => true,
        };
        if ended && drew {
            let id = WidgetId::from_keys(["frame", "picture"]);
            let place = self.runner.ui.layout().get(&id).expect("a place").rect;
            *self.outcome.borrow_mut() = Some((picture.clone(), place));
            cx.exit();
        }
    }
}

/// The start message creates a texture, the answer of the GPU passes through the facade, and the picture is in the
/// frame. It needs a GPU adapter (one in software is enough) and system fonts, and is skipped without them, unless
/// `MACON_REQUIRE_GPU` is set.
#[test]
fn offscreen_the_settings_example_shows_its_picture() {
    let outcome = Rc::new(RefCell::new(None));
    let (window, runner) = parts(settings_example::application());
    let app = UntilReady {
        runner,
        outcome: Rc::clone(&outcome),
    };
    let config = HeadlessConfig::new(window.size)
        .with_prefer_software(true)
        .with_time(TimeMode::Real)
        .with_duration(Some(Duration::from_secs(30)));
    let mut last = None;
    let ended = HeadlessRunner::new(config).run(app, |frame| last = Some(frame.clone()));
    if let Err(engine::Error::NoAdapter(reason) | engine::Error::Font(reason)) = &ended {
        skip("no GPU adapter or no system fonts", reason);
        return;
    }
    assert_eq!(ended, Ok(()));

    let (picture, place) = outcome.take().expect("an answer of the GPU");
    let ready = matches!(
        picture,
        settings_example::Picture::Shown { ready: true, .. }
    );
    assert!(ready, "{picture:?}");
    // The middle of the picture: half of the red and green, and the blue that all of it has inside its border.
    let x = place.origin.x + place.size.width / 2.0;
    let y = place.origin.y + place.size.height / 2.0;
    let [red, green, blue, _] = last.expect("a frame").pixel(x as u32, y as u32);
    let near = |channel: u8, expected: u8| channel.abs_diff(expected) <= 12;
    assert!(
        near(red, 127) && near(green, 127) && near(blue, 160),
        "{red} {green} {blue}"
    );
}
