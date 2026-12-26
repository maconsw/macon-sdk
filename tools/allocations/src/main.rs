//! Heap allocations per event: the `UiApp` of macon-ui alone against the runner of `Application` around it.
//!
//! Prints the table of docs/P2-DESIGN.md, and fails when the facade is not exactly on its budget: nothing, except one
//! copy of an error when a failure starts, with `Application::title` what the title function allocates, with
//! `Application::shortcut` one copy of a pressed character outside ASCII for each chord that macon-ui compares it with,
//! and one copy of the message that `shortcut` or `on_close` sends. The function given to `on_error` allocates nothing
//! here.
//!
//! A second table is about `screen`, which may cost as much as a key that is written by hand at the same place, and not
//! more. How to run it: `Cargo.toml`.

use std::alloc::System;
use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;

use macon_ui::app::{UiApp, UiError, UiHost};
use macon_ui::components::Element;
use macon_ui::engine::geometry::{Point, Size};
use macon_ui::engine::input::{ButtonState, Key, Modifiers, NamedKey};
use macon_ui::engine::platform::PlatformEvent;
use macon_ui::engine::{self, FrameOutcome};
use macon_ui::runtime::Ui;
use macon_ui::testing::FakeHost;
use macon_ui::widgets::text_input::TextInput;
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};

use application::{Application, Runner, Window};
use error::Error;

// The runner is private to the SDK, so its source is compiled here instead of a dependency on the SDK.
#[allow(dead_code)]
#[path = "../../../crates/macon/src/app/application.rs"]
mod application;
#[path = "../../../crates/macon/src/app/error.rs"]
mod error;

// `screen`, and the names that its file needs.
#[allow(dead_code)]
#[path = "../../../crates/macon/src/constructors.rs"]
mod constructors;
#[allow(unused_imports)]
#[path = "../../../crates/macon/src/widgets.rs"]
mod widgets;

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

/// How often `work` asks for memory. Growing a buffer counts too.
fn count<R>(work: impl FnOnce() -> R) -> (usize, R) {
    let region = Region::new(ALLOCATOR);
    let result = work();
    let change = region.change();
    (change.allocations + change.reallocations, result)
}

#[derive(Clone)]
enum Msg {
    Name(String),
    Notes(String),
    Save,
}

#[derive(Default)]
struct Form {
    name: String,
    notes: String,
    saved: u32,
    rejected: bool,
    place: Place,
}

/// Where the form is in the view.
#[derive(Clone, Copy, Default)]
enum Place {
    #[default]
    Root,
    /// Below the root, without a key of its own.
    Below,
    /// Below the root, with a key of its own: what an application writes that does not know `screen`.
    BelowWithKey,
    Screen,
}

impl Ui for Form {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(name) => self.name = name,
            Msg::Notes(notes) => self.notes = notes,
            Msg::Save => self.saved += 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        let save = if self.rejected { "name" } else { "save" };
        let form = Element::column(vec![
            Element::label(format!("Saved {} times", self.saved)),
            Element::text_input(TextInput::new(self.name.clone(), Msg::Name)).with_key("name"),
            Element::text_input(TextInput::new(self.notes.clone(), Msg::Notes)).with_key("notes"),
            Element::button("Save", Msg::Save).with_key(save),
        ])
        .gap(8.0);
        match self.place {
            Place::Root => form,
            Place::Below => Element::column(vec![form]),
            Place::BelowWithKey => Element::column(vec![form.with_key("form")]),
            Place::Screen => constructors::screen("form", form),
        }
    }
}

fn title(form: &Form) -> String {
    format!("{} ({})", form.name, form.saved)
}

#[derive(Default)]
struct FakeWindow(FakeHost);

impl Window for FakeWindow {
    fn set_title(&mut self, _: &str) {}

    fn host(&mut self) -> &mut dyn UiHost {
        &mut self.0
    }
}

/// The application alone, or inside the facade.
enum Side {
    Bare(Box<UiApp<Form>>),
    Facade(Box<Runner<Form>>),
}

