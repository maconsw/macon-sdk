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

## The application facade

`Application` wraps the state of an application twice, once for each neighbour:

```text
macon-engine    events, Context
     |
Runner          an `App` of the engine: sets the title, reports failures
     |
UiApp           macon-ui: view, layout, painting, input
     |
Shell           a `Ui` that forwards every method: adds shortcuts, start and close
     |
state           the `Ui` of the application
```

- The runner is the only part that sees the `Context` of the engine. After each event it compares what `UiApp` shows
  with what it saw before: `last_error` and `settle_error` for the reports, and for the title the number of built views
  and the shell's count of events that are no input. The second number is there because a window that is minimized or
  covered builds no view.
- The shell calls the method of the application first, always. Then it adds the messages of the facade: a shortcut in
  `on_key`, the start message at the first `Resized`, the close message when the application left `CloseRequested` to the
  platform. It sends them to `Ui::on_message` itself, with the `UiCx` that it got, so they need no way of their own into
  macon-ui.
- Because `on_key` runs before macon-ui looks for the widget with the focus, a shortcut works in a text field and over a
  modal. macon-ui drops the text, the repeats and the release of a key that `on_key` handled.
- Both are private. The tests drive the runner with a window of their own, because nobody outside the engine can build
  a `Context`.

`run(WindowConfig, app)` does not use the facade. It calls `run` of macon-ui and converts the error.

## Screens

macon-ui keeps the state of a widget (focus, caret, scroll position) under the path to it, made of keys and positions.
The root has the empty path, and its key is ignored. So two roots of one shape are the same widgets to macon-ui, also
when their keys differ.

`screen(key, content)` is an unkeyed stack with the keyed content in it. The key is then always below the root, and
macon-ui itself drops the state of the old screen. The SDK keeps no list of screens and remembers nothing about them.

## Names

The crates.io name `macon` belongs to an unrelated crate (a builder macro generator), so the package is
`macon-sdk`. The library target is named `macon`, because that is what application code reads:
`use macon::prelude::*;`. A dependency on both packages would clash on that name; renaming one in `Cargo.toml`
solves it.

## Crate layout

