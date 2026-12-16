//! Heap allocations per event: the `UiApp` of macon-ui alone against the runner of `Application` around it.
//!
//! Prints the table of docs/P2-DESIGN.md, and fails when the facade allocates more than its budget: nothing, or, with
//! `Application::title`, what the title function allocates. How to run it: `Cargo.toml`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

use macon_ui::app::{UiApp, UiHost};
use macon_ui::components::Element;
use macon_ui::engine::geometry::{Point, Size};
use macon_ui::engine::input::{ButtonState, Key, Modifiers, NamedKey};
use macon_ui::engine::platform::PlatformEvent;
use macon_ui::runtime::Ui;
use macon_ui::testing::FakeHost;
use macon_ui::widgets::text_input::TextInput;

use application::{Application, Runner, Window};
use error::Error;

// The runner is private to the SDK, so its source is compiled here instead of a dependency on the SDK.
#[allow(dead_code)]
#[path = "../../../crates/macon/src/app/application.rs"]
mod application;
#[path = "../../../crates/macon/src/app/error.rs"]
mod error;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

struct Counting;

// SAFETY: every call goes to the system allocator with the arguments of the caller; counting does not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn count<R>(work: impl FnOnce() -> R) -> (usize, R) {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let result = work();
    (ALLOCATIONS.load(Ordering::Relaxed) - before, result)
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
            Self::Facade(runner) => &mut runner.ui.app_mut().0,
        }
    }
}

/// The measured events, in the order of a round.
const EVENTS: [&str; 7] = [
    "Pointer move",
    "Plain key",
    "Text",
    "Frame with rebuild",
    "Frame without changes",
    "Frame with a view that was already rejected",
    "Resize",
];

/// Rounds before the counts: buffers that are kept between events have their size by then.
const WARM_UP: usize = 8;
const ROUNDS: usize = 24;

/// Counts of every event, for each round after the warm-up.
fn measure(mut side: Side) -> Vec<[usize; EVENTS.len()]> {
    let mut window = FakeWindow::default();
    let key = |key: Key, state| PlatformEvent::key(key, state, false, Modifiers::default());
    let character = || Key::Character("a".to_owned());
    let tab = Key::Named(NamedKey::Tab);
    let size = |width| PlatformEvent::Resized {
        size: Size::new(width, 300.0),
        scale_factor: 1.0,
    };

    let mut deliver = |side: &mut Side, event: PlatformEvent| {
        let (allocations, ()) = count(|| side.handle(event.clone(), &mut window));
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

        let rebuild = deliver(&mut side, PlatformEvent::RedrawRequested);
        let unchanged = deliver(&mut side, PlatformEvent::RedrawRequested);

        side.state().rejected = true;
        deliver(&mut side, PlatformEvent::RedrawRequested);
        side.state();
        let rejected = deliver(&mut side, PlatformEvent::RedrawRequested);
        side.state().rejected = false;
        deliver(&mut side, PlatformEvent::RedrawRequested);

        let resize = deliver(&mut side, size(400.0 + shift));
        rounds.push([
            pointer, plain_key, text, rebuild, unchanged, rejected, resize,
        ]);
    }
    rounds.split_off(WARM_UP)
}

fn facade(titled: bool) -> Side {
    let mut application = Application::new("Form", Form::default()).on_error(|_: &Error| {});
    if titled {
        application = application.title(title);
    }
    Side::Facade(Box::new(application.into_parts().1))
}

fn main() -> ExitCode {
    let bare = measure(Side::Bare(Box::new(UiApp::new(Form::default()))));
    let plain = measure(facade(false));
    let titled = measure(facade(true));
    let form = Form {
        name: "a".to_owned(),
        saved: 1,
        ..Form::default()
    };
    let (title_cost, _) = count(|| title(&form));

    println!("| Event | Bare | Facade | With `.title(..)` |\n|---|---|---|---|");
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
            "| {name} | {} | {} | {} |",
            shown(&bare),
            shown(&plain),
            shown(&titled)
        );

        // A view was built, so the title is computed.
        let builds = matches!(
            *name,
            "Frame with rebuild" | "Frame with a view that was already rejected"
        );
        let allowed = if builds { title_cost } else { 0 };
        over |= bare
            .iter()
            .zip(&plain)
            .any(|(bare, plain)| plain[event] != bare[event]);
        over |= bare
            .iter()
            .zip(&titled)
            .any(|(bare, titled)| titled[event] != bare[event] + allowed);
    }
    println!("\nOne call of the title function: {title_cost}");
    if over {
        eprintln!("the facade is over its budget");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
