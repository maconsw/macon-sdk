# P2 design: the Application SDK

Plan for the P2 milestone of [ROADMAP.md](../ROADMAP.md): application facade, window API, theme, lifecycle, shortcuts,
clipboard and errors. **All steps, P2-a1 to P2-c2, are implemented**, and [section
11](#11-what-the-implementation-changed) says where they differ from this plan. The recommendations
of section 8 were accepted for the work on P2; the project owner can still change each of them while the API is
experimental.

Read against macon-ui [`1124a11`](https://github.com/maconsw/macon-ui/tree/1124a1153518334065f688e3dd2ac5797928704f)
and macon-engine [`b77f1d0`](https://github.com/maconsw/macon-engine/tree/b77f1d0e69329029afcd4a032f868d235b50ba9b).
Sections 1 to 10 keep that state; P2-b2 moved the pin to macon-ui
[`c8685fe`](https://github.com/maconsw/macon-ui/tree/c8685fe20a9747f6e718707a17fb4288fdaa89f3), see
[P2-b2](#p2-b2). The current pins are in [API-POLICY.md](../API-POLICY.md#compatibility).
`file:line` is under `crates/macon-ui/src/` unless it starts with `engine:`, which is `crates/macon-engine/src/`.

How sure a statement is:

- with `file:line`: read in the source at those commits;
- **(prototype)**: observed in a throwaway crate built on the pinned commits, see [section
  6](#6-what-the-prototype-showed);
- **(inferred)**: follows from the source, not executed.

## Summary

- A facade, `Application`, can be built **in the SDK alone**. It covers start-up, size, title, start and close
  messages, shortcuts and error reports. Counter, Form and an application with several screens run on it (prototype).
- The contract `Ui` / `Msg` / `update` / `view` does not change, and `run(WindowConfig, app)` stays.
- **Clipboard** should be added in macon-ui. The SDK can imitate it (prototype), but only by repeating rules of
  macon-ui.
- **Window options** beyond title and size, and **following the system theme**, need macon-engine.
- Everything that needs macon-ui should wait for the third and last pull request of its running refactoring.

| Item | SDK only | Needs macon-ui | Needs macon-engine |
|---|---|---|---|
| Facade, size, start-up | Yes | | |
| Title that follows the state | Yes | Optional: `UiCx::set_title` | |
| Minimum size, resizable, maximised, icon, position | | | **Yes** |
| Theme chosen by the application | Exists: `Ui::theme` | | |
| Theme of the operating system | | Optional: hand it to `Ui::theme` | **Yes** |
| Start and close | Yes | | |
| Shortcuts | Yes | Optional: one allocation less | |
| Copy, cut, paste in text fields | Possible, not recommended | **Yes** | Exists |
| Clipboard from application code | | **Yes** | Exists |
| Errors returned and reported | Yes | Optional: English texts | Optional: tell a lost device apart |
| Several screens | Yes | Later: `Element::map` | |

## 1. Current state

### Start-up and window

- `app::run` (app.rs:1960) is `engine::platform::run(config, UiApp::new(app))`. It returns only
  `engine::Error`, for example when there is no window, no GPU adapter or no font (engine:error.rs:38).
- `WindowConfig` has a title and a size, and is `non_exhaustive` (engine:runtime/event.rs:45). `create`
  (engine:platform/mod.rs:212) uses nothing else.
- The engine can change the title at run time: `Context::set_title` (engine:runtime/context.rs:181). `UiHost`
  (app.rs:63) and `UiCx` (app.rs:180) do not offer it, and the macon-ui documentation still says the engine lacks it
  (app.rs:21, 1959).
- `UiApp` (app.rs:737) is public: `new` (:834), `app` (:890), `app_mut` (:896), `runtime` (:930), `last_error`
  (:1003), `settle_error` (:1011), `handle` (:1017). The facade needs no more than these.

### Lifecycle

| Moment | What happens today |
|---|---|
| Start | The first event is `Resized`. It reaches `Ui::on_platform_event` before the first `view` (app.rs:1177) |
| Close request | `Ui::on_platform_event` gets `CloseRequested`; `Continue` exits, `Handled` keeps the window (app.rs:1205) |
| Exit | `UiCx::exit` |
| Timers | `UiCx::set_timer_after`, then `PlatformEvent::Timer` in `on_platform_event` (app.rs:1188) |
| Wake-up from a thread | `UiCx::proxy`, then `PlatformEvent::Woken`, which carries no data (engine:runtime/scheduler.rs:276) |

There is no start message and no close message. `on_platform_event` gets a `UiCx`, but it has no `Msg` to send: the
application repeats what `on_message` does.

### Keys and shortcuts

- `Ui::on_key` (runtime.rs:377) sees every key press first: before a focused text field, and while a modal is open.
  Returning `Handled` requests a frame and swallows the text of that key press.
- `Shortcuts` (shortcuts.rs:328) has `bind` (:353), which rejects duplicates, and `lookup` (:380). `KeyChord::parse`
  (:202) reads `"Ctrl+S"`. The application has to store the table and call `lookup` in `on_key` itself.
- There is no modifier that means Ctrl on Windows and Linux and Cmd on macOS. `Ctrl+Shift+1` may not match, because
  the system can report `!` (shortcuts.rs:14).
- The SDK exports none of this vocabulary, not even `KeyPress` and `EventFlow`, so `on_key` cannot be written with
  `macon` alone.

### Clipboard

- The engine has `set_clipboard_text` (engine:runtime/context.rs:241) and `request_clipboard_text` (:307). Reading is
  allowed only while a `Key` or `PointerButton` event is handled and the window has the focus; otherwise the answer is
  `NotAllowed`. The answer is the event `ClipboardText`. The limit is 16 MiB.
- macon-ui connects neither. Its text fields have no copy, cut or paste; `Shift+Delete` is reserved for it
  (text_edit.rs:532). `ClipboardText` would reach `on_platform_event` (app.rs:1319), but nothing can request it.
- A separate macon-ui work package is planned under the name U-TEXT-CLIPBOARD (`changes/U-MULTILINE-EDITOR.md:15`).

### Theme

`Ui::theme` (runtime.rs:356) is asked on every rebuild, so a theme held in the state works today, with `Theme::light`
(themes.rs:577) and `Theme::dark` (themes.rs:609). The engine drops every window event it does not know
(engine:platform/mod.rs:576), and the theme change of the system (`ThemeChanged` of winit) is one of them.

### Errors

- A rejected view, for example with a duplicate key (runtime.rs:43), keeps the last good frame and stores the error in
  `last_error`. `run` neither returns nor reports it: **the developer sees a window that stopped changing, or an empty
  one, and no reason.**
- `Display` is English in the engine (engine:error.rs:70) and Vietnamese in macon-ui: app.rs:384, runtime.rs:53,
  layouts.rs:465, paint.rs:151, shortcuts.rs:144.
- A GPU error during drawing is the event `Frame(GpuError)` (engine:runtime/frame.rs:44). The engine does not recreate
  a lost device, and the error does not say whether the device was lost.
- A panic in `update` or `view` is not caught in macon-ui or in the engine.

### Several screens

macon-ui has **no router, no navigator, no screen stack** and no `Element::map`. An application keeps an enum in its
state and matches it in `view`. Overlays are `Element::modal` (widgets/modal.rs:170) inside a `stack`; `TabBar`
(widgets/tabs.rs:179) is the other ready piece.

One trap follows from how identity works. State belongs to a `WidgetId`, and a key on the root element has no effect
(test `root_key_does_not_change_root_id`, runtime.rs:1356). So when two screens have the same shape, the second one
inherits the focus from the first, **also when each is written as `column(..).with_key("home")`** (prototype). Caret
and scroll position are kept under the same id, so they follow (inferred).

## 2. What an application looks like

The three targets of the milestone. They compile and run with the prototype; views are shortened where P1 already
covers them.

### Counter

`impl Ui for Counter` stays as in `examples/counter.rs`. Only `main` changes:

```rust,ignore
// today
fn main() -> Result<(), macon::Error> {
    run(WindowConfig::new("Counter", Size::new(480.0, 320.0)), Counter::default())
}

// P2
fn main() -> Result<(), macon::Error> {
    Application::new("Counter", Counter::default()).size(480.0, 320.0).run()
}
```

### Form

```rust,ignore
impl Ui for Form {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(name) => (self.name, self.saved) = (name, false),
            Msg::Notes(notes) => (self.notes, self.saved) = (notes, false),
            Msg::Save => self.saved = true,
            Msg::Close | Msg::Discard => {} // handled in on_message
        }
    }

    // Only for messages that need the window; the others go to `update`.
    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Close if !self.saved => self.asking = true,
            Msg::Close | Msg::Discard => cx.exit(),
            msg => self.update(msg),
        }
    }

    fn view(&self) -> Element<Msg> { /* input, textarea, buttons: P1 */ }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Form", Form::default())
        .size(480.0, 480.0)
        .title(|form| format!("{}{}", form.name, if form.saved { "" } else { " *" }))
        .shortcut("Ctrl+S", Msg::Save)
        .on_close(Msg::Close)
        .run()
}
```

### Several screens

```rust,ignore
fn view(&self) -> Element<Msg> {
    let content = match self.screen {
        Screen::Home => screen("home", self.home()),
        Screen::Settings => screen("settings", self.settings()),
    };
    column([self.navigation(), content]).fill()
}

fn theme(&self) -> Theme {
    if self.dark { Theme::dark() } else { Theme::light() }
}

// in main
Application::new("Screens", Screens::default())
    .shortcut("Ctrl+1", Msg::Go(Screen::Home))
    .shortcut("Ctrl+2", Msg::Go(Screen::Settings))
    .shortcut("F2", Msg::ToggleTheme)
    .run()
```

A large application gives each screen its own type and wraps its messages, `Msg::Settings(settings::Msg)`. Today the
view of such a screen has to return `Element<Msg>` of the whole application, because there is no `Element::map`.

## 3. Proposed API

```rust,ignore
pub struct Application<A: Ui> { /* private */ }

impl<A: Ui> Application<A> where A::Msg: Clone + 'static {
    pub fn new(title: impl Into<String>, state: A) -> Self;             // 800 x 600
    pub fn size(self, width: f32, height: f32) -> Self;
    pub fn title(self, title: impl Fn(&A) -> String + 'static) -> Self; // asked after each rebuild
    pub fn shortcut(self, chord: impl Into<String>, msg: A::Msg) -> Self;
    pub fn on_start(self, msg: A::Msg) -> Self;
    pub fn on_close(self, msg: A::Msg) -> Self;
    pub fn on_error(self, report: impl FnMut(&Error) + 'static) -> Self;
    pub fn run(self) -> Result<(), Error>;
}

pub fn screen<Msg>(key: impl Into<Key>, content: Element<Msg>) -> Element<Msg>;
```

`Application` goes into `macon::app` and the prelude. Not `App`: that is the name of the engine trait, and a likely
name for the user's own type.

### How it works inside

Two private types, and no second widget tree:

1. **A shell that implements `Ui`** and forwards all six methods to the application. It adds shortcuts in `on_key` and
   the start and close messages in `on_platform_event`. Keys therefore keep the real order of macon-ui.
2. **A runner that implements the engine trait `App`** around `UiApp<Shell>`. It calls `UiApp::handle`, then compares
   `last_error` and `settle_error` with the previous event and sets the title. It is the only part that sees the
   engine `Context`.

### Rules

| Subject | Rule | Why |
|---|---|---|
| Messages | The facade sends them through `Ui::on_message`, whose default calls `update` | One path for every message, and it has a `UiCx` |
| `on_start` | Once, at the first `Resized`, before the first `view` | The first frame is already right |
| `on_close` | Sent when the application's own `on_platform_event` returned `Continue`. The window stays open until `cx.exit()` | Without `on_close`, `Continue` exits, as today |
| Shortcut order | The application's own `on_key` first, then the table | Existing applications keep their behaviour |
| Repeats | A held chord fires once | Saving again and again is never meant |
| Bad chord, duplicate | Error from `run`, before the window opens | The builder stays a chain without `?` |
| Plain characters (`"N"`, `"Shift+N"`) | Rejected; function and named keys are allowed | They would take that letter away from every text field |
| Modal open | Shortcuts still fire, and a bound `Escape` never reaches the modal (prototype) | This is the order of macon-ui. Documented, not hidden |
| Title | Computed after a rebuild, and after an event for the application that is no input; sent only when different | No cost for mouse moves, and a minimized window, which builds no view, keeps its title right |
| `screen` | A filled `stack` around the content, filled and with the key, so the key is never on the root | Fixes the identity trap. It replaces the width and height of the content |

### Theme

No `.theme(..)` on the facade: `Ui::theme` already exists, and two sources would need a rule for which one wins. P2
exports `ThemeMode` (themes.rs:37) and documents the pattern of the third example.

### Names to export

In `macon::app`: `KeyPress`, `EventFlow`, `PlatformEvent`, `Shortcuts`, `KeyChord`, `ChordParseError`. In
`macon::widgets`: `Modal`, `TabBar` and `Tab`. The types those names lead to (`Key`, `NamedKey`, `Modifiers`,
`TimerId`) come from the engine, so each needs a line in
[ARCHITECTURE.md](ARCHITECTURE.md#engine-types-in-the-public-api). None goes into the prelude.

## 4. Errors

### One type

```rust,ignore
#[non_exhaustive]
pub enum Error {
    Platform(/* engine::Error */),                              // returned by run, or a GPU error while running
    View(/* UiError */),                                        // reported: the window keeps the last good frame
    Shortcut { chord: String, reason: ChordParseError },        // returned by run
    PlainShortcut { chord: String },                            // returned by run
}
```

`macon::Error` is `engine::Error` today, and `tests/prelude.rs` checks that. Replacing it is an incompatible change of
an experimental API, and `run`, a re-export today, would have to become a function of the SDK that converts the error.
`fn main() -> Result<(), macon::Error>` stays as it is. See [question 1](#8-questions-for-the-project-owner).

### What the developer sees

By default one line on standard error, in debug and release builds:

```text
macon: two children of / have the key `k`; the window keeps the last good frame
```

- Each failure is reported once, not once per frame, and again if it comes back after a good frame (prototype).
- A line break in the text, from a key or from the platform, is written as `\n` or `\r`, so a failure stays one line.
- `on_error` replaces the default, for a log or a dialog.
- Equality alone is not enough for the comparison: a window size of NaN is never equal to itself (inferred). Compare
  the kind as well.
- The SDK writes English texts for the common cases and falls back to the text of macon-ui, which is Vietnamese.
- A failure to write to standard error is ignored; a windowed program may have none.

### Panics

- The SDK does not panic because of an application mistake. A wrong chord is an `Err`, a wrong view is a report.
- The SDK does not catch panics and installs no hook. After a panic in `update` the state can be half changed, and
  going on would hide it.
- A GPU error is reported and the application keeps running, because the engine cannot say whether the device is lost.
  See [question 5](#8-questions-for-the-project-owner).

## 5. Changes outside the SDK

All of these are **proposals for the owner of the respective repository**. New trait methods need a default body,
because `UiHost` may be implemented outside macon-ui (app.rs:61).

### macon-ui

A refactoring is running there (`changes/U-ARCH-HARDEN-design.md`, steps B0 to B12 in three pull requests). It moves
types to new private modules and keeps the public paths. None of it is in the pinned commit.

| # | Change | Where today | What the refactoring does there | Risk |
|---|---|---|---|---|
| M1a | `UiHost::set_clipboard_text` (default `Err(Unavailable)`), `request_clipboard_text` (default: nothing); both for `Context` | app.rs:63, 112 | B2 moves the trait to `host.rs` | High before PR 1, low after |
| M1b | The same two methods on `UiCx` | app.rs:180, 205 | B6 moves the type, the methods stay | Medium before PR 2 |
| M1c | Ctrl+C, X, V, Ctrl+Insert, Shift+Insert and Shift+Delete in `TextInput` and `TextArea` | text_edit.rs:542, widgets/text_input.rs, widgets/text_area.rs | B9 moves the descriptions, B10a the state | **High before PR 3** |
| M1d | `UiApp` remembers which field asked and gives it the answer as committed text | app.rs:1141, 1319 | Not moved, but neighbours are | Medium |
| M1e | `FakeHost` with a clipboard in memory and the same gesture rule; `Harness` delivers the answer | testing/host.rs:33, 224 | Not moved | Low |
| M2 | Optional: `UiHost::set_title`, `UiCx::set_title`; correct the outdated documentation | app.rs:21, 63, 1959 | As M1a and M1b | Low after PR 2 |
| M3 | Optional: English `Display` texts | app.rs:384, runtime.rs:53, layouts.rs:465, paint.rs:151, shortcuts.rs:144 | B1 and B7 touch two of the files | Low; a test fixes the language (shortcuts.rs:841) |
| M4 | Optional: compare the key without building a `String` | shortcuts.rs:285 | Not moved | Low |
| M5 | Not in P2: `Element::map` | components.rs | B9 | High, every callback has to be wrapped |

M1 to M4 belong **after the third pull request**. Before it, they collide with moved code; after it, they are ordinary
additions.

Rules for M1: cut deletes the selection only when the write was accepted; the pasted text goes through the same
filters and length limits as typed text; a field that lost the focus or was disabled meanwhile gets nothing; the
content is never logged. One loss cannot be prevented: the engine does not report a write that the system refuses
(engine:runtime/context.rs:241), so a cut can lose text then.

#### Why not clipboard in the SDK

It works: copy, cut and paste in both kinds of text field passed on the headless loop of the engine (prototype). But
the shell had to recognise the key chords itself, read the editing state through `UiApp::runtime`, turn the answer
into typed text, and delete the selection with an invented press of the Delete key. ARCHITECTURE.md says that a rule
of macon-ui the SDK would have to repeat belongs in macon-ui. It would also give application code, for example a
"Copy" button, nothing: `UiCx` is not an SDK type.

It remains the way out if clipboard is needed before macon-ui is ready. Nothing of it would be public.

### macon-engine

| # | Change | Where today | Compatible |
|---|---|---|---|
| E1 | Builders of `WindowConfig`: minimum and maximum size, resizable, maximised, icon, position | engine:runtime/event.rs:45, engine:platform/mod.rs:212 | Yes, the struct is `non_exhaustive` |
| E2 | The theme of the system: a value at start and an event when it changes | engine:platform/mod.rs:576 | Yes, `PlatformEvent` is `non_exhaustive` |
| E3 | A lost device as its own error | engine:runtime/frame.rs:44, engine:error.rs:38 | Yes, `Error` is `non_exhaustive` |

E1 needs no macon-ui change: `run` passes the configuration on. E2 reaches applications through `on_platform_event`
without one (app.rs:1319); a `Ui::theme` that gets the system mode would need one.

## 6. What the prototype showed

A throwaway crate outside this repository, built with Rust 1.96.0 on Linux against the pinned commits. It had the
three applications and 13 tests, all passing. It is not kept; the tests are to be written again in P2-a.

| Checked | Result |
|---|---|
| The signatures of section 3 and the three applications | Compile with `macon` as it is |
| Form on the headless loop of the engine | Ctrl+S and close arrive, the loop ends with `Ok` |
| Ctrl+S while a text field has the focus | Saves, types nothing |
| Title | `" *"`, `"Ada *"`, `"Ada"`: one call per change |
| Two screens of one shape | Share the focus without a key and with a key on the root; separate with `screen` |
| `screen` compared with the content as root | The same rectangles. A first version without `.fill()` on the content shrank it |
| Clipboard in the SDK | Works on the headless loop, see above |

Heap allocations per event, warm, bare `UiApp` against facade, for the Form with three shortcuts, two of them
Ctrl+letter:

| Event | Bare | Facade | Reason for a difference |
|---|---|---|---|
| Pointer move | 2 | 2 | |
| Plain key | 16 | 16 | |
| Text | 21 | 21 | |
| Frame with rebuild | 189 | 189 | |
| Frame with rebuild, with `.title(..)` | 189 | 191 | The closure builds a `String`; the fake host of the test stores one more when it changed |
| Frame without changes | 39 | 39 | |
| Ctrl with an unbound letter | 16 | 18 | One `to_lowercase` for each bound Ctrl+letter (shortcuts.rs:285); M4 removes it |
| Resize | 2 | 2 | |

## 7. Order of work

Each step is a pull request with the checks of CI and its mutants.

| Step | Content | Waits for |
|---|---|---|
| **P2-a1** (done) | `Application` with `new`, `size`, `title`, `on_error`, `run`; `Error`; `run` as an SDK function; API-POLICY and ARCHITECTURE | Questions 1, 2, 4, 5 |
| **P2-a2** (done) | `shortcut`, `on_start`, `on_close`; the exports of section 3 | P2-a1, question 3 |
| **P2-a3** (done) | `screen`; examples `form` and `screens`; `counter` and `hello` on the facade; README | P2-a2, question 6 |
| **P2-b1** (done, in macon-ui) | In macon-ui: M1, with M2 to M4 if approved | Third refactoring pull request, questions 7 to 9 |
| **P2-b2** (done) | New macon-ui pin; clipboard in `form`; own English texts removed if M3 is in | P2-b1 |
| **P2-c1** (done, in macon-engine) | In macon-engine: E1, E2, E3 as chosen | Question 10 |
| **P2-c2** (done) | macon-ui takes the new engine, the SDK the new macon-ui; `.min_size(..)` and the others on `Application` | P2-c1 |

"Counter, Form and an application with several screens run" is reached with P2-a3: the examples `counter`, `form` and
`screens` run in the tests, without a window. Clipboard is on the list of the milestone, so P2 is complete after P2-b2.
P2-c can move to a later release.

The frame of the window did not have to wait: `WindowConfig` of the pinned engine has it, so
`Application::frame(WindowFrame)` was added apart from P2-c. It takes the type of the engine, which `macon::app` exported
already.

The documents that change with P2-a: API-POLICY.md ("Short forms only" does not cover a facade, so it needs its own
rules), ARCHITECTURE.md (engine types, crate layout), FLUENT-GAP.md (the application table), MUTATIONS.md,
CHANGELOG.md.

### Tests

| Kind | How | Covers |
|---|---|---|
| Facade on the CPU | The runner against a fake host that records titles and exit; no window, no GPU, no fonts | Title, start, close, shortcuts, reports |
| Old and new agree | One script of events through `UiApp::new(state)` and through a plain `Application`; equal layout, display list, state and focus after each event | The shell adds nothing unasked |
| All of `Ui` is forwarded | An application that records which of the six methods ran | A method the shell forgets |
| Focus and text | Tab, typing, shortcut inside a field, modal with Escape | The order of keys |
| Screens | Two screens of one shape, with and without `screen`; equal rectangles | The identity trap |
| Engine loop | The headless runner of the engine, with `Context` as host; needs the fonts of the system | The connection to the engine |
| Clipboard (P2-b) | In macon-ui with `FakeHost`; in the SDK through the headless loop, whose clipboard is in memory | Copy, cut, paste, refused read, text over the limit |
| Examples | `counter`, `form`, `screens` driven in `tests/examples.rs`, as the counter is now | The milestone |
| By hand | Title, close, paste and an input method in a real window, on Windows and Linux | What no CI machine shows |

The runner is private, so its tests are unit tests inside the crate. `tests/examples.rs` drives the states of the
examples with `Harness`, as today.

### Mutants to add to the kit

1. The shell does not forward `theme`, `on_key`, `on_message` or `on_platform_event` (one each).
2. The table is asked before the application's `on_key`.
3. Repeats fire.
4. A plain character is accepted.
5. A duplicate chord is accepted.
6. `on_start` fires at each resize, or after the first view.
7. `on_close` is sent and the window closes anyway; `on_close` ignores that the application returned `Handled`.
8. A view error is reported at every event, or never; a second failure after a good frame is not reported.
9. The title is set without a change, or only once.
10. `screen` puts the key on the outer element, or does not fill the content.

The kit accepts only failures in files it lists (`TEST_FILES` in `tools/mutations/run.py`), so the new unit test file
has to be added there.

### Budget

- For the facade: no allocation added to pointer moves, plain keys, text, resize and frames without changes. A test with
  a counting allocator compares both sides and fails on a difference.
- With `.title(..)`: what the closure allocates, once per rebuild and once per event that is no input. With shortcuts: nothing for an unbound Ctrl+letter in
  ASCII. Outside ASCII, one for each character that is bound with the same modifiers, until M4.
- A message of a shortcut or of `on_close`: one `clone` each time it is sent. `Ui::on_message` takes the message by value
  and the next press needs it again, so the copy cannot be avoided. `on_start` gives its message away.
- A failure that starts: one copy of the error, plus what the function given to `on_error` allocates. The same failure
  again: nothing.
- A counting allocator needs `unsafe`, and no code of this repository may contain it. The counter takes the allocator from
  `stats_alloc` (MIT, no dependencies, exact version), in a crate of its own outside the workspace, so that it is not a
  dependency of the SDK.

Measured for P2-a2 with `tools/allocations`, on Linux, for a form with two text fields. Warm: 24 rounds after 8 that are
not counted, and each round of the facade has to be exactly on the budget of the same round of the bare `UiApp`. The last
two columns have `on_start`, `on_close` and four shortcuts, two of them Ctrl with a letter. The messages of `on_close` and
of the shortcuts hold no data in the first of the two, and a `String` with text in the second.

| Event | Bare | Facade | With `.title(..)` | With shortcuts, start and close | The same, text in the messages |
|---|---|---|---|---|---|
| Pointer move | 2 | 2 | 2 | 2 | 2 |
| Plain key | 15 | 15 | 15 | 15 | 15 |
| Text | 19 or 20 | 19 or 20 | 19 or 20 | 19 or 20 | 19 or 20 |
| Ctrl with an unbound letter | 16 | 16 | 16 | 16 | 16 |
| Ctrl with an unbound letter outside ASCII | 17 | 17 | 17 | 19 | 19 |
| Pressed shortcut | 16 | 16 | 16 | 4 | 5 |
| Frame with rebuild | 146 | 146 | 147 | 146 | 146 |
| Frame without changes | 28 | 28 | 28 | 28 | 28 |
| Frame with a newly rejected view | 46 | 47 | 48 | 47 | 47 |
| Frame with a view that was already rejected | 46 | 46 | 47 | 46 | 46 |
| New GPU error | 2 | 3 | 3 | 3 | 3 |
| GPU error that was already reported | 2 | 2 | 2 | 2 | 2 |
| Resize | 2 | 2 | 2 | 2 | 2 |
| Close request | 2 | 2 | 2 | 2 | 3 |

The one allocation more with `.title(..)` is the `String` of the title function. The one of a new failure is the copy of
the error: the key of a duplicate key, the text of a GPU error. The function given to `on_error` allocates nothing here,
and the default report was not measured. The one for text in the messages is the `clone` of the message that is sent. A
pressed shortcut costs less than the same key without one, because no widget sees it; the counter checks only that it does
not cost more, plus the `clone`. The numbers differ from section 6 because the form is another one.

With macon-ui `b5fefb8` the row "Frame with rebuild" is 7 lower and the other three rows that start with "Frame" are 8
lower in every column, here and in the table of `screen` below. The other rows are the same.

The table is older than the title of a minimized window. The title is now computed after events that are no input too, so
the budget of the last four rows, from "New GPU error" on, is one `String` higher with `.title(..)`. The counter checks
that; the table was not made again.

`screen` is not free. Measured for P2-a3 with the same form and the same events, in the bare `UiApp`, because the facade
has no part in it:

| Event | The form as the root | Below a column | Below a column, with a key | In a `screen` |
|---|---|---|---|---|
| Pointer move | 2 | 2 | 3 | 3 |
| Plain key | 15 | 15 | 21 | 21 |
| Text | 19 or 20 | 19 or 20 | 24 or 25 | 24 or 25 |
| Ctrl with an unbound letter | 16 | 16 | 22 | 22 |
| Ctrl with an unbound letter outside ASCII | 17 | 17 | 23 | 23 |
| Pressed shortcut | 16 | 16 | 22 | 22 |
| Frame with rebuild | 146 | 158 | 197 | 194 |
| Frame without changes | 28 | 28 | 33 | 33 |
| Frame with a newly rejected view | 46 | 51 | 62 | 62 |
| Frame with a view that was already rejected | 46 | 51 | 62 | 62 |
| New GPU error | 2 | 2 | 3 | 3 |
| GPU error that was already reported | 2 | 2 | 3 | 3 |
| Resize | 2 | 2 | 3 | 3 |
| Close request | 2 | 2 | 3 | 3 |

The reason is the key and not the element: macon-ui copies the paths of widgets while it handles an event, and a key in a
path is a `String` (id.rs:11, :86). Any key on the way from the root costs the same, also one that the application writes
itself, and a position costs nothing. The counter checks that `screen` costs no more than such a key. Only macon-ui can
make it cheaper, for example with a shared string in `Key`.

## 8. Questions for the project owner

1. **May `macon::Error` become an enum of the SDK?** It breaks code that uses it as `engine::Error`. The alternative
   is a second error type. *Recommendation: yes, now, while everything is experimental.*
2. **Name `Application` and default size 800 x 600?** *Recommendation: yes to both.*
3. **Reject shortcuts of one plain character?** An application without text fields loses `"N"`, and can still use
   `on_key`. *Recommendation: reject; allowing it later is compatible.*
4. **Report errors on standard error by default, also in release builds?** *Recommendation: yes. Silence is the
   problem P2 solves, and `on_error` can turn it off.*
5. **Should a GPU error end the application?** *Recommendation: no, report it; decide again when E3 exists.*
6. **`screen(key, content)` as a constructor in the prelude?** The alternative is to document "put the key below the
   root". *Recommendation: yes; the trap is silent.*
7. **Clipboard in macon-ui (M1), after the refactoring?** The alternative is the version in the SDK, earlier and
   thrown away later. *Recommendation: macon-ui, and release 0.1.0-alpha.3 without clipboard if it is not ready.*
8. **`UiCx::set_title` (M2)?** `.title(..)` covers the known cases. *Recommendation: no new method; correct the
   documentation.*
9. **English error texts in macon-ui (M3)?** *Recommendation: yes; outside developers read them.*
10. **Which engine changes, in which order?** *Recommendation: minimum size and resizable, then icon, then the system
    theme, then E3. Position and maximised when someone asks.*
11. **Are these out of P2?** A router with history, `Element::map`, a way to send messages from a thread, several
    windows, a public `macon::testing`. *Recommendation: yes, all of them; `Element::map` first in P4.* Since then a small,
    experimental `macon::testing` was added, as a part of P4: `Harness` and `dump_display_list` of macon-ui. It runs a `Ui`,
    not an `Application`.

## 9. Risks

- **A new method of `Ui`.** If macon-ui adds one with a default body, the shell compiles and silently does not forward
  it. The steps for a new pin in API-POLICY.md need a line for it, next to the one about inherent methods.
- **Conflicts with the refactoring**, if M1 starts too early. P2-a uses public paths only and is not affected.
- **macon-ui later gets its own facade or start-up messages.** Then the facade becomes thinner; its public names can
  stay.
- **Shortcuts taken from text fields.** Binding Ctrl+C or Ctrl+V overrides copy and paste after M1. The documentation
  of `shortcut` has to say so.
- **`screen` adds a level** to the widget ids of everything inside (prototype), so `cx.focus` needs the path with the
  key.

## 10. Not checked

| Subject | State |
|---|---|
| A real window: title, close button, clipboard, input method | Not run on any system |
| Windows | The prototype was compiled and run on Linux only |
| macOS, Cmd as modifier | Not looked at beyond the parser |
| A panic in `update` inside the event loop of the system | Not run |
| A lost GPU device | Read in the source, not provoked |
| Time per event | Only allocations were counted |
| `Ctrl+Shift+1` on real keyboard layouts; AltGr, which some systems report as Ctrl+Alt | Not run with a keyboard. P2-a2 tests AltGr with invented events |
| `cx.focus` from `on_start` | Works: a test of P2-a2 gives a text field the focus before the first view |
| Equal display lists of facade and bare `UiApp` | Planned test; only rectangles, focus and state were compared |
| M1 to M4 and E1 to E3 | Read, not written or compiled. M1 is now in macon-ui, see [P2-b2](#p2-b2) |

## 11. What the implementation changed

### P2-a1

| Subject | Plan | Now, and why |
|---|---|---|
| Text of a view error | "the window keeps the last good frame" for every rejected view | Only for a view or a window size that was rejected. After a paint error macon-ui shows an **empty** frame (`list_or_empty`, app.rs:1729), so the sentence would be wrong |
| English texts | "for the common cases" | Duplicate key and invalid window size; since the SDK exports `VirtualList` and `Canvas`, also a `key_of` that differs from its row and a focus loop between canvases. The other view errors (such as clip groups) keep the text of macon-ui, which is English since `a0822f4` (M3) |
| Comparing errors | "Compare the kind as well" | By value, except that any two invalid window sizes are the same failure. Comparing only the kind would hide a second duplicate key |
| GPU errors | "reported" | Once, like the others. The engine sends nothing after a good frame, so a frame counts as good when the next one starts without an outcome in between. A frame that has to be drawn again, misses parts or is hidden does not end the error: the engine can send the same one after it (engine:gpu/surface.rs:410, :200). Two surface errors are the same failure, because their text counts the failed frames (engine:gpu/frame.rs:24). Exhausted resources are reported as well, once, as a failure of their own, `Error::ResourceExhausted`. The engine is also silent when it tries a refused frame again (engine:runtime/loop_state.rs), so one long failure can be reported twice; none is lost |
| Cost of a failure | Not mentioned | One copy of the error, see [Budget](#budget) |
| First title | "asked after each rebuild" | The window opens with the title given to `new`; the function replaces it at the first size, before the first frame |
| `Error::source` | Not mentioned | Returns nothing, because the text already contains the error of the layer below |
| Shell | Adds shortcuts and messages | Only forwards, until P2-a2 |
| Allocation counter | `unsafe impl GlobalAlloc` in a crate with another lint level | The allocator of `stats_alloc`. The crate forbids `unsafe` like the workspace; `tests/policy.rs` checks that it does |
| A new method of `Ui` (section 9) | A line in API-POLICY.md | Also the lint `clippy::missing_trait_methods` on the shell, so that CI fails |

Still not checked: everything in section 10 that needs a real window. The runner ran on the headless loop of the engine,
which accepts a title and shows none.

### P2-a2

The signatures and the rules of section 3 are implemented as written.

| Subject | Plan | Now, and why |
|---|---|---|
| Cost of an unbound Ctrl+letter | One allocation for each bound Ctrl+letter, until M4 | None in ASCII. The shell does not ask `KeyChord::matches` (shortcuts.rs:285) about a chord with another ASCII character, so it uses `Shortcuts::iter` and not `lookup`. macon-ui still decides what matches |
| Cost of a message | Not mentioned | One `clone` each time a shortcut or `on_close` sends it, see [Budget](#budget) |
| Frame after the close message | Not mentioned | The shell asks for one. macon-ui does it after the message of a widget (app.rs:1354) and after a handled key (app.rs:1276), but not after `CloseRequested` (app.rs:1205), so a question about unsaved work would not have appeared |
| More than one mistake in the shortcuts | Not mentioned | `run` returns the first |
| `on_start` and the application's own `on_platform_event` | Not mentioned | The application sees the `Resized` first; its answer does not stop the message |
| `"Space"` alone | "Function and named keys are allowed" | Accepted, and documented: text fields get no spaces then. macon-ui has it as a named key, although it types a character like `"N"` does |
| Names that the exports lead to | `Key`, `NamedKey`, `Modifiers`, `TimerId` | Those are exported. `ChordKey`, `Placement`, `TabKey` and what the other variants of `PlatformEvent` hold are not, until an application needs one; adding a name is compatible |

Not checked: real keyboards and their layouts, and the close button of a real window.

### P2-a3

`screen` has the signature and the structure of section 3.

| Subject | Plan | Now, and why |
|---|---|---|
| What the next screen inherits | Focus tested, caret and scroll position inferred | All three are tested, with and without `screen`. The caret moves to the next screen without it, and starts at the end of the text with it |
| "The same rectangles" as the content as root | Without a limit | Except for `min_size` and `max_size` on the content: the root ignores its own (layouts.rs, rules of `layout`), the content of a screen is not the root. Documented and tested |
| Key of the content | Not mentioned | `screen` replaces it, as it replaces the size |
| Leaving a screen | Not mentioned | The state of its widgets is dropped. A screen that comes back starts without a focus, at the top, and with each caret at the end of its text |
| `cx.focus` "needs the path with the key" | No name to write the path with | `WidgetId` is exported in `macon::app`. An application could not name the argument of `UiCx::focus` before. Not in the prelude |
| Cost | Not mentioned | With the form of the counter, 1 to 6 allocations more for each input event, 5 for a frame without changes and 48 for one with a rebuild, see [Budget](#budget) |
| State of `form` | `saved`, false at the start | `unsaved`, false at the start. With `saved`, closing a form that nobody touched would ask about its changes |
| Title of `form` | The name, and `" *"` | `"Form"` instead of an empty name |
| `main` of `form` and `screens` | Builds the `Application` | Calls a function `application()`, so that the unit tests run the real shortcuts, title and close message of the examples. They need the private runner, which `tests/examples.rs` cannot reach |
| Mutant 10 | Key on the outer element, content not filled | Those two, and four more for `screen` (S1 to S6). Thirteen for the examples (E2 to E14) |

Not checked: the examples in a real window, and by a person.

### P2-b2

The SDK pins macon-ui [`c8685fe`](https://github.com/maconsw/macon-ui/tree/c8685fe20a9747f6e718707a17fb4288fdaa89f3),
the merge of its pull request #57 (P2-b1, M1a to M1e). macon-engine stays at `b77f1d0`, the commit that this macon-ui
pins, so `Cargo.lock` moved only the source of macon-ui. Nothing new is locked.

| Subject | Plan | Now, and why |
|---|---|---|
| Where the rules are | In macon-ui | As planned. The SDK has no clipboard code of its own: the shell gives the keys to the field with the focus and the answers to `UiApp`, and the runner gives macon-ui the `Context` of the engine as its host |
| Cut | Deletes the selection when the write was accepted; a refused write that the engine does not report can lose text | Stricter, and nothing is lost: macon-ui writes, reads the clipboard back in the same event, and deletes only when the answer has exactly the bytes it wrote. Any other answer turns the cut into a copy, for example when the system rewrites line breaks |
| Answers to a read | Not mentioned | They have to come right after the event that asked, as the engine sends them. A late one is dropped. The runner calls `UiApp::handle` once for each event of the engine and never `UiApp::post`, so the order is kept |
| API of macon-ui | Additions only | Also one change: `UiApp::handle` returns an `EventScope`, and `UiApp::post` takes it. The SDK ignores the scope and exports neither type, so applications see no change. The allocation counter and mutant A44 of the kit used the old signatures and were adapted |
| Clipboard from application code | `UiCx::set_clipboard_text` and `UiCx::request_clipboard_text` | They exist through `macon::app::UiCx`; the SDK adds no name. The answer reaches `Ui::on_platform_event` as `PlatformEvent::ClipboardText`. A shortcut's message can read, because it is sent while its key is handled; the start and close messages get `NotAllowed`, because the engine reads only during a key or a mouse button |
| Error type of the clipboard | Not mentioned | `ClipboardError` of the engine has no name in the SDK, like the other types in [ARCHITECTURE.md](ARCHITECTURE.md#engine-types-in-the-public-api) that are reachable through signatures. An application can use the results without naming it. Exporting it later is compatible |
| A shortcut on a key of the clipboard | The documentation of `shortcut` has to say so (section 9) | It does, and a test binds `Ctrl+V` |
| Clipboard in `form` | Clipboard in the example | Its fields get it from macon-ui; the example names the keys in its documentation. It has no button that copies: that would change its layout and the tests of P2-a3, and test nothing more of the SDK |
| Own English texts | Removed if M3 is in | M3 is not in `c8685fe`, so `error.rs` keeps them. It is in `a0822f4`, and they stay: they name the items of the SDK and say what the window shows |
| Tests | Through the headless loop | Six tests in `src/app/tests.rs`. Five drive the runner with the `FakeHost` of macon-ui, now like the engine: reads only during a key or a mouse button, and the answer right after the event. One runs the `form` example on the headless loop of the engine, whose clipboard is in memory. They cover copy, cut, paste, a cut that the clipboard did not take, pasted text through the filters of each field, text over the limit, reads refused outside a key, application code, and a shortcut before the field. The rules themselves are tested in macon-ui |
| The engine loop without fonts | Not mentioned | The new test is skipped without system fonts, like the three other tests on the loop. macon-ui makes its own fail instead. Failing here would need fonts installed in the CI of the SDK, which installs none; on the machine of the check the test ran |
| Mutants | Not mentioned | A54, the runner drops the answers of the clipboard; A55, the shell takes every key with Ctrl. See [MUTATIONS.md](MUTATIONS.md) |
| Cost | Not mentioned | `tools/allocations` gives the same numbers as in [Budget](#budget), for every event and every column |

Not checked: a real window, the clipboard of an operating system, and an input method, on any system. The clipboard
ran only with the `FakeHost` of macon-ui and the memory clipboard of the headless loop. The same holds for macon-ui and
the engine; the check by hand is still open there
([macon-engine#116](https://github.com/maconsw/macon-engine/issues/116)).

### P2-c

This part was written against macon-ui [`ad037f3`](https://github.com/maconsw/macon-ui/tree/ad037f3236c17a9c6359b9432158a3fd895bd7c9),
which pins macon-engine `95481b9`. The commits that the SDK pins now are in
[API-POLICY.md](../API-POLICY.md#compatibility).

| Subject | Plan | Now, and why |
|---|---|---|
| Options of the window (E1) | Minimum and maximum size, resizable, maximised, icon, position | `Application::min_size`, `resizable` and `icon`. The others wait until someone asks, as question 10 recommends |
| Theme of the system (E2) | A value at the start and an event | As planned. The value is `UiCx::system_theme`, which needed a change in macon-ui, because the engine sends no event for the mode at the start |
| Who follows the system | Open | The application, in a few lines: the example `window` shows them. An option of `Application` would have to replace the answer of `Ui::theme`, which belongs to the application |
| Values that cannot be used | Not mentioned | The engine refuses them before the window opens, and the SDK repeats none of its rules |

Not checked: a real window, on any system. The tests read the configuration that the engine gets, and send the event with
the `FakeHost` of macon-ui.
