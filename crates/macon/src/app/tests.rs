//! The runner behind [`Application`], driven with a window that records what happens to it. CPU only: no window, no
//! GPU and no fonts, except in the test that says so.

use std::cell::{Cell, RefCell};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use macon_ui::app::{UiApp, UiCx, UiError, UiHost};
use macon_ui::components::Element;
use macon_ui::engine::display_list::DisplayList;
use macon_ui::engine::geometry::{Point, Size};
use macon_ui::engine::headless::{HeadlessConfig, HeadlessRunner, InputScript, TimeMode};
use macon_ui::engine::input::{ButtonState, Key, Modifiers, NamedKey, PointerButton, ScrollDelta};
use macon_ui::engine::platform::PlatformEvent;
use macon_ui::engine::{self, FrameOutcome};
use macon_ui::id::WidgetId;
use macon_ui::layouts::LayoutError;
use macon_ui::runtime::{EventFlow, KeyPress, Ui};
use macon_ui::testing::{FakeHost, FiredTimer, dump_display_list};
use macon_ui::themes::Theme;
use macon_ui::widgets::canvas::{Canvas, CanvasEvent};
use macon_ui::widgets::text_input::TextInput;

use super::application::{Runner, Window};
use super::{Application, Error};

const WINDOW: Size = Size::new(400.0, 300.0);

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

    /// Delivers one event and nothing else.
    fn deliver(&mut self, event: PlatformEvent) {
        self.driver.deliver(event.clone(), &mut self.window);
        if let Some(list) = self.window.host.end_event(&event) {
            self.painted = Some(list);
        }
    }

    fn open(&mut self) -> &mut Self {
        self.send(resized(WINDOW))
    }

    fn key(&mut self, key: Key) -> &mut Self {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.send(PlatformEvent::key(
                key.clone(),
                state,
                false,
                Modifiers::default(),
            ));
        }
        self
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
        Self::new(application.into_parts().1)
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
    let (config, _) = form().into_parts();
    assert_eq!(config.title, "Form");
    assert_eq!(config.size, Size::new(800.0, 600.0));
}

#[test]
fn size_sets_the_size_of_the_window() {
    let (config, _) = form().size(480.0, 320.0).into_parts();
    assert_eq!(config.size, Size::new(480.0, 320.0));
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
    let mut bare = Stage::new(UiApp::new(Form::default()));
    let mut facade = Stage::of(form());
    bare.open();
    let save = WidgetId::root().keyed_child("save".into());
    let rect = bare.driver.layout().get(&save).expect("the button").rect;
    let on_save = Point::new(
        rect.origin.x + rect.size.width / 2.0,
        rect.origin.y + rect.size.height / 2.0,
    );

    let key = |key: Key, state| PlatformEvent::key(key, state, false, Modifiers::default());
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
    assert_eq!(opened, stage.driver.ui.view_count());
    for x in 0..5 {
        let position = Point::new(x as f32, 1.0);
        stage.deliver(PlatformEvent::PointerMoved { position });
        stage.deliver(PlatformEvent::RedrawRequested);
    }
    assert_eq!(computed.get(), opened, "computed without a rebuild");
    stage.rebuild();
    assert_eq!(computed.get(), opened + 1);
}

#[test]
fn without_a_title_function_the_title_is_never_set() {
    let mut stage = Stage::of(form());
    stage.open().key(Key::Named(NamedKey::Tab)).type_text("Ada");
    assert_eq!(stage.window.titles, [""; 0]);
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
        assert_eq!(
            *reports.borrow(),
            [Error::Platform(lost())],
            "after {outcome:?}"
        );
    }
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

// --- The engine ---------------------------------------------------------------------------------------------------

/// The real event loop and `Context` of the engine, without a window and without drawing. It measures text with the
/// fonts of the system, so it is skipped on a machine that has none.
#[test]
fn the_runner_runs_on_the_event_loop_of_the_engine() {
    let titles = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&titles);
    let (_, mut runner) = form()
        .title(move |form| {
            let title = name_in_title(form);
            log.borrow_mut().push(title.clone());
            title
        })
        .into_parts();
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
        println!("SKIPPED: no system fonts ({reason})");
        return;
    }
    assert_eq!(ended, Ok(()));
    let titles = titles.borrow();
    assert_eq!(titles.first().map(String::as_str), Some("Form: "));
    assert_eq!(titles.last().map(String::as_str), Some("Form: Ada"));
}
