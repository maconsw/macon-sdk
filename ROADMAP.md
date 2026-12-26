# Roadmap

Current order of work: P0, P1, P2, P3. Not started, on purpose: an engine ABI, a command-line tool, a WebAssembly
playground, and closing the engine source.

| Milestone | Planned version | State |
|---|---|---|
| P0 SDK Foundation | 0.1.0-alpha.1 | Merged, not released |
| P1 Fluent API Core | 0.1.0-alpha.2 | The part that needs no macon-ui change is done ([state of each method](docs/FLUENT-GAP.md)) |
| P2 Application SDK | 0.1.0-alpha.3 | Done, not released: `Application`, `screen`, the examples, the clipboard in text fields and for application code, window options and the theme of the system ([plan](docs/P2-DESIGN.md)) |
| P3 Gallery Integration | 0.1.0-alpha.4 | Started: the native gallery depends on a pinned commit of the SDK |
| P4 Advanced API | | Started ([what is done](#p4-advanced-api)) |
| P5 SDK Distribution | 0.1.0-beta.1, the public developer preview | Started: the version, the changelog and the package data are ready. The tag and the release wait for the project owner |
| P6 Engine Isolation | | Not started |

1.0.0 is the first stable release. Every release records the macon-ui and macon-engine commits it works with.

## P0 SDK Foundation

Repository, workspace, pinned dependency, public exports, prelude, API policy, CI on Windows and Linux.

Done when Hello World builds through the SDK alone.

## P1 Fluent API Core

Constructors, layout helpers, typography roles, button tones, short forms for padding and size. Needs one small
change in macon-ui for `.width(320.0)`, `.height(48.0)` and `.padding(16.0)`.

Done when the old and the new API build equivalent element trees.

- [x] P1-a: constructors, text roles, button tones, and the layout helpers that only call public macon-ui API. The tests
  compare each with the macon-ui form.
- [ ] `.width(320.0)`, `.height(48.0)` and `.padding(16.0)`: wait for the change in macon-ui, which needs the approval of
  the project owner.
- [ ] `.center()`: waits for the project owner to choose its meaning
  ([Q2](docs/FLUENT-GAP.md#q2-what-does-center-centre)).

## P2 Application SDK

Application facade, window API, themes, lifecycle, shortcuts, clipboard, errors. The `Ui` contract (`Msg`,
`update`, `view`) stays. The vocabulary of `Ui::on_key` and `Ui::on_platform_event` is exported here.

Done when Counter, Form and an application with several screens run. **Reached with P2-a3**: they are the examples
`counter`, `form` and `screens`. Tests run all three on the test harness of macon-ui, and `form` and `screens` also on
the event loop of the engine without a window. Nobody has used them in a real window yet. The clipboard came with P2-b,
and the window options with P2-c, so the list of the milestone is complete
([P2-DESIGN.md](docs/P2-DESIGN.md#7-order-of-work)).

- [x] Design: [docs/P2-DESIGN.md](docs/P2-DESIGN.md)
- [x] P2-a: SDK only.
  - [x] P2-a1: facade, errors, title.
  - [x] P2-a2: start and close messages, shortcuts.
  - [x] P2-a3: screens, and the examples on the facade.
- [x] P2-b: clipboard.
  - [x] P2-b1: in macon-ui: copy, cut and paste in `TextInput` and `TextArea`, and `UiCx::set_clipboard_text` and
    `UiCx::request_clipboard_text` for application code.
  - [x] P2-b2: the SDK pins that macon-ui; tests of the clipboard through `Application` and with the `form` example.
    Tested without a window only: not with the clipboard of an operating system, a real window or a real input method.
- [x] Names of macon-ui for a title bar that the application draws, tables and split panes, approved by the project owner on
  2026-12-23. The example `header` uses the first; nobody has used it in a real window yet.
- [x] `Application::frame`, for a title bar that the application draws, with everything else that `Application` does.
- [x] Names of macon-ui for checkboxes, images and their textures. The example `settings` uses them; nobody has used it in
  a real window yet.
- [x] Names of macon-ui for docks and for the status badge of a tab. Not checked on a real window.
- [x] Names for arguments that had none, such as `Placement` and `Wrap`, and for what an application keeps, such as `Proxy`.
- [x] Names of macon-ui for switches, sliders, radio groups, progress bars, select boxes and popups. Not checked on a real
  window.
- [x] P2-c: a smallest size, a fixed size and an icon for the window, and the theme of the system. The example `window`
  uses them; nobody has used it in a real window yet.

## P3 Gallery Integration

Move the native gallery to the SDK; examples; documentation in English and Vietnamese. The snippets of the website
come from tested code.

## P4 Advanced API

Margin, custom typography, password input, form validation, design tokens, custom themes. Some of it needs work in
macon-ui or macon-engine.

- [x] `macon::testing`: an application runs in a test without a window. Experimental. It runs a `Ui`, so the options of
  `Application`, such as shortcuts, cannot be tested with it yet.
- [x] Custom themes, the colours: an application sets the fields of `Theme::colors` and checks their contrast.
- [x] Custom themes, the fonts and the elevation: an application loads a font file, chooses the family and the weights of a
  theme, and sets the look of raised elements. Nobody has checked it in a real window yet.
- [x] Drawing in a `Canvas`: rectangles, lines, paths and text, and the size of a text. The examples `meter` and `chart` use
  them. `Application::msaa` makes the edges of paths smooth; nobody has checked it in a real window yet. The rest is
  [left out for now](docs/ARCHITECTURE.md#what-a-canvas-can-draw).

## P5 SDK Distribution

Versioning, release automation, distribution, compatibility matrix, sample application.

Done when an outside developer can install the SDK and build with it.

## P6 Engine Isolation

Research: a versioned ABI, binary distribution, the SDK licence terms that go with it, and options for a private
engine. The engine source can only close after the SDK builds without it.

## Starting checklist

- [x] Create the repository
- [x] Rust workspace
- [x] SDK crate (package `macon-sdk`, library `macon`)
- [x] README, ROADMAP, API-POLICY
- [x] Pin macon-ui
- [x] CI on Windows and Linux
- [x] Prelude
- [x] Fluent extension trait (P1-a; the rest of P1 is listed above)
- [x] Hello World, Counter, Form, Screens, Header, Settings, Meter, Files, Workspace, Todo and Window examples
- [x] Compatibility tests for the current API (type identity, the `Ui` contract, tree equivalence)
- [x] Native gallery on the SDK (P3; the rest of the milestone is open)
- [ ] First SDK release, 0.1.0-beta.1. The alphas in the table above were steps of the work and were never released

## Open decisions

- **License**: decided by the owner: `MIT OR Apache-2.0` (files `LICENSE-MIT`, `LICENSE-APACHE`). No release before the owner decides on it; `publish = false` stays.
