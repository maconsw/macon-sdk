//! Heap allocations per event: the `UiApp` of macon-ui alone against the runner of `Application` around it.
//!
//! Prints the table of docs/P2-DESIGN.md, and fails when the facade is not exactly on its budget: nothing, except one
//! copy of an error when a failure starts, with `Application::title` what the title function allocates, and with
//! `Application::shortcut` one copy of a pressed character outside ASCII for each chord that macon-ui compares it with.
//! The function given to `on_error` allocates nothing here. How to run it: `Cargo.toml`.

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
        Element::column(vec![
            Element::label(format!("Saved {} times", self.saved)),
            Element::text_input(TextInput::new(self.name.clone(), Msg::Name)).with_key("name"),
            Element::text_input(TextInput::new(self.notes.clone(), Msg::Notes)).with_key("notes"),
            Element::button("Save", Msg::Save).with_key(save),
        ])
        .gap(8.0)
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
            Self::Bare(ui) => ui.handle(event, &mut window.0),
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
const REBUILD: &str = "Frame with rebuild";
const NEWLY_REJECTED: &str = "Frame with a newly rejected view";
const STILL_REJECTED: &str = "Frame with a view that was already rejected";
const NEW_GPU_ERROR: &str = "New GPU error";

/// The measured events, in the order of a round.
const EVENTS: [&str; 12] = [
    "Pointer move",
    "Plain key",
    "Text",
    "Ctrl with an unbound letter",
    OTHER_SCRIPT,
    REBUILD,
    "Frame without changes",
    NEWLY_REJECTED,
    STILL_REJECTED,
    NEW_GPU_ERROR,
    "GPU error that was already reported",
    "Resize",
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
        let with_ctrl = ["b", "ж"].map(|letter| {
            let key =
                |state| PlatformEvent::key(Key::Character(letter.to_owned()), state, false, ctrl);
            let allocations = deliver(&mut side, key(ButtonState::Pressed));
            deliver(&mut side, key(ButtonState::Released));
            allocations
        });
        let [ctrl_letter, ctrl_other_script] = with_ctrl;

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
        rounds.push([
            pointer,
            plain_key,
            text,
            ctrl_letter,
            ctrl_other_script,
            rebuild,
            unchanged,
            newly_rejected,
            still_rejected,
            new_gpu_error,
            same_gpu_error,
            resize,
        ]);
    }
    rounds.split_off(WARM_UP)
}

/// The chords of the facade with shortcuts. As many of them as `CTRL_CHARACTERS` are Ctrl with a character.
const CHORDS: [&str; 4] = ["Ctrl+S", "Ctrl+O", "Ctrl+Shift+S", "F2"];
const CTRL_CHARACTERS: usize = 2;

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
    let plain = measure_facade(|application| application);
    let titled = measure_facade(|application| application.title(title));
    let with_messages = measure_facade(|application| {
        let application = application
            .on_start(Msg::Notes(String::new()))
            .on_close(Msg::Save);
        CHORDS.into_iter().fold(application, |application, chord| {
            application.shortcut(chord, Msg::Save)
        })
    });
    let form = Form {
        name: "a".to_owned(),
        saved: 1,
        ..Form::default()
    };
    let (title_cost, _) = count(|| title(&form));
    let (view_error, gpu_error) = (view_error(), gpu_error());
    let (view_error_cost, _) = count(|| view_error.clone());
    let (gpu_error_cost, _) = count(|| gpu_error.clone());

    println!(
        "| Event | Bare | Facade | With `.title(..)` | With shortcuts, start and close |\n|---|---|---|---|---|"
    );
    let mut over = false;
    for (event, name) in EVENTS.iter().enumerate() {
        let shown = |rounds: &[[usize; EVENTS.len()]]| {
            let mut counts: Vec<_> = rounds.iter().map(|round| round[event]).collect();
            counts.sort_unstable();
            counts.dedup();
            let counts: Vec<_> = counts.iter().map(usize::to_string).collect();
            counts.join(" or ")
        };
        println!(
            "| {name} | {} | {} | {} | {} |",
            shown(&bare),
            shown(&plain),
            shown(&titled),
            shown(&with_messages)
        );

        // A failure that starts is kept, to recognise it when it comes again.
        let kept = match *name {
            NEWLY_REJECTED => view_error_cost,
            NEW_GPU_ERROR => gpu_error_cost,
            _ => 0,
        };
        // A view was built, so the title is computed.
        let builds = matches!(*name, REBUILD | NEWLY_REJECTED | STILL_REJECTED);
        let for_title = if builds { title_cost } else { 0 };
        let compared = if *name == OTHER_SCRIPT {
            CTRL_CHARACTERS
        } else {
            0
        };
        for (rounds, budget) in [
            (&plain, kept),
            (&titled, kept + for_title),
            (&with_messages, kept + compared),
        ] {
            over |= bare
                .iter()
                .zip(rounds)
                .any(|(bare, facade)| facade[event] != bare[event] + budget);
        }
    }
    println!("\nOne call of the title function: {title_cost}");
    println!("One copy of the view error: {view_error_cost}, of the GPU error: {gpu_error_cost}");
    if over {
        eprintln!("the facade is not on its budget");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
