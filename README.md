# Macon SDK

The official SDK for building native applications with Macon, in Rust.

The SDK is the single entry point for application developers. It sits on top of
[macon-ui](https://github.com/maconsw/macon-ui) (widgets, layout, themes, interaction), which sits on top of
[macon-engine](https://github.com/maconsw/macon-engine) (GPU rendering, platform, runtime).

**Status: foundation, pre-release.** The API is experimental and nothing is published on crates.io yet. Today
the SDK offers the macon-ui API through one curated prelude; the shorter fluent API is the next milestone. See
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
        Element::column(vec![
            Element::label(format!("Count: {}", self.count)).text_role(TextRole::Title),
            Element::button("Increment", Msg::Increment)
                .tone(Tone::Primary)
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

Run the example of this repository with `cargo run -p macon-sdk --example hello`.

## Platforms

CI builds and tests on Windows and Linux. macOS and Android are a direction, not a commitment.

## Documents

- [ROADMAP.md](ROADMAP.md): milestones and their state.
- [API-POLICY.md](API-POLICY.md): stability, deprecation, re-exports, upstream pins and the compatibility table.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the layers and what belongs in each.
- [docs/FLUENT-GAP.md](docs/FLUENT-GAP.md): what the fluent API needs from each layer.
- [CHANGELOG.md](CHANGELOG.md)

## License

Not decided yet: pending the project owner. Until a licence is added, this repository grants no licence to use,
copy or redistribute the SDK. macon-ui and macon-engine have their own licences.