impl Side {
    fn handle(&mut self, event: PlatformEvent, window: &mut FakeWindow) {
        match self {
            // The scope is for `UiApp::post`, which neither side calls.
            Self::Bare(ui) => {
                ui.handle(event, &mut window.0);
            }
            Self::Facade(runner) => runner.handle(event, window),
        }
    }

    /// The state; macon-ui builds the view again at the next frame.
    fn state(&mut self) -> &mut Form {
        match self {
            Self::Bare(ui) => ui.app_mut(),
            Self::Facade(runner) => &mut runner.ui.app_mut().state,
        }
    }
}

const OTHER_SCRIPT: &str = "Ctrl with an unbound letter outside ASCII";
const SHORTCUT: &str = "Pressed shortcut";
const REBUILD: &str = "Frame with rebuild";
const NEWLY_REJECTED: &str = "Frame with a newly rejected view";
const STILL_REJECTED: &str = "Frame with a view that was already rejected";
const NEW_GPU_ERROR: &str = "New GPU error";
const SAME_GPU_ERROR: &str = "GPU error that was already reported";
const RESIZE: &str = "Resize";
const CLOSE: &str = "Close request";

/// The measured events, in the order of a round.
const EVENTS: [&str; 14] = [
    "Pointer move",
    "Plain key",
    "Text",
    "Ctrl with an unbound letter",
    OTHER_SCRIPT,
    SHORTCUT,
    REBUILD,
    "Frame without changes",
    NEWLY_REJECTED,
    STILL_REJECTED,
    NEW_GPU_ERROR,
    SAME_GPU_ERROR,
    RESIZE,
    CLOSE,
];

/// The failures that start in a round: a rejected view and a GPU error.
const FAILURES: usize = 2;

fn gpu_error() -> engine::Error {
    engine::Error::Device("GPU device lost: Unknown: the driver was updated".to_owned())
}

fn view_error() -> UiError {
    let mut ui = UiApp::new(Form {
        rejected: true,
        ..Form::default()
    });
    let mut host = FakeHost::default();
    let size = Size::new(400.0, 300.0);
    ui.handle(
        PlatformEvent::Resized {
            size,
            scale_factor: 1.0,
        },
        &mut host,
    );
    ui.handle(PlatformEvent::RedrawRequested, &mut host);
    ui.last_error().expect("the view is rejected").clone()
}

/// Rounds before the counts: buffers that are kept between events have their size by then.
const WARM_UP: usize = 8;
const ROUNDS: usize = 24;

