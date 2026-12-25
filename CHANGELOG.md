# Changelog

Each release lists the macon-ui and macon-engine commits it was built against; the full table is in
[API-POLICY.md](API-POLICY.md#compatibility).

## 0.1.0-beta.1 (not released yet)

The first public preview. No version was released before it: 0.1.0-alpha.1 to 0.1.0-alpha.3 were steps of the work, and
this section replaces theirs. If you use a commit from that time, read
[Coming from an earlier commit](#coming-from-an-earlier-commit).

Upstream: macon-ui `ad037f3236c17a9c6359b9432158a3fd895bd7c9`, macon-engine
`95481b9b907fcef935f62d4dce65149d1da1c1ff`. Rust 1.96.0 or newer; only 1.96.0 is tested.

**Nothing in this version was checked in a real window by hand.** The tests run without a window, with simulated events. The
SDK is built and tested on Windows and Linux; macOS and phones are not tested.

The names in `macon::prelude` are in the Preview tier of [API-POLICY.md](API-POLICY.md#stability-tiers). All others are
experimental and can change in any release.

### Applications

- `Application` opens the window of a `Ui` and runs it: `new(title, state)`, `size`, `title(|state| ..)` for a title that
  follows the state, and `run`. `run(WindowConfig, app)` opens a window and adds nothing.
- `Application::shortcut("Ctrl+S", msg)` sends a message when a chord is pressed, also while a text field has the focus.
  A chord that cannot be read, is bound twice or is one plain character is an error of `run`. A shortcut on a key of the
  clipboard or of undo takes that key from the text fields.
- `Application::on_start(msg)` sends a message before the first view. With `Application::on_close(msg)` the window stays
  open until the application calls `UiCx::exit`.
- `Application::on_error` hears of failures: a view with a duplicate key, a GPU error, a frame out of GPU memory, and
  `Error::GpuUnavailable` when the engine stops trying to get a lost GPU back. Without it each is one line on standard
  error.
- `macon::Error` is the error of `run`, with the variants `Platform`, `View`, `Shortcut`, `PlainShortcut` and
  `GpuUnavailable`. `macon::app::EngineError` names the error inside `Platform`, which the texture calls return too.
- Options of the window, experimental: `min_size`, `resizable`, `icon` and `msaa`. A value that cannot be used is an error
  of `run`. The icon does nothing on macOS and Wayland.
- `Application::frame(WindowFrame::Custom)` removes the title bar of the system, and `UiCx::window_command` takes a
  `WindowCommand` to minimize, drag or show the system menu from a title bar of your own.
- `UiCx::system_theme` returns the light or dark mode of the system, and `PlatformEvent::SystemThemeChanged` tells of a
  change. `Ui::theme` does not follow it by itself. Linux never tells it.
- `screen(key, content)` is one screen of an application that has several. Focus, caret and scroll position do not move
  from one to the next.
- For `Ui::on_key` and `Ui::on_platform_event`, in `macon::app`: `KeyPress`, `Key`, `NamedKey`, `Modifiers`, `EventFlow`,
  `PlatformEvent`, `PointerButton`, `ButtonState`, `TimerId`, `Shortcuts`, `KeyChord` and `ChordParseError`. `WidgetId` is
  the argument of `UiCx::focus`, and `Proxy` wakes the application from a thread.

### Views

- Constructors: `column`, `row`, `stack`, `panel`, `label`, `button`, `input` and `textarea`. Those with children take an
  array, a `Vec` or an iterator.
- Methods of `ElementExt`: `headline`, `title`, `body`, `caption` and `mono` for text; `primary`, `secondary`, `danger` and
  `ghost` for buttons; `size`, `fill_width`, `fill_height`, `padding_xy`, `align_center`, `justify_center` and
  `justify_between` for layout.
- They build the same tree as the constructors and builders of macon-ui, and both can be mixed.

### Widgets

The names are in `macon::widgets`:

- Lists and tables: `ListView`, `ListSection`, `ListItem`, `ListHeader`, `VirtualList`, `VirtualRow`, `RowHeight`,
  `Table`, `TableColumn`, `TableRow`, `TableCell`, `SortOrder` and `table_rows_id`. Only the rows near the visible part are
  built. The user sizes the columns and sorts by a click on a title; the application keeps the order.
  `TableRow::widget` puts any element into a cell, and `Element::scroll_row` scrolls a wide table sideways.
- Split panes: `SplitPane`, `Pane` and `splitter_key`.
- Docks: `Dock`, `DockTab`, `DockTree`, `DockAction`, `DockTarget`, `DockSide`, `DockSpec`, `DockError`, `GroupId`,
  `SplitId`, `SplitAxis`, `WidgetKey`, `dock_tabs_key` and `dock_panel_key`. The user selects, closes and moves tabs with
  the mouse or the keyboard, and the application applies each `DockAction` or refuses it.
- Tabs and dialogs: `TabBar`, `Tab`, `Modal` and `Placement`, and `StatusBadge` with `Icon` for the state of a tab.
- `Checkbox` and `CheckState`: unchecked, checked or mixed.
- Images: `Image`, `ImageSource`, `ImageFit`, `ImageSampling` and `PixelRegion`. The application owns the textures, with
  `UiCx::create_texture`, `update_texture` and `destroy_texture`. In `macon::app`: `TextureHandle`, `TextureStatus`,
  `TextureFailure`, `DecodedImage`, `decode_png` and `DecodeLimits`. Only PNG files can be decoded.
- `Element::tooltip` shows a short text when the pointer rests on an element or Tab focuses it. Touch users do not see it.
- `Wrap`, `CursorIcon` and `KeyCapture` are arguments of builders.

### Text fields and the clipboard

- Copy, cut and paste, and undo and redo with Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z. `TextInput::masked` draws dots for a
  password, without copy, cut and undo; the text is not wiped from memory.
- `UiCx::set_clipboard_text` and `UiCx::request_clipboard_text` for the application, with `ClipboardError`. The answer
  arrives as `PlatformEvent::ClipboardText`. A read is allowed only while a key or a mouse button is handled.
- Not tested with the clipboard of an operating system or a real input method.

### Themes

- `Theme::light()`, `Theme::dark()` and `ThemeMode`. `Color` and `hex(0x0B6E4F)` set a colour of your own, and
  `SurfaceRole`, `BorderRole` and `ColorRole` pick one by its role. The names are in `macon::theme`.

### Drawing

- `Canvas`, `CanvasEvent` and `CanvasPaint`, with the names of `macon::drawing`: `DisplayList`, `RectPrimitive`,
  `TextPrimitive`, `PathPrimitive`, `PathBuilder`, `StrokeStyle`, `FillRule`, `Point` and `Rect`. A path that cannot be
  built is an error where it is made. `CanvasPaint::text_size` measures a text.
- The edges of paths are jagged without `Application::msaa(Msaa::Auto)`, which costs GPU memory for the whole window while
  a path is drawn: 31.6 MiB at 1920 x 1080 with 4 bytes for each pixel.

### Tests of an application

- `macon::testing`: `Harness` runs a `Ui` without a window, a GPU or fonts, and `dump_display_list` turns its picture into
  text. The options of `Application`, such as shortcuts, cannot be tested with it yet.

### Documentation

- [docs/GUIDE.md](docs/GUIDE.md) goes from `cargo new` to a list of tasks. The README lists the twelve examples.
- The licence is `MIT OR Apache-2.0`.

### Good to know

- **After a lost GPU device, create your textures again** at `PlatformEvent::GpuRestored`. Every earlier `TextureHandle` is
  invalid. This was tested with a simulated loss only.
- The environment variable `WGPU_BACKEND` (`dx12`, `vulkan`, ...) selects the graphics backend, also when it was set for
  another program. A value that the machine cannot satisfy is an error.
- While the window is minimized or covered, it does not redraw. Use a timer or a wake-up for background work.
- Alt with a letter does not insert text, except on macOS. Ctrl+Alt and AltGr do.
- On Windows the first finger, or the tip of a pen, acts as the mouse. A swipe does not scroll.
- A `Canvas` that holds the pointer can get `CanvasEvent::CaptureLost` instead of the release.
- A focused text field takes the keys of undo and redo, so they do not reach `Ui::on_platform_event`. `Ui::on_key` and the
  shortcuts come first.
- Rows, list items and `CanvasPaint` are not `UnwindSafe`, and `CanvasPaint` is not `Send` or `Sync`.

### Not in this version

- Names for `Menu`, `Select`, `Popup` and `Anchor`, and for the weight and style of a font. macon-ui has them.
- `.width(320.0)`, `.height(48.0)`, `.padding(16.0)` and `.center()`; [docs/FLUENT-GAP.md](docs/FLUENT-GAP.md) says what to
  write today.
- A package on crates.io.

### Coming from an earlier commit

- `macon::Error` was the error type of macon-engine and is an enum of the SDK now. Code that matches the variants of the
  engine matches `Error::Platform(error)` first. The methods of `UiCx` still return the error of the engine.
- `macon::app::run` returns the new `Error`.
- A lost GPU device is the engine's `DeviceLost` error, no longer `Device`. Code that matches `Device` for it still compiles
  but no longer matches.
- The user can move the tabs of a dock, so an application that applies only some of the actions receives
  `DockAction::Move` now.
- A horizontal wheel scrolls a `TabBar` in the other direction, the same as `scroll_row`.
- `VirtualRow`, `TableRow`, `ListItem`, `ListSection`, `ListView` and `CanvasPaint` are no longer `UnwindSafe` or
  `RefUnwindSafe`, and `CanvasPaint` is no longer `Send` or `Sync`.
- A rectangle covers each pixel by its centre, and one thinner than a pixel by its exact area, so edges and hairlines can
  look different.
- `PlatformEvent` has new variants, and `WindowConfig` has the new fields `msaa`, `min_size`, `resizable` and `icon`.
- The full list of small changes is in the history of this file, up to commit `eb6dae9`.
