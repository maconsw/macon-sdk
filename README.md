# Macon SDK

The official SDK for building native applications with Macon, in Rust.

The SDK is the single entry point for application developers. It sits on top of
[macon-ui](https://github.com/maconsw/macon-ui) (widgets, layout, themes, interaction), which sits on top of
[macon-engine](https://github.com/maconsw/macon-engine) (GPU rendering, platform, runtime).

**Status: pre-release.** The API is experimental and nothing is published on crates.io yet. The SDK offers a curated
prelude, the first part of the fluent API (constructors, text roles, button tones and layout helpers) and the first part
of the application facade (window, title, shortcuts, start and close, error reports, several screens, and copy, cut and
paste in text fields). Window options such as a minimum size, and following the theme of the system, are not there yet.
The clipboard has been tested without a window only, not with the clipboard of an operating system. See
[ROADMAP.md](ROADMAP.md).

## Quick start

Add the SDK by commit:

```toml
[dependencies]
macon-sdk = { git = "https://github.com/maconsw/macon-sdk", rev = "<commit>" }
```

The package is called `macon-sdk` because the name `macon` on crates.io belongs to an unrelated crate. The
library inside it is called `macon`, so that is the name you write in code:

```rust,no_run
use macon::prelude::*;

#[derive(Clone)]
enum Msg {
    Increment,
}

struct Counter {
    count: u32,
}

impl Ui for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Increment => self.count += 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        column([
            label(format!("Count: {}", self.count)).title(),
            button("Increment", Msg::Increment)
                .primary()
                .with_key("increment"),
        ])
        .padding(Insets::all(16.0))
        .gap(8.0)
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Counter", Counter { count: 0 })
        .size(480.0, 320.0)
        .run()
}
```

- The state lives in your type, widgets emit a `Msg`, `update` changes the state, and `view` describes the
  whole interface again from it.
- Give interactive elements a key with `with_key`: focus and other widget state follow the key when the tree
  changes.

- `column`, `label`, `.title()` and `.primary()` are short forms of macon-ui constructors and builders. They build the
  same tree, so the long forms, such as `.padding(Insets::all(16.0))`, mix with them.

## Examples

In a copy of this repository, for example `cargo run -p macon-sdk --example form`:

| Example | What it shows |
|---|---|
| [`hello`](crates/macon/examples/hello.rs) | The smallest application, with the long forms of macon-ui |
| [`counter`](crates/macon/examples/counter.rs) | Buttons, and the fluent API |
| [`form`](crates/macon/examples/form.rs) | Text fields, Ctrl+S, a title that shows unsaved changes, and a question before the window closes |
| [`screens`](crates/macon/examples/screens.rs) | Two screens, reached with buttons and shortcuts, and a theme that the user changes |

The tests run `counter`, `form` and `screens` without a window. None of the examples was checked in a real window yet.

## Application

`Application` opens the window of a `Ui` and takes care of what surrounds it. Its title can follow the state:

```rust,no_run
# use macon::prelude::*;
# struct Counter { count: u32 }
# impl Ui for Counter { type Msg = (); fn update(&mut self, (): ()) {} fn view(&self) -> Element<()> { label("") } }
fn main() -> Result<(), macon::Error> {
    Application::new("Counter", Counter { count: 0 })
        .size(480.0, 320.0)
        .title(|counter| format!("Counter: {}", counter.count))
        .run()
}
```

Without any of this, `run(WindowConfig::new("Counter", Size::new(480.0, 320.0)), counter)` opens a window for the same
`Ui` and does nothing else.

Shortcuts, the start and the close button send a message, like a widget does:

```rust,no_run
use macon::app::UiCx;
use macon::prelude::*;

#[derive(Clone)]
enum Msg {
    Open,
    Save,
    Close,
}

#[derive(Default)]
struct Notes {
    status: &'static str,
}

impl Ui for Notes {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Open => self.status = "Opened",
            Msg::Save => self.status = "Saved",
            Msg::Close => {} // handled in `on_message`
        }
    }

    // Only for messages that need the window; the others go to `update`.
    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Close => cx.exit(), // or ask about unsaved work first
            msg => self.update(msg),
        }
    }

    fn view(&self) -> Element<Msg> {
        column([label(self.status), button("Save", Msg::Save)])
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Notes", Notes::default())
        .on_start(Msg::Open)
        .shortcut("Ctrl+S", Msg::Save)
        .on_close(Msg::Close)
        .run()
}
```

- `on_start` sends its message once, before the first `view`.
- A shortcut works wherever the focus is, also in a text field. A single letter, such as `"N"`, is rejected, because it
  could not be typed any more. `run` returns an error for a chord that is wrong or used twice.
- With `on_close` the window stays open until the application calls `cx.exit()`.

`Application` reports a view that cannot be shown, for example because two children have the same key, on standard error.
`.on_error(..)` sends the reports somewhere else. With `run` they are lost.

### Several screens

Keep the current screen in the state, and put each one into `screen` with a key of its own:

```rust,no_run
# use macon::prelude::*;
# enum Screen { Home, Settings }
# struct App { screen: Screen }
# impl App { fn home(&self) -> Element<()> { label("") } fn settings(&self) -> Element<()> { label("") } }
# impl Ui for App { type Msg = (); fn update(&mut self, (): ()) {}
fn view(&self) -> Element<()> {
    match self.screen {
        Screen::Home => screen("home", self.home()),
        Screen::Settings => screen("settings", self.settings()),
    }
}
# }
```

Without it, a screen of the same shape inherits the focus and the scroll position of the one before, so the user types
into a field that nobody chose. The key is part of the path to a widget: `cx.focus` takes
`WidgetId::from_keys(["settings", "name"])` for the field `"name"` of the settings.

## Fluent API

| Group | Short forms |
|---|---|
| Constructors | `column`, `row`, `stack`, `panel`, `label`, `button`, `input`, `textarea`, and [`screen`](#several-screens) |
| Text roles | `.headline()`, `.title()`, `.body()`, `.caption()`, `.mono()` |
| Button tones | `.primary()`, `.secondary()`, `.danger()`, `.ghost()` |
| Layout | `.size(w, h)`, `.fill_width()`, `.fill_height()`, `.padding_xy(x, y)`, `.align_center()`, `.justify_center()`, `.justify_between()` |

Containers take their children as an array, a `Vec` or an iterator: `column(self.names.iter().map(label))`.

Not there yet: `.width(320.0)`, `.height(48.0)`, `.padding(16.0)` and `.center()`. [docs/FLUENT-GAP.md](docs/FLUENT-GAP.md)
says what each is waiting for and what to write today.

## Platforms

CI builds and tests on Windows and Linux. macOS and Android are a direction, not a commitment.

## Documents

- [ROADMAP.md](ROADMAP.md): milestones and their state.
- [API-POLICY.md](API-POLICY.md): stability, deprecation, re-exports, upstream pins and the compatibility table.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the layers and what belongs in each.
- [docs/FLUENT-GAP.md](docs/FLUENT-GAP.md): what the fluent API needs from each layer, and the state of each method.
- [docs/P2-DESIGN.md](docs/P2-DESIGN.md): the plan for the application facade, and what is done.
- [docs/MUTATIONS.md](docs/MUTATIONS.md): deliberate mistakes in the SDK and the tests that catch them.
- [CHANGELOG.md](CHANGELOG.md)

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your
option. macon-ui and macon-engine have their own licences. The crate is still `publish = false`: nothing is published
to crates.io yet.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository by you,
as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