/// Counts of every event, for each round after the warm-up.
fn measure(mut side: Side) -> Vec<[usize; EVENTS.len()]> {
    let mut window = FakeWindow::default();
    let key = |key: Key, state| PlatformEvent::key(key, state, false, Modifiers::default());
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    let character = || Key::Character("a".to_owned());
    let tab = Key::Named(NamedKey::Tab);
    let size = |width| PlatformEvent::Resized {
        size: Size::new(width, 300.0),
        scale_factor: 1.0,
    };

    let mut deliver = |side: &mut Side, event: PlatformEvent| {
        // The engine gives the event away, so the copy for the fake window is not part of the cost.
        let delivered = event.clone();
        let (allocations, ()) = count(|| side.handle(delivered, &mut window));
        window.0.end_event(&event);
        allocations
    };
    deliver(&mut side, size(400.0));
    deliver(&mut side, PlatformEvent::RedrawRequested);
    deliver(&mut side, key(tab.clone(), ButtonState::Pressed));
    deliver(&mut side, key(tab, ButtonState::Released));

    let mut rounds = Vec::new();
    for round in 0..WARM_UP + ROUNDS {
        let shift = (round % 2) as f32;
        // The same text in every round, so that strings do not grow.
        side.state().name.clear();
        side.state().saved += 1;
        deliver(&mut side, PlatformEvent::RedrawRequested);

        let position = Point::new(10.0 + shift, 10.0);
        let pointer = deliver(&mut side, PlatformEvent::PointerMoved { position });
        let plain_key = deliver(&mut side, key(character(), ButtonState::Pressed));
        let text = deliver(&mut side, PlatformEvent::TextInput("a".to_owned()));
        deliver(&mut side, key(character(), ButtonState::Released));
        assert_eq!(side.state().name, "a", "the field has no focus");
        let with_ctrl = ["b", "ж", "s"].map(|letter| {
            let key =
                |state| PlatformEvent::key(Key::Character(letter.to_owned()), state, false, ctrl);
            let allocations = deliver(&mut side, key(ButtonState::Pressed));
            deliver(&mut side, key(ButtonState::Released));
            allocations
        });
        let [ctrl_letter, ctrl_other_script, shortcut] = with_ctrl;

        let rebuild = deliver(&mut side, PlatformEvent::RedrawRequested);
        let unchanged = deliver(&mut side, PlatformEvent::RedrawRequested);

        side.state().rejected = true;
        let newly_rejected = deliver(&mut side, PlatformEvent::RedrawRequested);
        side.state();
        let still_rejected = deliver(&mut side, PlatformEvent::RedrawRequested);
        side.state().rejected = false;

        // Two frames that the GPU fails, then a good one.
        let mut gpu_errors = [0; 2];
        for allocations in &mut gpu_errors {
            deliver(&mut side, PlatformEvent::RedrawRequested);
            let failed = PlatformEvent::Frame(FrameOutcome::GpuError(gpu_error()));
            *allocations = deliver(&mut side, failed);
        }
        let [new_gpu_error, same_gpu_error] = gpu_errors;
        deliver(&mut side, PlatformEvent::RedrawRequested);

        let resize = deliver(&mut side, size(400.0 + shift));
        // Without `on_close` this asks the fake window to exit, which changes nothing for the next round.
        let close = deliver(&mut side, PlatformEvent::CloseRequested);
        rounds.push([
            pointer,
            plain_key,
            text,
            ctrl_letter,
            ctrl_other_script,
            shortcut,
            rebuild,
            unchanged,
            newly_rejected,
            still_rejected,
            new_gpu_error,
            same_gpu_error,
            resize,
            close,
        ]);
    }
    rounds.split_off(WARM_UP)
}

/// The chords of the facade with shortcuts. As many of them as `CTRL_CHARACTERS` are Ctrl with a character.
const CHORDS: [&str; 4] = ["Ctrl+S", "Ctrl+O", "Ctrl+Shift+S", "F2"];
const CTRL_CHARACTERS: usize = 2;

/// The facade with every option that sends a message. `on_close` and the shortcuts send `msg`.
fn measure_messages(msg: &Msg) -> Vec<[usize; EVENTS.len()]> {
    measure_facade(|application| {
        let application = application
            .on_start(Msg::Notes(String::new()))
            .on_close(msg.clone());
        CHORDS.into_iter().fold(application, |application, chord| {
            application.shortcut(chord, msg.clone())
        })
    })
}

/// True when some round of `rounds` is not `more` above the same round of `base`.
fn differs(
    event: usize,
    rounds: &[[usize; EVENTS.len()]],
    base: &[[usize; EVENTS.len()]],
    more: usize,
) -> bool {
    base.iter()
        .zip(rounds)
        .any(|(base, round)| round[event] != base[event] + more)
}

/// The different counts of an event.
fn shown(rounds: &[[usize; EVENTS.len()]], event: usize) -> String {
    let mut counts: Vec<_> = rounds.iter().map(|round| round[event]).collect();
    counts.sort_unstable();
    counts.dedup();
    let counts: Vec<_> = counts.iter().map(usize::to_string).collect();
    counts.join(" or ")
}

/// Counts of the facade with the options that `configure` sets.
fn measure_facade(
    configure: impl FnOnce(Application<Form>) -> Application<Form>,
) -> Vec<[usize; EVENTS.len()]> {
    let reports = Rc::new(Cell::new(0));
    let counter = Rc::clone(&reports);
    let application = Application::new("Form", Form::default())
        .on_error(move |_: &Error| counter.set(counter.get() + 1));
    let (_, runner) = configure(application)
        .into_parts()
        .expect("valid shortcuts");
    let rounds = measure(Side::Facade(Box::new(runner)));
    assert_eq!(reports.get(), FAILURES * (WARM_UP + ROUNDS), "reports");
    rounds
}

