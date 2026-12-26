# API policy

## Stability tiers

| Tier | What is in it | Promise |
|---|---|---|
| Stable | Nothing yet; starts with 1.0.0 | No breaking change within a major version |
| Preview | Everything in `macon::prelude`, and `macon::Error`, from 0.1.0-beta.1, except what their documentation calls experimental | Breaking changes only in a minor release, with a deprecation first when one is possible |
| Experimental | Every other public item: the names outside the prelude, and methods and fields documented as experimental, such as `Application::msaa` | May change in any release; every change is in the changelog |

The tiers are promises about releases of the SDK, not about upstream. macon-ui documents its whole API as
experimental, but the SDK pins its commit, so an incompatible upstream change reaches a Preview name only when the SDK
moves the pin, and then under the Preview rules. If upstream removes an item, a deprecation may not be possible; the
changelog says so. Until 0.1.0, each beta counts as a minor release here. A Preview item that takes or returns an
experimental type does not make that type Preview.

Items marked `#[doc(hidden)]`, the contents of `tests/`, the exact pixels an application draws, and the form of the text
that `macon::testing::dump_display_list` returns are not API.

## Versioning

The SDK follows [Semantic Versioning](https://semver.org) on its own schedule, independent of macon-ui and
macon-engine. Pre-releases are `0.1.0-alpha.N`, then `0.1.0-beta.N`. Cargo does not treat two pre-releases of one
version as incompatible, so pin an exact version or commit during that period.

Because the SDK re-exports upstream types, **an incompatible change of a re-exported upstream item is an
incompatible change of the SDK**, even when no SDK file changed.

## Deprecation

1. Add the replacement first, in the same release or an earlier one.
2. Mark the old item `#[deprecated(since = "...", note = "use ... instead")]` and list it in the changelog.
3. From 0.1.0-beta.1 on, keep it for at least one minor release; from 1.0.0 on, until the next major release.

During the alphas an item may be removed without a deprecation period, but never without a changelog entry. When
upstream removes an item first, the SDK cannot keep it and says so in the changelog.

## Re-exports

1. **By name, never by glob.** `pub use macon_ui::...::*` would make every upstream addition part of the SDK
   without a decision. `tests/policy.rs` rejects it.
2. **With a reason.** The source gives one for each re-export: the contract needs it, or a public builder takes
   or returns it.
3. **The item itself, not a copy.** No wrapper types and no parallel widget tree. `tests/prelude.rs` checks
   that each re-exported prelude name is the same type as upstream. The types of the SDK itself are `Application` and
   `Error`; [their rules](#application-facade) are below.
4. **Through public upstream paths only**, and macon-engine only through macon-ui (`macon_ui::engine`). The SDK
   has no direct dependency on macon-engine.
5. **A small prelude.** It holds what almost every application needs; the rest stays in its module. Adding a name
   is compatible, removing one is not. The prelude was reviewed for 0.1.0-beta.1 and did not change: each name is the
   contract, a way to run it, a constructor, or an argument of the common builders. `UiCx` stays in `macon::app`,
   because an application whose messages only change its state does not need it.
6. **Engine types are listed.** [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#engine-types-in-the-public-api)
   names every engine type the SDK exposes; adding one needs a reason there.

## Additions of the SDK

These rules are for the constructors and `ElementExt`. The application facade has [its own](#application-facade).

1. **Short forms only.** A constructor or a method of `ElementExt` calls public macon-ui API and nothing else. A
   constructor takes at least what the macon-ui function behind it takes. `screen` is the one constructor that has no
   single function behind it; [its rules](#screens) are below.
2. **Equivalence.** `tests/equivalence` compares every one with its macon-ui form, and fails when a new one has no case.
3. **`ElementExt` is sealed.** Only `Element` implements it, so a new method is a compatible change for implementors.
   It can still collide with a method of the same name in another trait that an application uses on `Element`; the
   changelog lists every new name.
4. **Short names are in the prelude** because they are meant to replace `Element::..` in every view. A local function or
   variable of the same name takes precedence over a glob import.

Examples use only `macon`. The compiler would not object to more, because examples share the dependencies of the
package, so `tests/policy.rs` checks it.

### Children

`column`, `row`, `stack` and `panel` take `impl IntoIterator<Item = Element<Msg>>`, where macon-ui takes a `Vec`. That
is a commitment: an array, a `Vec` and an iterator of elements stay accepted, in their order, and a constructor added
later that takes a list of children takes it in the same way. Going back to one collection type is an incompatible
change.

`tests/equivalence/arguments.rs` compares each form with the tree of macon-ui. Forms that do not compile today (a bare
`.collect()` or `.into()`, a list without children where nothing names the message type) are not part of the commitment.

### Screens

`screen(key, content)` returns a stack without a key that fills its container, with `content` as its only child, filled
and with the key `key`. This is a commitment, because applications write paths to widgets:

| Subject | Commitment |
|---|---|
| Path | The returned element, then `key`, then the content. At the root: `WidgetId::from_keys([key, ..])` |
| Identity | Two screens with different keys at the same place share no state. A screen that leaves the view is forgotten |
| Size | The returned element fills its container. The content fills that element as far as its own `min_size` and `max_size` allow; its width and height are replaced |
| Key of the content | Replaced by `key` |

`tests/screen.rs` checks this with the behaviour of macon-ui, and shows that the two obvious forms without `screen` fail.

### Application facade

`Application` has behaviour of its own, so it cannot be a short form. Its rules:

1. **The contract stays.** `Ui` is the trait of macon-ui, and `run(WindowConfig, app)` keeps working. `Application` is a
   second way to run the same state, not another kind of application.
2. **Nothing unasked.** An `Application` without options behaves like the `UiApp` of macon-ui, except that failures are
   reported. Shortcuts that are not pressed change nothing either. `src/app/tests.rs` sends the same events to both and
   compares layout, painting, state and focus after each.
3. **Every method of `Ui` is forwarded**, with its answer. A test covers each method, and a clippy lint rejects a method
   that is missing.
4. **Public API only.** The facade uses public items of macon-ui and, through it, of macon-engine. When it would have to
   repeat a rule of macon-ui, the change belongs there.
5. **One option, one method** that takes and returns the `Application`. The last call wins, except that each call of
   `shortcut` adds one. A new option is a compatible change and changes nothing for applications that do not use it.
   An option for the window takes the value that `WindowConfig` takes, not a `WindowConfig`: that would set the title and
   the size a second time. So `frame` takes a `WindowFrame`, which can also be set back, and `icon` a `DecodedImage`.
   `min_size` takes a width and a height, like `size`, and `msaa` takes an `Msaa`. `min_size`, `resizable`, `icon` and
   `msaa` are experimental, like the options of the engine behind them, and the engine decides which values are errors of
   `run`.
6. **`Error` is the only error type of the SDK.** It is `non_exhaustive`, so a new variant is compatible. Its variants
   hold upstream errors, so an incompatible change of those is one of the SDK. The texts are not API.
7. **Failures are not silent.** What does not end the application is reported once, when it starts. A mistake in a
   shortcut is an error of `run`, before the window opens. The SDK does not panic because of a mistake of the application
   and does not catch panics.
8. **Free when unused.** An event that starts no failure and sends no message of the facade costs no allocation more than
   in macon-ui alone, with the two exceptions that follow. The title costs what its closure allocates, after each view and
   after each event that the application receives and that is no input of the user. And a character outside ASCII with Ctrl, Alt or the logo key costs one allocation for each character that a shortcut binds with the
   same modifiers; other keys that are no shortcut cost nothing. **A message costs one `clone`** each time a shortcut or
   `on_close` sends it: what `Clone` of the message type allocates, so nothing for a message without owned data and
   one allocation for a `String` with text. `on_start` sends its message without a copy. A failure that starts costs one
   copy of the error, which is kept to recognise it when it comes again, and what the report allocates.
   `screen` costs what one more key in the path of a widget costs in macon-ui, which copies these paths at almost every
   event: [the numbers](docs/P2-DESIGN.md#budget). An application without it pays nothing.
   `tools/allocations` counts all of this except the start message, whose copies a test in `src/app/tests.rs` counts, and
   the default report.

### Messages of the facade

`shortcut`, `on_start` and `on_close` take a message and send it to `Ui::on_message`, like a widget. The method of the
application comes first every time. These rules are part of the API:

| Subject | Commitment |
|---|---|
| Text of a chord | What `KeyChord::parse` of macon-ui reads: modifiers and one key with `+` between them, in any case. A chord that is accepted today stays accepted and keeps its meaning |
| Match | The same key, whatever its case, with exactly the same modifiers. Once for each press, not for repeats |
| Order | `Ui::on_key` of the application, the shortcuts, then the widgets. So shortcuts work in a text field, which gets no text, and over a modal |
| Errors | A chord that cannot be read or is bound twice, and a character without Ctrl, Alt or the logo key. Accepting such a character later would be compatible. `focus_escape`, which is experimental, reads its chord by the same rules |
| `on_start` | Once, at the first size of the window and before the first `view`, whatever `Ui::on_platform_event` answers to that size |
| `on_close` | Each time the user asks, unless `Ui::on_platform_event` handled the request. The window closes only by `UiCx::exit`. Without `on_close` it closes when `Ui::on_platform_event` answers `Continue`, and stays open when that handled the request. `UiCx::exit` is no request and sends nothing, so a close button of the application sends the message itself |

Not promised: which character a keyboard layout reports. Some systems report AltGr as Ctrl and Alt, and a digit or a sign
with Shift can arrive as another character.

### Theme of the system

`UiCx::system_theme` and `SystemTheme` are experimental. The SDK reports the mode and never changes `Ui::theme` by itself,
so an application that ignores it looks the same in both modes. `None` means that the system does not tell, not that it is
light. `SystemTheme` is `non_exhaustive`, so a new mode is compatible.

### Drawing in a canvas

`macon::drawing` is experimental. Its names are the items of macon-engine, without helpers of the SDK. A path or a line
width that cannot be built is an `EngineError` where it is made, not a panic, and a painter leaves out that path only. A
path that was built can still be left out by the renderer, without an error: too large at the scale of the window, for
example, or over the resource budget.
[ARCHITECTURE.md](docs/ARCHITECTURE.md#what-a-canvas-can-draw) says which names are left out and why. A new one needs an
application that cannot do without it. `tests/paths.rs` checks the errors, so a change of them with a new pin is noticed.

## Upstream pins

`Cargo.toml` pins macon-ui to a full commit SHA, and `Cargo.lock` is committed. macon-engine has no pin of its
own here: its commit is the one macon-ui pins.

Reasons: neither project is on crates.io yet; a branch would let an upstream merge change or break the SDK with no
change here; and a commit is the only way to say exactly what a release was tested against. When both are
released, the pin becomes a version requirement.

To move the pin, in a pull request of its own:

1. Pick a commit of macon-ui `main` whose CI is green, and read the changes since the current pin.
2. Compare the public API of the two commits (the rustdoc of macon-ui at each). Look for removed or changed items
   the SDK re-exports, and for **new inherent methods of `Element` with the name of an SDK extension method**: the
   inherent one silently wins. Look also for **new methods of `Ui` with a default body**: `Application` has to forward
   them, or the method of the application never runs. The code compiles without that. The lint
   `clippy::missing_trait_methods` on the shell in `src/app/application.rs` stops CI; add the method there, and to
   `every_method_of_ui_is_forwarded` in `src/app/tests.rs`. Two smaller checks for `src/app/`: a new variant of
   `ChordParseError` needs an English text in `error.rs`; and `message_of` in `application.rs` takes for granted that
   `KeyChord::matches` never takes one ASCII character for another, except for its case.
3. Change `rev` in `Cargo.toml` and in `tools/allocations/Cargo.toml`, then run `cargo update -p macon-ui`. Nothing
   else in `Cargo.lock` should move except what macon-ui itself moved.
4. Update the table below and the changelog. `tests/policy.rs` fails when the table misses a locked commit.
5. Run the checks of CI, on Windows and Linux, and the allocation counter (`tools/allocations/Cargo.toml`).

## Compatibility

| SDK | macon-ui | macon-engine | Rust |
|---|---|---|---|
| 0.1.0-beta.1 (not released yet) | 0.1.0-beta.1 at `c6e665890f42845cea48c07910ac453342031db4` | 0.1.0-beta.1 at `e64c296a990fe1ea676c1ab3bd6dc151424f21d7` | 1.101.0 |

The Rust column is the minimum supported version, `rust-version` in `Cargo.toml`. It is the toolchain of
`rust-toolchain.toml`, the only one that is tested, and `tests/policy.rs` checks that the two are the same. Cargo refuses
to build the SDK with an older one. A newer one probably works. The minimum moves with the toolchain, and the changelog
says so.
