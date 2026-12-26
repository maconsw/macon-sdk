# Your first application

This guide builds a list of tasks: a field and a button, checkboxes, a list that scrolls, tabs, a question before
something is removed, a light and a dark theme, a timer, work on a thread and the clipboard. The finished program is
the example [`todo`](../crates/macon/examples/todo.rs). It uses only the standard library and the SDK, so you can also
copy it into `src/main.rs` and change it from there.

Every Rust block here is compiled by the tests, and other tests click and type in `todo` without a window. Nobody has
checked it in a real window yet.

- [Before you start](#before-you-start)
- [A new project](#a-new-project)
- [Step 1: a field, a button and a list](#step-1-a-field-a-button-and-a-list)
- [Step 2: checkboxes with keys](#step-2-checkboxes-with-keys)
- [Step 3: a list that scrolls](#step-3-a-list-that-scrolls)
- [Step 4: tabs](#step-4-tabs)
- [Step 5: a question in front of the page](#step-5-a-question-in-front-of-the-page)
- [Step 6: a light and a dark theme](#step-6-a-light-and-a-dark-theme)
- [Outside the view](#outside-the-view): timers, threads and the clipboard
- [Test your application](#test-your-application)
- [A release for Windows](#a-release-for-windows)
- [When something goes wrong](#when-something-goes-wrong)

## Before you start

- **Rust 1.101.0**, with edition 2024. It is the only version that is tested. A later one probably works; Cargo refuses
  an older one. `rustup toolchain install 1.101.0` installs it.
- **A GPU driver** for Vulkan, DirectX 12 or Metal, or an adapter in software: WARP, which is part of Windows, or
  lavapipe on Linux.
- **Fonts of the system.** Windows and desktop Linux have them. A container or a server often has none.

CI builds the SDK on Ubuntu without installing more packages. To draw, on a machine without a GPU, it installs these:

```sh
sudo apt-get install mesa-vulkan-drivers libvulkan1 fonts-dejavu-core fonts-noto-core
```

CI opens no window. macOS is not tested.

## A new project

```sh
cargo new tasks
cd tasks
rustup override set 1.101.0
```

The SDK is not on crates.io yet, so name a commit. Take the newest one of
[`main`](https://github.com/maconsw/macon-sdk/commits/main) that has a green check mark, which means that CI passed,
and copy its full SHA into `Cargo.toml`, so that the file ends like this:

```toml
[dependencies]
macon-sdk = { git = "https://github.com/maconsw/macon-sdk", rev = "<commit>" }
```

The package is `macon-sdk`, and the name in code is `macon`. Do not write `branch = "main"`: the API still changes,
and an update would break your program at a time that you did not choose. The [changelog](../CHANGELOG.md) says what
changed when you move to another commit.

`cargo run` builds and starts the program. The first build compiles the renderer and all it needs, which took about
two minutes on one Linux machine. Later builds compile your own code only. Keep the `Cargo.lock` that Cargo writes: it
holds the versions that worked.

## Step 1: a field, a button and a list

An application is a type that implements `Ui`. It has four parts:

- **the state**: the fields of your type. All that the window shows comes from it;
- **`Msg`**: what the user can do. A widget does not change the state, it sends a message;
- **`update`**: changes the state for a message;
- **`view`**: describes the whole window from the state. It runs again after every message, so there is nothing to
  keep up to date by hand.

Put this into `src/main.rs`:

```rust,no_run
use macon::prelude::*;
use macon::widgets::TextInput;

#[derive(Clone)]
enum Msg {
    Draft(String),
    Add,
}

#[derive(Default)]
struct Todo {
    draft: String,
    tasks: Vec<String>,
}

impl Ui for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Draft(text) => self.draft = text,
            Msg::Add => {
                let text = std::mem::take(&mut self.draft);
                if !text.trim().is_empty() {
                    self.tasks.push(text);
                }
            }
        }
    }

    fn view(&self) -> Element<Msg> {
        let field = TextInput::new(&self.draft, Msg::Draft)
            .placeholder("What is there to do?")
            .on_submit(Msg::Add); // Enter
        column([
            row([
                Element::text_input(field).fill_width().with_key("draft"),
                button("Add", Msg::Add).primary().with_key("add"),
            ])
            .fill_width()
            .gap(8.0)
            .with_key("new"),
            column(self.tasks.iter().map(label)).with_key("list"),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(8.0)
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Tasks", Todo::default())
        .size(560.0, 480.0)
        .run()
}
```

The text of the field is in the state too. Each change arrives as `Msg::Draft` with the new text, and the field shows
what `view` gives it. That is why taking `draft` out of the state empties the field.

`input(&self.draft, Msg::Draft)` is the short form of a field without a placeholder and without `on_submit`.

## Step 2: checkboxes with keys

From here on each block shows only the new part and can be read alone; pasted one after another they are not a
program. [`todo`](../crates/macon/examples/todo.rs) has them put together.

A task gets a state of its own, and an id that no other task ever has:

```rust
use macon::prelude::*;
use macon::widgets::Checkbox;

#[derive(Clone)]
enum Msg {
    Toggle(u64),
}

struct Task {
    id: u64,
    text: String,
    done: bool,
}

fn toggle(tasks: &mut [Task], Msg::Toggle(id): Msg) {
    if let Some(task) = tasks.iter_mut().find(|task| task.id == id) {
        task.done = !task.done;
    }
}

fn checkbox(task: &Task) -> Element<Msg> {
    Element::checkbox(Checkbox::new(&task.text, task.done, Msg::Toggle(task.id))).with_key(task.id.to_string())
}
```

`with_key` names the widget. The library keeps the focus, the caret and the scroll position of a widget under its key
and the keys of the elements around it. Without a key it counts the position instead. When the first of three tasks
goes away, the second one then takes its position, and the focus with it.

So take a key from something that belongs to the task, not from its index in the list. Keys must differ between the
children of one element; two elements in different places can have the same key.

## Step 3: a list that scrolls

`Element::scroll_view` puts its children below each other and scrolls them:

```rust
use macon::prelude::*;

fn page(new_task: Element<()>, tasks: Vec<Element<()>>, buttons: Element<()>) -> Element<()> {
    column([
        new_task,
        Element::scroll_view(tasks).fill().with_key("list"),
        buttons,
    ])
    .fill()
}
```

**A scroll view needs a height that does not come from its content.** An element is as high as its content unless you
say something else, and then there is nothing to scroll: the list grows out of the window and pushes the buttons out
too. Three ways to give it a height:

- `.fill()`, as above: what the other children leave. The column around it needs a height as well, so it has `.fill()`
  too. This goes on up to the element that `view` returns;
- `.height(Length::Fixed(200.0))`: always the same;
- `.max_size(Size::new(f32::INFINITY, 200.0))`: as high as the content, up to a limit.

The wheel and the scroll bar work at once. Tab reaches the widgets that are scrolled out and brings them into view. A
scroll view that holds only text needs `.focusable(true)` to scroll with the keyboard.

All rows are built each time. For thousands of them there is `VirtualList` in `macon::widgets`, which builds only
those near the visible part; the [README](../README.md#tables-and-split-panes) shows it in a table.

## Step 4: tabs

A `TabBar` shows the tabs and tells you which one the user wants. The application keeps the selected one and decides
what is below:

```rust
use macon::prelude::*;
use macon::widgets::{Tab, TabBar};

#[derive(Clone)]
enum Msg {
    Show(Filter),
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Open,
}

fn tabs(selected: Filter) -> Element<Msg> {
    let selected = match selected {
        Filter::All => "all",
        Filter::Open => "open",
    };
    Element::tab_bar(
        TabBar::new(vec![
            Tab::new("all", "All", Msg::Show(Filter::All)),
            Tab::new("open", "Open", Msg::Show(Filter::Open)),
        ])
        .selected(selected),
    )
    .with_key("tabs")
}
```

The first argument of `Tab::new` is the key of the tab, and `.selected(..)` takes the same key. `.closable(msg)` gives
a tab a button that sends `msg`.

Here the tabs filter one list. For pages that have nothing in common, put each into
[`screen`](../README.md#several-screens), so that the focus of one page does not go to the next.

## Step 5: a question in front of the page

A dialog is part of the view, not a window of its own. Put it as the last child of a `stack` while the state says that
it is open:

```rust
use macon::prelude::*;
use macon::widgets::Modal;

#[derive(Clone)]
enum Msg {
    Keep,
    Clear,
}

fn view(page: Element<Msg>, asking: bool) -> Element<Msg> {
    let mut layers = vec![page.with_key("page")];
    if asking {
        layers.push(question().with_key("question"));
    }
    stack(layers)
}

fn question() -> Element<Msg> {
    let content = column([
        label("Remove the tasks that are done?").title(),
        row([
            button("Keep", Msg::Keep).with_key("keep"),
            button("Remove", Msg::Clear).danger().with_key("remove"),
        ])
        .gap(8.0),
    ])
    .padding(Insets::all(16.0))
    .gap(16.0);
    Element::modal(Modal::new(content).on_dismiss(Msg::Keep))
}
```

- While it is there, clicks and Tab do not reach the page behind it. Shortcuts of the application still work.
- `on_dismiss` is the message for Escape and for a click beside the dialog. Without it, both do nothing.
- Nothing closes by itself: `update` has to set `asking` to `false` for both messages.
- The focus goes to the first widget of the dialog, or to the one named with `.initial_focus("remove")`, and back to
  where it was when the dialog closes.
- It stands in the middle. `.placement(Placement::TopCenter { offset: 48.0 })`, with `macon::widgets::Placement`, puts
  it near the top.

## Step 6: a light and a dark theme

`Ui::theme` is asked each time the view is built, so a theme is one more thing in the state:

```rust
use macon::prelude::*;

struct Todo {
    dark: bool,
}

impl Ui for Todo {
    type Msg = ();

    fn update(&mut self, (): ()) {
        self.dark = !self.dark;
    }

    fn view(&self) -> Element<()> {
        button(if self.dark { "Light" } else { "Dark" }, ()).with_key("theme")
    }

    fn theme(&self) -> Theme {
        if self.dark { Theme::dark() } else { Theme::light() }
    }
}
```

Without `theme` an application is light. `UiCx::system_theme` tells which one the system uses, except on Linux; the example
[`window`](../crates/macon/examples/window.rs) follows it. For colours, name a role
and not a colour, and it is right in both themes: `.color(ColorRole::Error)` for text,
`.surface(SurfaceRole::Surface)` and `.border(BorderRole::Outline)` for an element. These names are in `macon::theme`.

### A colour of your own

Start from one of the two themes and set the fields of `theme.colors` that you want to change:

```rust
use macon::prelude::*;
use macon::theme::hex;

// Call it from `Ui::theme`.
fn theme(dark: bool) -> Theme {
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    theme.colors.primary = if dark { hex(0x6FDDB6) } else { hex(0x0B6E4F) };
    theme.colors.focus_ring = theme.colors.primary;
    theme
}

// Put this into a test.
for dark in [false, true] {
    for check in theme(dark).colors.contrast_checks() {
        assert!(check.passes(), "{}: {:.2} instead of {}", check.name, check.ratio(), check.min);
    }
}
```

- `hex(0x0B6E4F)` is the colour `#0B6E4F` of a design tool or a web page. `Color::rgb(0.04, 0.43, 0.31)` takes the same
  sRGB values from 0 to 1, and `Color::new` also the opacity. Do not convert them to linear values; the renderer does.
- `primary` is the background of a primary button and `on_primary` the text on it. The outline of the focus is a
  colour of its own, `focus_ring`, and stays blue unless you change it.
- `contrast_checks` compares the main pairs of colours with the limits of WCAG AA: 4.5 for text, 3 for icons and
  outlines. `primary` on `selection` is not among them, and a selected row of a list has it. The name of a pair is
  `"on_primary/primary"`: the colour in front, then the one behind it. `"icon:primary/surface"` is the same for icons.
- Keep the colours opaque when you rely on these checks: they ignore the opacity of the colour behind.
- One colour is rarely right for both themes. `#0B6E4F` is too dark for the dark one, as text on a surface and below the
  dark `on_primary`. Take a lighter one there, as above, or change `on_primary` too.

### A font of your own

Load the font file once, for the message of `on_start`, which comes before the first view. Keep the `FontId` that you get,
and name it in the theme:

```rust,no_run
use macon::app::UiCx;
use macon::prelude::*;
use macon::theme::{FontFamily, FontId, FontWeight};

#[derive(Default)]
struct App {
    font: Option<FontId>,
}

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {} // handled in `on_message`

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        match std::fs::read("assets/Brand-Regular.ttf").map(|file| cx.load_font(file)) {
            Ok(Ok(font)) => self.font = Some(font),
            Ok(Err(error)) => eprintln!("the font cannot be used: {error}"),
            Err(error) => eprintln!("the font cannot be read: {error}"),
        }
    }

    fn view(&self) -> Element<()> {
        column([label("Welcome").headline(), label("In the font of the brand")])
    }

    fn theme(&self) -> Theme {
        let mut theme = Theme::light();
        if let Some(font) = self.font {
            theme.typography.family = FontFamily::Font(font);
        }
        theme.typography.headline_weight = FontWeight::BOLD;
        theme
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Brand", App::default()).on_start(()).run()
}
```

- `include_bytes!("../assets/Brand-Regular.ttf").to_vec()` puts the file into the program instead. Look at the licence of a
  font before you ship it.
- `cx.system_font("Consolas")` finds a font of the system by its exact name, or `None`. `theme.typography.mono` is the
  family of code.
- `cx.set_generic(FontFamily::SansSerif, font)` changes all text of that family, also text in a canvas that does not follow
  the theme.
- A bold text needs a bold file of the same family. Load it too, and the weight picks it. Without one the text is not bold,
  and nothing says so.
- A font stays loaded until the application ends, so load each one once.
- The window needs a font of the system to open, also when the application brings its own.
- In [a test](#test-your-application), `load_font` reads a real file, `system_font` finds nothing, and the widths of texts
  stay those of the harness. `on_start` does not run there: send its message with `ui.post([()])`.

Not checked on a real window.

### Raised cards

`Element::elevation` lifts an element above what is behind it. The element says how far, and the theme says what that looks
like:

```rust
use macon::prelude::*;
use macon::theme::{BorderRole, BoxShadow, Color, Elevation, ElevationLevel, SurfaceRole};

fn card() -> Element<()> {
    panel([label("Total"), label("12").title()]).elevation(Elevation::Low)
}

/// Sharp shadows, instead of the soft ones of the built-in themes.
fn theme() -> Theme {
    let mut theme = Theme::light();
    let shadow = BoxShadow::css(4.0, 4.0, 0.0, 0.0, Color::BLACK); // right, down, blur, spread
    theme.elevation.low =
        ElevationLevel::new(Some(shadow), None, SurfaceRole::Surface, BorderRole::Outline);
    theme
}
```

- There are three levels: `Low` for a card, `Medium` for a floating toolbar, `High` for something above the page. Without a
  call nothing is raised, and menus and dialogs are not raised by themselves.
- A level is a shadow outside, one inside, a background and a border. In the dark theme shadows are hard to see, so its levels
  have a border, and the upper two a lighter background.
- The shadow lies outside the element and takes no room in the layout. A scroll area or a pane cuts it off at its edge, so
  give the content some padding.
- Do not let the shadow alone show where a button or a field is: keep its outline.

Not checked on a real window.

## Outside the view

`update` sees only the state. For anything that needs the window there are two more methods of `Ui`, and both get a
`UiCx`:

- `on_message` gets each message first. Handle the ones that need the window, and pass the others to `update`;
- `on_platform_event` gets what does not come from a widget: a timer, a wake-up, the answer of the clipboard.

**After an event in `on_platform_event` call `cx.request_redraw()` when the state changed.** A message from a widget
draws a new frame by itself. These events do not.

### A timer

`cx.set_timer_after` sends one `PlatformEvent::Timer`. Keep the id that it returns, to know your timer when it
arrives:

```rust
use std::time::Duration;

use macon::app::{EventFlow, PlatformEvent, TimerId, UiCx};
use macon::prelude::*;

#[derive(Default)]
struct App {
    notice: String,
    timer: Option<TimerId>,
}

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {} // handled in `on_message`

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        if let Some(old) = self.timer.take() {
            cx.cancel_timer(old);
        }
        self.notice = "Saved".to_owned();
        self.timer = cx.set_timer_after(Duration::from_secs(4)).ok();
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        match event {
            PlatformEvent::Timer(id) if Some(*id) == self.timer => {
                self.timer = None;
                self.notice.clear();
                cx.request_redraw();
                EventFlow::Handled
            }
            _ => EventFlow::Continue,
        }
    }

    fn view(&self) -> Element<()> {
        column([button("Save", ()).with_key("save"), label(&self.notice)])
    }
}
```

It fires once. For something that repeats, set the next timer when one arrives. Return `EventFlow::Continue` for every
event that you do not handle: `Handled` for `PlatformEvent::CloseRequested`, for example, keeps the window open.

### Work on a thread

`update`, `on_message` and `view` run on the thread of the window, and nothing is drawn while they run. Do slow work,
such as reading a large file or a request over the network, on a thread of its own. It sends the result through a
channel and wakes the application with a `Proxy`:

```rust
use std::sync::mpsc::{Receiver, channel};
use std::{io, thread};

use macon::app::{EventFlow, PlatformEvent, UiCx};
use macon::prelude::*;

#[derive(Default)]
struct App {
    text: String,
    import: Option<Receiver<io::Result<String>>>,
}

impl App {
    fn show(&mut self, result: io::Result<String>) {
        self.text = result.unwrap_or_else(|error| format!("Cannot read the file: {error}"));
    }
}

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {} // handled in `on_message`

    fn on_message(&mut self, (): (), cx: &mut UiCx<'_>) {
        let read = || std::fs::read_to_string("todo.txt");
        let Some(proxy) = cx.proxy() else {
            return self.show(read()); // there is no event loop to wake
        };
        let (sender, receiver) = channel();
        self.import = Some(receiver);
        thread::spawn(move || {
            // First send, then wake.
            if sender.send(read()).is_ok() {
                let _ = proxy.wake();
            }
        });
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        if *event != PlatformEvent::Woken {
            return EventFlow::Continue;
        }
        while let Some(result) = self.import.as_ref().and_then(|import| import.try_recv().ok()) {
            self.show(result);
            cx.request_redraw();
        }
        EventFlow::Handled
    }

    fn view(&self) -> Element<()> {
        column([button("Import", ()).with_key("import"), label(&self.text)])
    }
}
```

- `Woken` carries no data and does not say who sent it, so look into the channel. Several calls of `wake` can arrive
  as one `Woken`: take everything that is there, as the `while let` does.
- `cx.proxy()` is `None` when the application does not run on the engine, for example [in a test](#test-your-application).
  In a window it is always there.
- `wake` returns an error when the application has ended. A thread can ignore that.
- To start threads later, keep the proxy in the state. Its type is `macon::app::Proxy`, and it can be cloned.
- `Application::on_start(msg)` sends a message at the start, for work that should begin at once.

### The clipboard

Text fields copy, cut and paste by themselves. For a button of your own:

```rust
use macon::app::{ClipboardError, EventFlow, PlatformEvent, UiCx};
use macon::prelude::*;

#[derive(Clone)]
enum Msg {
    Copy,
    Paste,
}

struct App {
    text: String,
}

impl Ui for App {
    type Msg = Msg;

    fn update(&mut self, _: Msg) {} // handled in `on_message`

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Copy => {
                if let Err(error) = cx.set_clipboard_text(&self.text) {
                    self.text = format!("Cannot copy: {error}");
                }
            }
            Msg::Paste => cx.request_clipboard_text(),
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        let PlatformEvent::ClipboardText(answer) = event else {
            return EventFlow::Continue;
        };
        self.text = match answer {
            Ok(text) => text.clone(),
            Err(ClipboardError::NotText) => "There is no text to paste".to_owned(),
            Err(error) => format!("Cannot paste: {error}"),
        };
        cx.request_redraw();
        EventFlow::Handled
    }

    fn view(&self) -> Element<Msg> {
        column([
            label(&self.text),
            button("Copy", Msg::Copy).with_key("copy"),
            button("Paste", Msg::Paste).with_key("paste"),
        ])
    }
}
```

The text comes later, as an event. You can ask for it only while a key or a mouse button is handled, so the message of
a button or a shortcut works, and that of a timer or of `on_start` gets `ClipboardError::NotAllowed`. The clipboard
was tested without a window only, not with that of an operating system.

## Test your application

`macon::testing` runs an application without a window, a GPU or fonts, so its tests run with `cargo test` on any machine.
A `Harness` clicks and types like a user, and you look at the state and at the picture:

```rust
use macon::app::WidgetId;
use macon::prelude::*;
use macon::testing::{Harness, dump_display_list};

#[derive(Clone)]
enum Msg {
    Draft(String),
    Add,
}

#[derive(Default)]
struct Todo {
    draft: String,
    tasks: Vec<String>,
}

impl Ui for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Draft(text) => self.draft = text,
            Msg::Add => self.tasks.push(std::mem::take(&mut self.draft)),
        }
    }

    fn view(&self) -> Element<Msg> {
        column([
            row([
                input(&self.draft, Msg::Draft).with_key("draft"),
                button("Add", Msg::Add).with_key("add"),
            ])
            .with_key("new"),
            column(self.tasks.iter().map(label)),
        ])
    }
}

// The test:
let mut ui = Harness::new(Todo::default(), Size::new(560.0, 480.0));
ui.click(&WidgetId::from_keys(["new", "draft"]));
ui.type_text("Buy milk");
ui.click(&WidgetId::from_keys(["new", "add"]));

assert_eq!(ui.app().tasks, ["Buy milk"]);
assert_eq!(ui.app().draft, "");
let picture = dump_display_list(ui.render());
assert!(picture.contains("\"Buy milk\""), "not in the picture:\n{picture}");
```

In your project the lines below `// The test:` go into a function with `#[test]`, for example at the end of `src/main.rs`.

- `WidgetId::from_keys` takes the keys on the way from the root to the widget. The element that `view` returns has none.
  `click` fails the test when the widget is not there or cannot be seen.
- `ui.press("Ctrl+S")` presses keys, `ui.advance(Duration::from_secs(4))` lets a timer fire without waiting, and
  `ui.focused()` is the widget with the focus.
- **The harness runs your `Ui`, not the `Application` around it.** There are no shortcuts, no `on_start` and `on_close`, no
  title and no error reports. Send the message of a shortcut yourself, `ui.post([Msg::Add])`, and check with
  `ui.ui_app().last_error()` that no view was rejected.
- Every character has the same width, so positions that depend on text differ from those in a window. `cx.proxy()` is
  `None`: test the function that takes the result of a thread, not the thread.
- Look in the picture for a text or a colour, and do not compare all of it: the form of `dump_display_list` can change.

This part of the SDK is experimental.

## A release for Windows

A Rust program for Windows opens a console window beside its own. An attribute at the top of `src/main.rs` turns the console off,
here for release builds only:

```rust,no_run
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::OpenOptions;
use std::io::Write;

use macon::prelude::*;

struct App;

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        label("Hello")
    }
}

/// Adds a line to a file. There is nothing left to tell the user with when that fails too.
fn log(error: &macon::Error) {
    let path = std::env::temp_dir().join("my-app.log");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{error}");
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("App", App)
        .on_error(log) // failures while it runs
        .run()
        .inspect_err(log) // the reason why it did not start
}
```

**Without the console there is usually no standard error either.** What `main` returns and the default reports of `Application`
are then lost: on a machine without a graphics adapter that fits, the user double-clicks the program and sees nothing. So write
both to a file, as above, in a folder that you can ask the user for.

Not tried on a machine without an adapter.

## When something goes wrong

**The window does not change any more, and standard error says `two children of .. have the key ..`.** Two children of
one element have the same key. The view is rejected and the window keeps the last good frame. `Application` prints
this line, and `.on_error(..)` sends it somewhere else. The plain `run` function says nothing, so prefer
`Application`.

**The focus jumps to another row when a row is added or removed.** The rows have no key, or their key is their index.
See [step 2](#step-2-checkboxes-with-keys).

**A result of a timer, a thread or the clipboard shows only after the mouse moves or a key is pressed.** The state
changed, but nothing asked for a frame. Call `cx.request_redraw()` in `on_platform_event`.

**A list does not scroll and pushes other widgets out of the window.** Its height comes from its content. See [step
3](#step-3-a-list-that-scrolls), and look for a column around it that has no `.fill()`.

**The program ends at once with an error.** `run` returns the error, and a `main` that returns `Result<(),
macon::Error>` prints it. The word inside `Platform(..)` says which part failed:

| Output | Meaning | What to do |
|---|---|---|
| `Error: Platform(NoAdapter(".."))` | No graphics adapter was found, or the environment variable `WGPU_BACKEND` names one that is not there | Install a GPU driver, or on Linux `mesa-vulkan-drivers`. Remove `WGPU_BACKEND` |
| `Error: Platform(Font("no system fonts found"))` | The system has no fonts | Install some, for example `fonts-dejavu-core` |
| `Error: Platform(EventLoop(".."))` or `Window(..)` | The system gave no window, for example because there is no display | Start it in a desktop session |
| `Error: Platform(Device(".."))`, `Surface(..)` or `Budget(..)` | The GPU was found but could not be set up for the window | Update the driver |
| `Error: Shortcut { .. }` or `PlainShortcut { .. }` | A chord of `Application::shortcut` or `focus_escape` cannot be read, is used twice, or is a single character | Correct the chord |

To show the user a sentence and not this, handle the error yourself: `println!("{error}")` prints a text in English.

**A name from an error message or from a signature is not in `macon`.** The SDK exports names one by one. The modules
are `macon::app`, `macon::widgets`, `macon::layout`, `macon::theme` and `macon::drawing`; the prelude has only the most
common ones. If a type that you need is in none of them, please open an issue. For tests there is `macon::testing`.

The documentation of names that come from macon-engine, such as those of `macon::drawing`, `PlatformEvent` and
`TextureHandle`, is in Vietnamese. The [examples](../README.md#examples) and the [README](../README.md) show how to use them.
