# Macon SDK

The official SDK for building native applications with Macon, in Rust.

The SDK is the single entry point for application developers. It sits on top of
[macon-ui](https://github.com/maconsw/macon-ui) (widgets, layout, themes, interaction), which sits on top of
[macon-engine](https://github.com/maconsw/macon-engine) (GPU rendering, platform, runtime).

**Status: pre-release.** The API is experimental and nothing is published on crates.io yet. The SDK offers a curated
prelude, the first part of the fluent API (constructors, text roles, button tones and layout helpers) and the first part
of the application facade (window, title, shortcuts, start and close, error reports). See [ROADMAP.md](ROADMAP.md).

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
    run(
        WindowConfig::new("Counter", Size::new(480.0, 320.0)),
        Counter { count: 0 },
    )
}
```

- The state lives in your type, widgets emit a `Msg`, `update` changes the state, and `view` describes the
  whole interface again from it.
- Give interactive elements a key with `with_key`: focus and other widget state follow the key when the tree
  changes.

- `column`, `label`, `.title()` and `.primary()` are short forms of macon-ui constructors and builders. They build the
  same tree, so the long forms, such as `.padding(Insets::all(16.0))`, mix with them.

Run an example of this repository with `cargo run -p macon-sdk --example counter`; the other one is `hello`.

## Application

`Application` runs the same `Ui` as `run`, and takes care of what surrounds it. In the quick start it would be:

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

## Fluent API

| Group | Short forms |
|---|---|
| Constructors | `column`, `row`, `stack`, `panel`, `label`, `button`, `input`, `textarea` |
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

Not decided yet: pending the project owner. Until a licence is added, this repository grants no licence to use,
copy or redistribute the SDK. macon-ui and macon-engine have their own licences.
