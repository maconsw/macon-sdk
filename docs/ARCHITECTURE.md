# Architecture

## Layers

```text
Applications, macon-gallery
        |
        v
macon-sdk     prelude, fluent API, application API
        |
        v
macon-ui      widgets, layout, themes, state, interaction
        |
        v
macon-engine  GPU, rendering, runtime, platform, resources
```

Dependencies point down only. macon-ui does not know the SDK, and macon-engine does not know macon-ui. The SDK
depends on macon-ui alone and reaches the engine through `macon_ui::engine`.

## What belongs where

| Layer | Owns | Example |
|---|---|---|
| macon-sdk | Constructors, named re-exports, extension traits that only call public macon-ui API, the application facade | `.title()` as a call of `Element::text_role` |
| macon-ui | Anything that needs a field of `Element` or an impl on a macon-ui type; layout, painting, input | `From<f32>` for `Length` and `Insets` |
| macon-engine | GPU, text shaping, windows, operating system events | The options a window is created with |

Two rules follow:

- **No logic is copied down or up.** When the SDK would have to repeat a rule of macon-ui to work, the change
  belongs in macon-ui.
- **There is no intermediate tree.** `Ui::view` returns the `Element` of macon-ui. The SDK adds ways to write that
  value, never a second representation of it.

`Element` is defined in macon-ui, so Rust does not allow inherent methods on it here. The fluent API is therefore an
extension trait. [FLUENT-GAP.md](FLUENT-GAP.md) shows how far that reaches.

## Names

The crates.io name `macon` belongs to an unrelated crate (a builder macro generator), so the package is
`macon-sdk`. The library target is named `macon`, because that is what application code reads:
`use macon::prelude::*;`. A dependency on both packages would clash on that name; renaming one in `Cargo.toml`
solves it.

## Crate layout

| Path | Content |
|---|---|
| `crates/macon/src/app.rs` | The `Ui` contract, its context, `run`, window configuration, error |
| `crates/macon/src/constructors.rs` | `column`, `row`, `label` and the other free constructors |
| `crates/macon/src/fluent.rs` | `ElementExt`, the fluent methods of `Element` |
| `crates/macon/src/layout.rs` | Value types of the layout builders |
| `crates/macon/src/theme.rs` | `Theme`, text roles, button tones |
| `crates/macon/src/widgets.rs` | `Element` and widget descriptions |
| `crates/macon/src/prelude.rs` | The subset almost every application needs |
| `crates/macon/examples/` | Applications that use only `macon` |
| `crates/macon/tests/` | Type identity, the `Ui` contract, the equivalence of the fluent API with macon-ui, and the policy rules the compiler cannot check |
| `tools/mutations/` | Deliberate mistakes that the tests have to catch ([MUTATIONS.md](MUTATIONS.md)) |

## Engine types in the public API

Each of these would have to cross a future engine boundary, so the list is kept short and explicit.

| Engine type | Exposed as | Why |
|---|---|---|
| `platform::WindowConfig` | `macon::app::WindowConfig` | Argument of `run` |
| `geometry::Size` | `macon::layout::Size` | Window size, `min_size` and `max_size` of an element |
| `Error` | `macon::Error`, `macon::app::Error` | Error of `run` |

More engine types are reachable through signatures without being re-exported: colours and font families in the fields
of `Theme`, timer ids and the wake-up proxy in `UiCx`, platform events in `Ui::on_platform_event`.