fn main() -> ExitCode {
    let bare = measure(Side::Bare(Box::new(UiApp::new(Form::default()))));
    let [below, below_with_key, in_screen] = [Place::Below, Place::BelowWithKey, Place::Screen]
        .map(|place| {
            let form = Form {
                place,
                ..Form::default()
            };
            measure(Side::Bare(Box::new(UiApp::new(form))))
        });
    let plain = measure_facade(|application| application);
    let titled = measure_facade(|application| application.title(title));
    let with_messages = measure_messages(&Msg::Save);
    // The text that the field has already when the message comes, so that the view stays the same.
    let text_message = Msg::Name("a".to_owned());
    let with_text = measure_messages(&text_message);
    let form = Form {
        name: "a".to_owned(),
        saved: 1,
        ..Form::default()
    };
    let (title_cost, _) = count(|| title(&form));
    let (view_error, gpu_error) = (view_error(), gpu_error());
    let (view_error_cost, _) = count(|| view_error.clone());
    let (gpu_error_cost, _) = count(|| gpu_error.clone());
    let (message_cost, _) = count(|| text_message.clone());

    println!(
        "| Event | Bare | Facade | With `.title(..)` | With shortcuts, start and close | The same, text in the \
         messages |\n|---|---|---|---|---|---|"
    );
    let mut over = false;
    for (event, name) in EVENTS.iter().enumerate() {
        println!(
            "| {name} | {} | {} | {} | {} | {} |",
            shown(&bare, event),
            shown(&plain, event),
            shown(&titled, event),
            shown(&with_messages, event),
            shown(&with_text, event)
        );

        // A failure that starts is kept, to recognise it when it comes again.
        let kept = match *name {
            NEWLY_REJECTED => view_error_cost,
            NEW_GPU_ERROR => gpu_error_cost,
            _ => 0,
        };
        // The title is computed when a view was built, and after an event that is no input.
        let computes_title = matches!(
            *name,
            REBUILD
                | NEWLY_REJECTED
                | STILL_REJECTED
                | NEW_GPU_ERROR
                | SAME_GPU_ERROR
                | RESIZE
                | CLOSE
        );
        let for_title = if computes_title { title_cost } else { 0 };
        let compared = if *name == OTHER_SCRIPT {
            CTRL_CHARACTERS
        } else {
            0
        };
        over |= differs(event, &plain, &bare, kept);
        over |= differs(event, &titled, &bare, kept + for_title);
        // `shortcut` and `on_close` keep their message and send a copy.
        let sent = if matches!(*name, SHORTCUT | CLOSE) {
            message_cost
        } else {
            0
        };
        over |= differs(event, &with_text, &with_messages, sent);
        over |= if *name == SHORTCUT {
            // The widgets do not see the key, so this can cost less than without the facade, but not more.
            let mut rounds = bare.iter().zip(&with_messages);
            rounds.any(|(bare, facade)| facade[event] > bare[event])
        } else {
            differs(event, &with_messages, &bare, kept + compared)
        };
    }
    println!(
        "\n| Event | The form as the root | Below a column | Below a column, with a key | In a `screen` |\n\
         |---|---|---|---|---|"
    );
    for (event, name) in EVENTS.iter().enumerate() {
        println!(
            "| {name} | {} | {} | {} | {} |",
            shown(&bare, event),
            shown(&below, event),
            shown(&below_with_key, event),
            shown(&in_screen, event)
        );
        // macon-ui copies the path of a widget, and each key in it is a `String`. `screen` costs no more than that.
        over |= if *name == REBUILD {
            let mut rounds = below_with_key.iter().zip(&in_screen);
            rounds.any(|(by_hand, screen)| screen[event] > by_hand[event])
        } else {
            differs(event, &in_screen, &below_with_key, 0)
        };
    }
    println!("\nOne call of the title function: {title_cost}");
    println!("One copy of the view error: {view_error_cost}, of the GPU error: {gpu_error_cost}");
    println!("One copy of the message with text: {message_cost}");
    if over {
        eprintln!("the facade or `screen` is not on its budget");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