| Path | Content |
|---|---|
| `crates/macon/src/app.rs` | The `Ui` contract, its context, `run`, window configuration |
| `crates/macon/src/app/application.rs` | `Application`, with the shell and the runner behind it |
| `crates/macon/src/app/error.rs` | `Error` |
| `crates/macon/src/app/tests.rs` | Unit tests of the facade, whose parts are private |
| `crates/macon/src/constructors.rs` | `column`, `row`, `label` and the other free constructors, and `screen` |
| `crates/macon/src/drawing.rs` | What the painter of a `Canvas` draws with |
| `crates/macon/src/fluent.rs` | `ElementExt`, the fluent methods of `Element` |
| `crates/macon/src/layout.rs` | Value types of the layout builders |
| `crates/macon/src/testing.rs` | `Harness`, which runs an application in a test |
| `crates/macon/src/theme.rs` | `Theme`, its colours, fonts and elevation, text roles, button tones |
| `crates/macon/src/widgets.rs` | `Element` and widget descriptions |
| `crates/macon/src/prelude.rs` | The subset almost every application needs |
| `crates/macon/examples/` | Applications that use only `macon` |
| `crates/macon/tests/` | Type identity, the `Ui` contract, the equivalence of the fluent API with macon-ui, the identity of screens, the examples, and the policy rules the compiler cannot check |
| `tools/mutations/` | Deliberate mistakes that the tests have to catch ([MUTATIONS.md](MUTATIONS.md)) |
| `tools/allocations/` | Counts the heap allocations of the facade and of `screen`. Outside the workspace, so that the counting allocator (`stats_alloc`) is not a dependency of the SDK ([results](P2-DESIGN.md#budget)) |

## Engine types in the public API

Each of these would have to cross a future engine boundary, so the list is kept short and explicit.

| Engine type | Exposed as | Why |
|---|---|---|
| `platform::WindowConfig` | `macon::app::WindowConfig` | Argument of `run`. `Application` takes a title, a size, a smallest size, a frame, an icon, a sample count and whether the size can change instead |
| `geometry::Size` | `macon::layout::Size` | Window size, `min_size` and `max_size` of an element |
| `input::Key`, `input::NamedKey`, `input::Modifiers` | `macon::app`, same names | What `KeyPress` holds, the argument of `Ui::on_key` |
| `platform::PlatformEvent` | `macon::app::PlatformEvent` | Argument of `Ui::on_platform_event` |
| `scheduler::TimerId` | `macon::app::TimerId` | What `UiCx::set_timer_after` returns and `PlatformEvent::Timer` holds |
| `scheduler::Proxy` | `macon::app::Proxy` | What `UiCx::proxy` returns and a background thread wakes the application with; the application keeps it in its state |
| `clipboard::ClipboardError` | `macon::app::ClipboardError` | What `UiCx::set_clipboard_text` returns and `PlatformEvent::ClipboardText` holds; the application matches on it |
| `input::CursorIcon` | `macon::widgets::CursorIcon` | Argument of `Element::cursor_icon` and `Canvas::cursor` |
| `platform::WindowFrame` | `macon::app::WindowFrame` | Argument of `Application::frame` and `WindowConfig::with_frame`, for a title bar that the application draws |
| `platform::WindowCommand` | `macon::app::WindowCommand` | Argument of `UiCx::window_command`, for the same title bar |
| `graphics::msaa::Msaa` | `macon::app::Msaa`, experimental | Argument of `Application::msaa` and `WindowConfig::with_msaa`. Without it the edges of paths in a `Canvas` are jagged |
| `platform::SystemTheme` | `macon::app::SystemTheme`, experimental | What `UiCx::system_theme` returns and `PlatformEvent::SystemThemeChanged` holds; the application compares it and keeps it in its state |
| `input::PointerButton`, `input::ButtonState` | `macon::app`, same names | What `CanvasEvent::PointerButton` holds; the title bar tells a drag from a right click by them |
| `input::ScrollDelta` | `macon::app::ScrollDelta`, experimental | What `CanvasEvent::Scroll` and `PlatformEvent::Scroll` hold; the application matches on it for the distance and the direction, to zoom or move a picture |
| `graphics::image::DecodedImage` | `macon::app::DecodedImage` | Argument of `UiCx::create_texture` and `UiCx::update_texture`, and of `Application::icon` |
| `graphics::image::decode_png`, `graphics::image::DecodeLimits` | `macon::app`, same names | Make a `DecodedImage` from a PNG file; an application would need a decoder of its own without them |
| `graphics::texture::TextureHandle` | `macon::app::TextureHandle` | What `UiCx::create_texture` returns, the application keeps and `ImageSource::new` takes |
| `graphics::texture::TextureStatus`, `graphics::texture::TextureFailure` | `macon::app`, same names | What `PlatformEvent::TextureStatus` holds: the answer of the GPU, and why it failed |
| `display_list::DisplayList` | `macon::drawing::DisplayList`, experimental | What the painter of a `Canvas` returns |
| `display_list::RectPrimitive`, `display_list::TextPrimitive` | `macon::drawing`, same names, experimental | Arguments of `DisplayList::push_rect` and `DisplayList::push_text`: rectangles, horizontal and vertical lines, and text |
| `display_list::PathPrimitive` | `macon::drawing::PathPrimitive`, experimental | Argument of `DisplayList::push_path`: slanted lines, curves and icons |
| `graphics::path::PathBuilder`, `graphics::path::StrokeStyle`, `graphics::path::FillRule` | `macon::drawing`, same names, experimental | Make the arguments of `PathPrimitive::stroke` and `PathPrimitive::fill` |
| `geometry::Point`, `geometry::Rect` | `macon::drawing`, same names, experimental | Arguments of the drawing types above, and `CanvasPaint::rect`, where the canvas is in the window. Also the place of a system menu, that of the window of an input method, and the argument of the closure of `on_context_menu`, which `Anchor::Point` takes |
| `graphics::texture::PixelRegion` | `macon::widgets::PixelRegion` | Argument of `ImageSource::region` |
| `display_list::ImageSampling` | `macon::widgets::ImageSampling` | Argument of `Image::sampling` |
| `geometry::Color` | `macon::theme::Color`, experimental | The fields of `Theme::colors`, which an application sets for a colour of its own |
| `text::FontId` | `macon::theme::FontId`, experimental | What `UiCx::load_font` and `UiCx::system_font` return; the application keeps it in its state |
| `text::FontFamily` | `macon::theme::FontFamily`, experimental | The fields `family` and `mono` of `Theme::typography`, and the argument of `UiCx::set_generic` |
| `text::FontWeight` | `macon::theme::FontWeight`, experimental | The weights in `Theme::typography`, which choose the bold file of a loaded family; also the argument of `Element::font_weight` and `TextRun::weight` |
| `graphics::effect::BoxShadow` | `macon::theme::BoxShadow`, experimental | The two shadows of an `ElevationLevel`, which an application sets in `Theme::elevation` for a look of its own |
| `Error` | `macon::app::EngineError`, experimental. Also the content of `macon::Error::Platform` | What the texture and font calls of `UiCx` and `decode_png` return, so an application can tell their failures apart; and the cause when an application cannot start, or the GPU fails |

More engine types are reachable through signatures without being re-exported: the style of a text in a `Canvas`
(`text::TextStyle`), a finished path (`graphics::path::Path`), the argument of `Element::font_style` (`text::FontStyle`), and
what the other variants of `PlatformEvent` hold (physical keys, the outcome of a frame, the safe area of a phone as
`geometry::EdgeInsets`).

`input::PhysicalKey`, a key by its place on the keyboard, has no name here on purpose. `Ui::on_key` and
`CanvasEvent::Key` do not say the place. Only `PlatformEvent::Key` does, and it does not arrive for a key that goes to a
canvas, so the name alone would not give a game its WASD keys. macon-ui has to pass the place on first.

The names of `macon::testing` belong to macon-ui. `Harness::render` returns a `display_list::DisplayList`, which
`dump_display_list` reads. The rest of `macon_ui::testing` is not exported: golden files, audits of sizes and contrast, and
the fake host with its clipboard, which `Harness` reaches with methods of its own. Three methods cannot be called with names
of the SDK. `Harness::set_clipboard_write` takes a `FakeClipboardWrite`, which has none. So a test cannot simulate a system
that drops or changes what is written to the clipboard. `Harness::set_clipboard_available(false)` simulates one without
a clipboard, where a write returns an error. And `measure` and `caret_metrics` of `Harness::builder` take a type that
implements `TextMeasure` or `CaretMetrics`, two traits without a name here. So a test always has the widths that macon-ui
makes up, not those of a font.

### What a canvas can draw

`macon::drawing` has the names for rectangles, thin rectangles as lines, paths, and text, in the colours and text
styles of the theme, and `CanvasPaint::text_size` gives the width and height of a text, to centre it or align it to the right. That is
enough for a meter, a bar chart, a line chart or an icon. The rest of the display list has no name in the SDK,
on purpose:

| Left out | Why |
|---|---|
| `graphics::path::Path` | A painter hands the result of `PathBuilder::finish` straight to `PathPrimitive`, and a function of the application can return the `PathPrimitive`. Only an application that keeps a path in its state needs the name |
| `LineJoin`, `LineCap` | A line chart is readable with the defaults, pointed joins and flat ends. An icon with round ends can be filled instead |
| Gradients (`Paint`) | The theme has no values for them, so each would be a look of its own |
| Shadows | `macon::theme::BoxShadow` has a name for the levels of a theme, and `RectPrimitive::with_shadow` takes it. A card is better raised with `Element::elevation`, because the canvas cuts off what is outside |
| `ClipGroup` | macon-ui already cuts a canvas off at its edge. A second area inside needs `ClipShape` and an error to handle as well |
| `ImagePrimitive` | `Element::image` draws pictures, and a `stack` puts a canvas over one |
| `ViewportPrimitive`, `SegmentPrimitive` | A display list inside another, with coordinates or a key of its own. macon-ui already keeps the picture of a canvas until something changes |
| `Border`, `TextStyle` | No name is needed: `RectPrimitive::bordered` makes the first, and `Typography::style_for` returns the second |
| `TextAlign` | Experimental in the engine. `CanvasPaint::text_size` is enough to centre one line or align it to the right |
| `Span`: several styles in one text | Nobody asked for it yet, and it brings an error type of its own |
| `graphics::path::Dash` | Dashed lines are experimental in the engine, and `dump_display_list` does not print the dashes |
| `QuadGroupPrimitive`, `Scene3dPrimitive` | Groups of quads and 3D scenes need calls on the `Context` of the engine that `UiCx` does not offer |

**A path that cannot be built is left out, and the rest of the picture is drawn.** `PathBuilder::finish` and
`StrokeStyle::new` return `macon::app::EngineError`, and the painter pushes only what is `Ok`. This is what the
documentation of `macon::drawing` and the example `chart` do, and `tests/paths.rs` checks it. Nothing in the SDK enforces
it: a painter that calls `unwrap` still panics. The other ways were:

| Not chosen | Why |
|---|---|
| A painter that returns a `Result` | It is the closure of macon-ui, and one bad value would cost the whole picture |
| A helper of the SDK that takes points and draws nothing on an error | A second way to draw beside the display list, which hides the error from an application that wants it. The policy is to re-export the item itself |
| A report to `Application::on_error` | A painter has no context to report with, and a chart without values is not a failure. The application knows its values in `view` and can say it in a label |

A path that was built can still be missing: the renderer leaves out one that it cannot draw, for example when it is too
large at the scale of the window, and counts it in the engine's `Diagnostics`, which the SDK does not show.

**Smooth edges are an option of the window**, `Application::msaa`, because the engine sets the samples when it creates the
window. It is off by default: it costs `width x height x 4 samples x bytes of a pixel` of GPU memory, in physical pixels
(31.6 MiB at 1920 x 1080 and 56.3 MiB at 2560 x 1440 with 4 bytes, twice that with 8). `Msaa::Auto` pays only in passes that
draw a path. macon-ui draws a canvas in the pass of the window, so one path anywhere costs the size of the window.
The numbers are from the documentation of the engine and were not measured here.
