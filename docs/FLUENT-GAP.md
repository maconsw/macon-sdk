# Fluent API gap analysis

What each target of the fluent API needs (nothing, SDK code, a macon-ui change, or an engine change) and its state.

Read against macon-ui [`1124a11`](https://github.com/maconsw/macon-ui/tree/1124a1153518334065f688e3dd2ac5797928704f)
and macon-engine [`b77f1d0`](https://github.com/maconsw/macon-engine/tree/b77f1d0e69329029afcd4a032f868d235b50ba9b).
`file:line` is under `crates/macon-ui/src/` unless it starts with `engine:`, which is `crates/macon-engine/src/`.

## Summary

| Group | Targets | Exists | Done | Waits for a decision | SDK only, in P2 | Needs macon-ui | Needs engine |
|---|---|---|---|---|---|---|---|
| Constructors | 8 | 0 | 8 | 0 | 0 | 0 | 0 |
| Layout | 13 | 2 | 7 | 1 | 0 | 3 | 0 |
| Typography | 5 | 0 | 5 | 0 | 0 | 0 | 0 |
| Button tones | 4 | 0 | 4 | 0 | 0 | 0 | 0 |
| Application API | 10 | 5 | 4 | 0 | 0 | 0 | 1 |
| **Total** | **40** | **7** | **28** | **1** | **0** | **3** | **1** |

- **Exists**: macon-ui has the target form, and the SDK re-exports it.
- **Done**: SDK code that calls public macon-ui API and nothing else. `crates/macon/tests/equivalence/` compares each
  target with the calls in its row. `crates/macon/src/app/tests.rs` and `crates/macon/tests/screen.rs` cover the
  application API.
- **Waits for a decision**: `.center()`. The SDK could provide it, but its meaning is open
  ([Q2](#q2-what-does-center-centre)), so it does not exist yet.
- **SDK only, in P2**: needs SDK code and nothing else; the Application SDK milestone adds it. Nothing is left.
- **Needs macon-ui / Needs engine**: the SDK cannot provide the target form by itself.

The three targets that block on macon-ui are `.width(320.0)`, `.height(48.0)` and `.padding(16.0)`. The change is
described [below](#why-the-sdk-cannot-do-width3200-and-padding160) and waits for the approval of the project owner.
What to write today:

| Target | Today |
|---|---|
| `.width(320.0)` | `.width(Length::Fixed(320.0))` |
| `.height(48.0)` | `.height(Length::Fixed(48.0))` |
| `.padding(16.0)` | `.padding(Insets::all(16.0))`, or `.padding_xy(16.0, 16.0)` |
| `.center()` for the children | `.align_center().justify_center()` |

## Constructors

Free functions. Each has an associated function on `Element` behind it, so there is nothing to change upstream.
`children` is an array, a `Vec` or any other `IntoIterator` of elements
([Q5](#q5-what-do-the-container-constructors-accept)).

| Target | Status | Calls |
|---|---|---|
| `column(children)` | Done | `Element::column` (components.rs:402) |
| `row(children)` | Done | `Element::row` (components.rs:397) |
| `stack(children)` | Done | `Element::stack` (components.rs:407) |
| `panel(children)` | Done | `Element::panel` (components.rs:390), which also sets the `Surface` background |
| `label(text)` | Done | `Element::label` (components.rs:375) |
| `button(text, msg)` | Done | `Element::button` (components.rs:380) |
| `input(&state, msg)` | Done, see [Q1](#q1-input-and-textarea-what-is-state-and-where-do-the-options-go) | `TextInput::new` (widgets/text_input.rs:116), `Element::text_input` (widgets/text_input.rs:239) |
| `textarea(&state, msg)` | Done, see [Q1](#q1-input-and-textarea-what-is-state-and-where-do-the-options-go) | `TextArea::new` (widgets/text_area.rs:134), `Element::text_area` (widgets/text_area.rs:250) |

### What the arguments accept

A target is only met when its arguments compile as they are written in it, so each form was checked against the
signatures. `tests/equivalence/arguments.rs` compares those that compile with the macon-ui form; the counter example and
the documentation tests use them too.

| Form in a view | Compiles | Why |
|---|---|---|
| `column([label("a"), row([button("-", Msg::Decrement), button("+", Msg::Increment)])])` | Yes, since Q5 was decided | Was error E0308 while the constructors took a `Vec` |
| `column(vec![..])`, `column(self.names.iter().map(label))`, `column(Some(child))` | Yes | `IntoIterator` |
| `column([])` in `view`, or as a child of another container | Yes | The message type comes from the context |
| `let a = column([]);` with nothing that names the message type | No, E0282 | Nothing to infer it from; the same with `vec![]` |
| `column(iterator.collect())`, `column(list.into())` | No, E0283 | Any collection would do; pass the iterator or the list itself |
| `label("Counter")`, `label(self.count.to_string())`, `label(&self.name)`, `label(format!(..))` | Yes | `impl Into<String>`, as in macon-ui |
| `label(self.count)` with a number | No, E0277 | macon-ui takes `impl Into<String>` too, and numbers do not convert; write `.to_string()` |
| `button("-", Msg::Decrement)`, `button(self.name.clone(), ..)` | Yes | `impl Into<String>`, as in macon-ui |
| `input(&self.name, Msg::Name)`, `textarea(&self.notes, Msg::Notes)` | Yes | `impl Into<String>` and a function from `String`, as in macon-ui |
| `.size(320.0, 48.0)`, `.padding_xy(16.0, 8.0)`, `.gap(8.0)` | Yes | `f32` |
| `.width(320.0)`, `.height(48.0)`, `.padding(16.0)` | No, E0308 | Needs macon-ui, see [below](#why-the-sdk-cannot-do-width3200-and-padding160) |
| `.center()` | No, E0599 | Waits for a decision ([Q2](#q2-what-does-center-centre)) |

The children were the only arguments where the SDK was narrower than a target and macon-ui left room for more.

## Layout

| Target | Status | Today, or the calls to make |
|---|---|---|
| `.width(320.0)` | **Needs macon-ui** | `Element::width(Length)` (components.rs:463) takes only a `Length` |
| `.height(48.0)` | **Needs macon-ui** | `Element::height(Length)` (components.rs:470), same |
| `.size(w, h)` | Done | `.width(Length::Fixed(w)).height(Length::Fixed(h))` |
| `.fill()` | Exists | `Element::fill` (components.rs:480): `Fill(1.0)` on both axes |
| `.fill_width()` | Done | `.width(Length::Fill(1.0))` |
| `.fill_height()` | Done | `.height(Length::Fill(1.0))` |
| `.padding(16.0)` | **Needs macon-ui** | `Element::padding(Insets)` (components.rs:489) takes only an `Insets` |
| `.padding_xy(x, y)` | Done | `.padding(Insets::symmetric(x, y))` (layouts.rs:167) |
| `.gap(8.0)` | Exists | `Element::gap(f32)` (components.rs:497) |
| `.center()` | **Waits for a decision**, see [Q2](#q2-what-does-center-centre) | If it centres the children: `.align(Align::Center).justify(Justify::Center)` (components.rs:504, 511) |
| `.align_center()` | Done, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.align(Align::Center)` |
| `.justify_center()` | Done, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.justify(Justify::Center)` |
| `.justify_between()` | Done, see [Q3](#q3-are-align_-and-justify_-axis-relative) | `.justify(Justify::SpaceBetween)` |

Each SDK builder goes through `Element::padding`, `width` and so on, so it also sets the private `padding_set`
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
| `.headline()` | Done | `.text_role(TextRole::Headline)` (components.rs:614) |
| `.title()` | Done | `.text_role(TextRole::Title)` |
| `.body()` | Done | `.text_role(TextRole::Body)`, the default |
| `.caption()` | Done | `.text_role(TextRole::Caption)` |
| `.mono()` | Done | `.text_role(TextRole::Mono)` |

The variants are at components.rs:26 and their sizes at themes.rs:433. There is one role per element, so the last call
wins: `.title().mono()` is `Mono` at its own size, not a monospace title. A role is not inherited, so `.title()` on a
column does not change the labels inside it. The documentation of `ElementExt` says both, and the tests check them.

## Button tones

| Target | Status | Calls |
|---|---|---|
| `.primary()` | Done | `.tone(Tone::Primary)` (components.rs:649) |
| `.secondary()` | Done | `.tone(Tone::Secondary)`, the default |
| `.danger()` | Done | `.tone(Tone::Danger)` |
| `.ghost()` | Done | `.tone(Tone::Ghost)` |

Only buttons read the tone (`StyleProps::tone`, components.rs:104). On any other element the call does nothing, and the
type system cannot say so while there is one `Element` type. The documentation of `ElementExt` does, and the tests check
it.

## Application API

The plan for P2 is in [P2-DESIGN.md](P2-DESIGN.md).

| Target | Status | Today, or what is missing |
|---|---|---|
| `Ui` | Exists | runtime.rs:345 |
| `Msg` | Exists | `Ui::Msg`; `run` and `Application` ask for `Clone + 'static` (app.rs:1960) |
| `update()` | Exists | `Ui::update` |
| `view()` | Exists | `Ui::view` |
| Simpler start-up | Done | `Application::new(title, state).size(w, h).run()`: `UiApp::new` (app.rs:834) with `engine::platform::run` (engine:platform/mod.rs:128) |
| Window options | **Needs engine** | `WindowConfig` has a title and a size (engine:runtime/event.rs:45). Minimum size, resizability, icon, position and maximised start do not exist. |
| Theme | Exists | `Ui::theme`, asked again on every rebuild. Following the light or dark setting of the system needs an engine event that does not exist. |
| Runtime behaviour | Done | `Application::title`, a title that follows the state. `Application::shortcut`, with `KeyChord` (shortcuts.rs:202) before the widgets see the key, in `Ui::on_key` (app.rs:1266). `Application::on_start`, at the first `Resized` (app.rs:1177). `Application::on_close`, where `Handled` keeps the window open (app.rs:1205) |
| Errors | Done | `macon::Error`. A rejected tree (for example a duplicate key) is kept in `UiApp::last_error` (app.rs:1003), which nobody read; `Application` reports it, see `Application::on_error`. `run` still does not |
| Several screens | Done | `screen(key, content)`: `Element::stack` around `content.fill().with_key(key)`, filled. A key on the root is ignored (runtime.rs:4, :1356), so two screens of one shape would share the focus and the scroll position. A router with history and `Element::map` are not part of P2 |

The milestone asks for Counter, Form and an application with several screens. `examples/counter.rs`, `examples/form.rs`
and `examples/screens.rs` are these three. They run in the tests, without a window.
Behind `Application` is a private type that implements `engine::platform::App` and forwards to `UiApp::handle`
(app.rs:1017), so it sees the engine `Context`. It runs in the tests on the event loop of the engine without a window. It
has not been run in a window.

Two P2 items are better served by macon-ui than by that type:

- **Window title at run time.** The engine has `Context::set_title` (engine:runtime/context.rs:181), but `UiCx` does not
  offer it and the macon-ui documentation still says it is waiting for the engine (app.rs:1959). `on_message` is where
  an application wants to call it, so it belongs in `UiCx` and `UiHost`. A title computed from the state needs only
  the SDK ([P2-DESIGN.md](P2-DESIGN.md#3-proposed-api)).
- **Clipboard.** The engine has `set_clipboard_text` and `request_clipboard_text` (engine:runtime/context.rs:241, 307).
  macon-ui connects neither, so its text widgets have no copy, cut or paste. The SDK could only imitate them by
  repeating rules of macon-ui ([P2-DESIGN.md](P2-DESIGN.md#why-not-clipboard-in-the-sdk)). macon-ui has added them
  since, and the SDK pins that commit (P2-b, [P2-DESIGN.md](P2-DESIGN.md#p2-b2)).

## Developer surface

`use macon::prelude::*;` exists since P0 and exports the constructors and `ElementExt`. `examples/counter.rs` is the
target Counter: nested arrays of children, and the long forms of `.padding(16.0)` and `.center()`. `examples/form.rs` has
the long form of a placeholder ([Q1](#q1-input-and-textarea-what-is-state-and-where-do-the-options-go)).

## Questions that change the public API

Q5 is decided. The others have a recommendation and no decision. Except for Q2, the SDK has to do something today, and
each question says what. That can still change while the API is experimental.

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

Recommendation: A in P1, then B if the long form proves too common. B changes the return type, so it breaks code that
stores the result as an `Element`.

Today: A. `input` and `textarea` take the arguments of `TextInput::new` and `TextArea::new`.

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

Today: `.center()` does not exist. Changing the meaning of a method later would move widgets in applications without a
compiler error, so it waits for the decision.

### Q3. Are `align_*` and `justify_*` axis-relative?

In macon-ui `align` is the cross axis and `justify` the main axis, so `.align_center()` centres horizontally in a column
and vertically in a row. In a `stack`, `align` is horizontal, `justify` is vertical, and `SpaceBetween` acts like
`Start` (layouts.rs:987).

Recommendation: keep that meaning and the names. A screen-relative reading, as in "centre horizontally", would need
different names and a different mapping for each container.

Today: as recommended. The documentation of `ElementExt` has the table of directions.

### Q4. Does `.fill()` keep its meaning?

It exists and sets `Fill(1.0)` on both axes. Recommendation: keep it. The SDK could not redefine it in any case, for the
reason given for `width`.

### Q5. What do the container constructors accept?

Decided on 2026-12-16: `impl IntoIterator<Item = Element<Msg>>`. `Element::column` takes a `Vec`, so with its signature
the target syntax, `column([label(..), row([..])])`, did not compile. The SDK collects the children into the `Vec`, and
macon-ui does not change.

It costs one thing: a call that ends in `.collect()` or `.into()` no longer compiles without a type annotation, and does
not need the conversion either. [API-POLICY.md](../API-POLICY.md#children) has the commitment.

## Checking that the old and the new API agree (P1)

`crates/macon/tests/equivalence/` does this, also for random trees and for calls in every order.
[MUTATIONS.md](MUTATIONS.md) shows that the checks can fail.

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
