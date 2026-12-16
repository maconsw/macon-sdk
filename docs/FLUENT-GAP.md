# Fluent API gap analysis

What each target of the fluent API needs: nothing, SDK code, a macon-ui change, or an engine change.

Read against macon-ui [`1124a11`](https://github.com/maconsw/macon-ui/tree/1124a1153518334065f688e3dd2ac5797928704f)
and macon-engine [`b77f1d0`](https://github.com/maconsw/macon-engine/tree/b77f1d0e69329029afcd4a032f868d235b50ba9b).
`file:line` is under `crates/macon-ui/src/` unless it starts with `engine:`, which is `crates/macon-engine/src/`.

## Summary

| Group | Targets | Exists | SDK only | Needs macon-ui | Needs engine |
|---|---|---|---|---|---|
| Constructors | 8 | 0 | 8 | 0 | 0 |
| Layout | 13 | 2 | 8 | 3 | 0 |
| Typography | 5 | 0 | 5 | 0 | 0 |
| Button tones | 4 | 0 | 4 | 0 | 0 |
| Application API | 9 | 5 | 3 | 0 | 1 |
| **Total** | **39** | **7** | **28** | **3** | **1** |

- **Exists**: an application can write the target form today through the SDK.
- **SDK only**: new SDK code that calls public macon-ui API and nothing else.
- **Needs macon-ui / Needs engine**: the SDK cannot provide the target form by itself.

The three targets that block on macon-ui are `.width(320.0)`, `.height(48.0)` and `.padding(16.0)`.

## Constructors

Free functions. Each has an associated function on `Element` behind it, so there is nothing to change upstream.

| Target | Status | Calls |
|---|---|---|
| `column(children)` | SDK only | `Element::column` (components.rs:402) |
| `row(children)` | SDK only | `Element::row` (components.rs:397) |
| `stack(children)` | SDK only | `Element::stack` (components.rs:407) |
| `panel(children)` | SDK only | `Element::panel` (components.rs:390), which also sets the `Surface` background |
| `label(text)` | SDK only | `Element::label` (components.rs:375) |
| `button(text, msg)` | SDK only | `Element::button` (components.rs:380) |
| `input(&state, msg)` | SDK only, see [Q1](#q1-input-and-textarea-what-is-state-and-where-do-the-options-go) | `TextInput::new` (widgets/text_input.rs:116), `Element::text_input` (widgets/text_input.rs:239) |
| `textarea(&state, msg)` | SDK only, see [Q1](#q1-input-and-textarea-what-is-state-and-where-do-the-options-go) | `TextArea::new` (widgets/text_area.rs:134), `Element::text_area` (widgets/text_area.rs:250) |

## Layout

| Target | Status | Today, or the calls to make |
|---|---|---|
| `.width(320.0)` | **Needs macon-ui** | `Element::width(Length)` (components.rs:463) takes only a `Length` |
| `.height(48.0)` | **Needs macon-ui** | `Element::height(Length)` (components.rs:470), same |
| `.size(w, h)` | SDK only | `.width(Length::Fixed(w)).height(Length::Fixed(h))` |
| `.fill()` | Exists | `Element::fill` (components.rs:480): `Fill(1.0)` on both axes |
| `.fill_width()` | SDK only | `.width(Length::Fill(1.0))` |
| `.fill_height()` | SDK only | `.height(Length::Fill(1.0))` |
| `.padding(16.0)` | **Needs macon-ui** | `Element::padding(Insets)` (components.rs:489) takes only an `Insets` |
| `.padding_xy(x, y)` | SDK only | `.padding(Insets::symmetric(x, y))` (layouts.rs:167) |
| `.gap(8.0)` | Exists | `Element::gap(f32)` (components.rs:497) |
| `.center()` | SDK only, see [Q2](#q2-what-does-center-centre) | `.align(Align::Center).justify(Justify::Center)` (components.rs:504, 511) |
| `.align_center()` | SDK only, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.align(Align::Center)` |
| `.justify_center()` | SDK only, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.justify(Justify::Center)` |
| `.justify_between()` | SDK only, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.justify(Justify::SpaceBetween)` |

Each SDK-only builder goes through `Element::padding`, `width` and so on, so it also sets the private `padding_set`
flag (components.rs:349) that turns off the default padding of panels and buttons.

### Why the SDK cannot do `.width(320.0)` and `.padding(16.0)`

Both ways around were compiled against the pinned macon-ui, and both fail:

1. **An extension method of the same name** never runs. An inherent method wins method resolution before its argument
   types are checked, so `.width(320.0)` is error E0308 against `Element::width(Length)`.
2. **`impl From<f32> for Length` in the SDK** is error E0117: trait and type are both foreign to it. It would not be
   enough anyway, because `width` does not take an `impl Into<Length>`.

The macon-ui change:

```rust,ignore
impl From<f32> for Length { /* Length::Fixed(v) */ }
impl From<f32> for Insets { /* Insets::all(v) */ }

pub fn width(self, w: impl Into<Length>) -> Self
pub fn height(self, h: impl Into<Length>) -> Self
pub fn padding(self, p: impl Into<Insets>) -> Self
```

The conversions and the signatures are both needed. A model of this change compiles with `.width(320.0)` and with the
existing `.width(Length::Fill(1.0))`. It is a change of the public API of macon-ui, with these edges:

- An integer literal, `.width(320)`, does not compile (E0277) unless integer conversions are added too.
- `Element::width` used as a function value, as in `.map(Element::width)`, needs a type annotation (E0283), and a
  call that passes `x.into()` becomes ambiguous.
- `Modal::width` (widgets/modal.rs:141) takes a `Length` as well and should change with them.

If the change is declined, the SDK can only offer other names, for example `.size(w, h)` or a helper that returns a
`Length`.

## Typography

| Target | Status | Calls |
|---|---|---|
| `.headline()` | SDK only | `.text_role(TextRole::Headline)` (components.rs:614) |
| `.title()` | SDK only | `.text_role(TextRole::Title)` |
| `.body()` | SDK only | `.text_role(TextRole::Body)`, the default |
| `.caption()` | SDK only | `.text_role(TextRole::Caption)` |
| `.mono()` | SDK only | `.text_role(TextRole::Mono)` |

The variants are at components.rs:26 and their sizes at themes.rs:433. There is one role per element, so the last call
wins: `.title().mono()` is `Mono` at its own size, not a monospace title. A role is not inherited, so `.title()` on a
column does not change the labels inside it. Both belong in the documentation of these methods.

## Button tones

| Target | Status | Calls |
|---|---|---|
| `.primary()` | SDK only | `.tone(Tone::Primary)` (components.rs:649) |
| `.secondary()` | SDK only | `.tone(Tone::Secondary)`, the default |
| `.danger()` | SDK only | `.tone(Tone::Danger)` |
| `.ghost()` | SDK only | `.tone(Tone::Ghost)` |

Only buttons read the tone (`StyleProps::tone`, components.rs:104). On any other element the call does nothing, and the
type system cannot say so while there is one `Element` type. The documentation should.

## Application API

| Target | Status | Today, or what is missing |
|---|---|---|
| `Ui` | Exists | runtime.rs:345 |
| `Msg` | Exists | `Ui::Msg`; `run` asks for `Clone + 'static` (app.rs:1960) |
| `update()` | Exists | `Ui::update` |
| `view()` | Exists | `Ui::view` |
| Simpler start-up | SDK only | A facade over `app::run` (app.rs:1960), or over `UiApp::new` (app.rs:834) with `engine::platform::run` (engine:platform/mod.rs:128) |
| Window options | **Needs engine** | `WindowConfig` has a title and a size (engine:runtime/event.rs:45). Minimum size, resizability, icon, position and maximised start do not exist. |
| Theme | Exists | `Ui::theme`, asked again on every rebuild. Following the light or dark setting of the system needs an engine event that does not exist. |
| Runtime behaviour | SDK only | An SDK type that implements `engine::platform::App` and forwards to `UiApp::handle` (app.rs:1017) can use the engine `Context` around it, for example to load fonts |
| Errors | SDK only | `run` returns only engine errors. A rejected tree (for example a duplicate key) is kept in `UiApp::last_error` (app.rs:1003) and `run` neither reports nor logs it. The same forwarding type can read it after each event. |

The forwarding type was compiled against the pinned macon-ui, with `Context::set_title` and `last_error` in it. It has
not been run in a window.

Two P2 items are better served by macon-ui than by that type:

- **Window title at run time.** The engine has `Context::set_title` (engine:runtime/context.rs:181), but `UiCx` does not
  offer it and the macon-ui documentation still says it is waiting for the engine (app.rs:1959). `on_message` is where
  an application wants to call it, so it belongs in `UiCx` and `UiHost`.
- **Clipboard.** The engine has `set_clipboard_text` and `request_clipboard_text` (engine:runtime/context.rs:241, 307).
  macon-ui connects neither, so its text widgets have no copy, cut or paste, and the SDK cannot add that from outside.

## Developer surface

`use macon::prelude::*;` exists since P0. With the SDK-only rows above and no macon-ui change, the target Counter
becomes writable except for `.padding(16.0)` and fixed sizes given as plain numbers.

## Questions that change the public API

Each has a recommendation; none is decided here.

### Q1. `input` and `textarea`: what is `state`, and where do the options go?

macon-ui inputs are controlled: the application owns a `String`, and the widget keeps the caret and the selection
(widgets/text_input.rs:6). `input(&self.name, Msg::Name)` fits that, with `msg` as a function from `String` to `Msg`.

The options are the difficulty. Placeholder, `on_submit` and `max_len` are builders of `TextInput`, and once it is
inside an `Element` there is no public way to change it. So `input(..).placeholder(..)` cannot work on an `Element`.

| Option | Consequence |
|---|---|
| A. `input` returns an `Element`; options keep the long form `Element::text_input(TextInput::new(..).placeholder(..))` | SDK only |
| B. `input` returns a `TextInput`, and containers accept anything that converts into an `Element` | Needs `From<TextInput<Msg>> for Element<Msg>` in macon-ui, by the same orphan rule as above. Children of mixed types then need a conversion each. |
| C. Option builders on `Element` in macon-ui | They would be silent no-ops on every other element |

Recommendation: A in P1, then B if the long form proves too common.

### Q2. What does `.center()` centre?

| Option | Mapping |
|---|---|
| A. The children of the element | `.align(Align::Center).justify(Justify::Center)`, SDK only |
| B. The element inside its parent | `LayoutProps` (layouts.rs:227) has no per-child alignment; needs macon-ui |

Recommendation: A, with its limits documented:

- It shows nothing when the container hugs its content, because there is no free space. It usually goes with `.fill()`.
- Centring along the main axis has no effect while a child has a `Fill` length on that axis (layouts.rs:980).
- It does not centre the text of a label: label text starts at the corner of its box (widgets/label.rs:18). That would
  need text alignment in macon-ui. Button text is always centred.

### Q3. Are `align_*` and `justify_*` axis-relative?

In macon-ui `align` is the cross axis and `justify` the main axis, so `.align_center()` centres horizontally in a column
and vertically in a row. In a `stack`, `align` is horizontal, `justify` is vertical, and `SpaceBetween` acts like
`Start` (layouts.rs:987).

Recommendation: keep that meaning and the names. A screen-relative reading, as in "centre horizontally", would need
different names and a different mapping for each container.

### Q4. Does `.fill()` keep its meaning?

It exists and sets `Fill(1.0)` on both axes. Recommendation: keep it. The SDK could not redefine it in any case, for the
reason given for `width`.

### Q5. What do the container constructors accept?

`Element::column` takes a `Vec`. Recommendation: `impl IntoIterator<Item = Element<Msg>>` in the SDK, which accepts a
`Vec`, an array and an iterator, and collects into the `Vec`.

## Checking that the old and the new API agree (P1)

Each helper gets a pair: the target form, and the same tree written with macon-ui builders. Both run in an application
on `macon_ui::testing::Harness`, which needs no GPU and no fonts. Then compare:

| Compare | With | Catches |
|---|---|---|
| Layout | `Harness::layout()`, equality of `LayoutTree` | Sizes, positions, clips, widget ids and keys, widget kinds |
| Painting | Equality of the presented `DisplayList`, with `testing::dump_display_list` as the readable difference | Text role, tone, colours, borders |
| Reachability | `Harness::interactive_ids()` | Focus and disabled state |
| Messages | The same clicks, typing and keys, then the state of both applications | `on_press`, `on_change` |

Details that decide whether the check means anything:

- **The dump alone is not enough**: it rounds to two decimals and prints only the number of text spans. Compare the lists
  and use the dump to explain a failure.
- **Do not compare `Debug` strings.** A callback prints as `Callback(..)` whatever it does, and the format is not API.
- **`Element == Element` is a useful extra, not the rule.** It also sees what layout and paint hide, such as the explicit
  padding flag. It cannot cover `input` and `textarea`: callbacks compare by address (callback.rs:35), so two identical
  trees with an input are never equal.
- **The container needs free space and children of different sizes**, otherwise `Start`, `Center` and `SpaceBetween` give
  the same layout. Run each pair in a row, a column and a stack, with the light and the dark theme.
- **Show once that each check can fail**: change the helper to a wrong value and see the test go red.

## Risks

- **macon-ui is moving its internals.** A refactoring in progress there moves types to new private modules and keeps the
  old public paths with `pub use`. The SDK must use only public paths, and every pin change must compare the public API
  (see [API-POLICY.md](../API-POLICY.md#upstream-pins)). The type identity tests fail to compile if a path disappears.
- **The `From<f32>` change touches the same files** as that refactoring (`Length` and `Insets` are among the types it
  moves). It should land after it.
- **A later inherent method can take over an SDK helper.** If macon-ui adds its own `Element::center`, calls switch to it
  with no error. The equivalence tests and the API comparison at each pin change are what would catch it.
- **The whole macon-ui API is documented as experimental**, so any row here can change with the pin.
