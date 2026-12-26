# Changelog

Each release lists the macon-ui and macon-engine commits it was built against; the full table is in
[API-POLICY.md](API-POLICY.md#compatibility).

## 0.1.0-beta.1 (not released yet)

The first public preview. No version was released before it: 0.1.0-alpha.1 to 0.1.0-alpha.3 were steps of the work, and
this section replaces theirs. If you use a commit from that time, read
[Coming from an earlier commit](#coming-from-an-earlier-commit).

Upstream: macon-ui `dfce26492d13db965b0d1d5c1b834444087bf254`, macon-engine
`647a7a1ff6a8209d54dad571c8c4dedec5dd9d2a`. Rust 1.101.0 or newer; only 1.101.0 is tested.

**Nothing in this version was checked in a real window by hand.** The tests run without a window, with simulated events. The
SDK is built and tested on Windows and Linux; macOS and phones are not tested.

The names in `macon::prelude` are in the Preview tier of [API-POLICY.md](API-POLICY.md#stability-tiers). All others are
experimental and can change in any release.

### Applications

- `Application` opens the window of a `Ui` and runs it: `new(title, state)`, `size`, `title(|state| ..)` for a title that
  follows the state, also while the window is minimized or covered, and `run`. `run(WindowConfig, app)` opens a window and adds nothing.
- `Application::shortcut("Ctrl+S", msg)` sends a message when a chord is pressed, also while a text field has the focus.
  A chord that cannot be read, is bound twice or is one plain character is an error of `run`. A shortcut on a key of the
  clipboard or of undo takes that key from the text fields.
- `Application::focus_escape("Ctrl+Shift+F7")`, experimental, changes the chord that takes the focus out of a widget that
  keeps Tab. The default is Ctrl+Shift+F6.
- `Application::on_start(msg)` sends a message before the first view. With `Application::on_close(msg)` the window stays
  open until the application calls `UiCx::exit`.
- `Application::on_error` hears of failures: a view with a duplicate key, a GPU error, a frame out of GPU memory, and
  `Error::GpuUnavailable` when the engine stops trying to get a lost GPU back. Without it each is one line on standard
  error, which a Windows program without a console does not have:
  [the guide](docs/GUIDE.md#a-release-for-windows) writes them to a file.
- `macon::Error` is the error of `run`, with the variants `Platform`, `View`, `Shortcut`, `PlainShortcut`,
  `GpuUnavailable` and, experimental, `ResourceExhausted` for a frame out of GPU memory. `macon::app::EngineError`
  names the error inside `Platform`, which the texture calls return too. `UiError`, with `LayoutError`, `ReconcileError` and
  `VirtualListError`, names the one inside `View`, so an application can tell a duplicate key from an invalid window size.
  These five names are experimental.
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
  the argument of `UiCx::focus`, and `Proxy` wakes the application from a thread. `ScrollDelta`, experimental, is the
  distance in `PlatformEvent::Scroll` and `CanvasEvent::Scroll`.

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
- Rows of different heights: `RowHeight::Estimated` with `VirtualRow::content`, which puts an element into a row of a
  `VirtualList`, but not another `VirtualList` or a `Table`: that one stays empty, and `Application::on_error` hears of it.
  Each row is as tall as its content, and the row that the user reads stays in place when rows above it are added, removed
  or change height. The keys of the rows have to follow the data, not the position. Rows of a `Table` are still equally tall.
- Scroll areas that stay at their end while content is added, for a chat or a log: `Element::follow_end`,
  `Element::on_end_change` and `UiCx::scroll_to_end`. The area stops following as soon as the user scrolls up, and then
  keeps what is read in place when content above it changes.
- Text in several styles that the user can select and copy: `Element::rich_text` with `RichText` and `TextRun`,
  experimental, and `UiCx::selected_text` and `UiCx::select_all_text` for a context menu of your own. A selection stays
  inside one element, and runs are not links.
- Split panes: `SplitPane`, `Pane` and `splitter_key`.
- Docks: `Dock`, `DockTab`, `DockTree`, `DockAction`, `DockTarget`, `DockSide`, `DockSpec`, `DockError`, `GroupId`,
  `SplitId`, `SplitAxis`, `WidgetKey`, `dock_tabs_key` and `dock_panel_key`. The user selects, closes and moves tabs with
  the mouse or the keyboard, and the application applies each `DockAction` or refuses it.
- Tabs and dialogs: `TabBar`, `Tab`, `Modal` and `Placement`, and `StatusBadge` with `Icon` for the state of a tab.
- Menus: `Element::menu` with `Menu`, `MenuItem` and `Anchor`, experimental. `Element::on_context_menu` gives the point
  where the user asks for a context menu, for example to copy from a rich text.
- `Checkbox` and `CheckState`: unchecked, checked or mixed.
- `Switch`, with `Element::switch`, experimental: a setting that is on or off and takes effect at once.
- `Slider`, with `Element::slider`, experimental: a number within a range, with an optional step. It sends each new value
  while the user drags.
- `RadioGroup`, with `Element::radio_group`, experimental: one choice out of a few. A single option cannot be disabled.
- `ProgressBar`, with `Element::progress_bar`, experimental: the part of a task that is done. It has no form for a task of
  unknown length.
- `Select`, experimental: one choice out of a list that opens from a button. `Select::button` goes into the form and
  `Select::menu` last into the root `stack`, while it is open. The options are `MenuItem`s.
- `Popup`, with `Element::popup`, experimental: any element next to an `Anchor`.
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
- Fonts of your own, experimental: `UiCx::load_font` loads a font file, `UiCx::system_font` finds a font of the system, and
  `UiCx::set_generic` makes a font the one of a whole family. `FontFamily::Font` with the `FontId` goes into
  `theme.typography.family` or `mono`, and `FontWeight` into `title_weight` and its neighbours, `Element::font_weight` and
  `TextRun::weight`. A font cannot be unloaded, and the window still needs a font of the system to open.
- Raised elements, experimental: `Element::elevation` with `Elevation`. `theme.elevation` holds an `ElevationLevel` for each
  level, with a `BoxShadow` outside and inside, a background and a border. Nothing is raised unless the application asks.
- Rounded corners, experimental: `Element::clip_children(true)` cuts the children of a card at its corners, and
  `Element::radius` on an image cuts the picture. For the pointer the corners stay square. At most four rounded cuts work
  inside each other. `.radius(theme.radius.full)` makes a button a pill and a square a circle.

### Focus ring and menus

- **The focus ring appears only when the focus comes from the keyboard.** A click or a touch does not draw it. Tab, the
  arrow keys, Home, End, Page Up, Page Down, or a key that the widget acts on show it. A focus set by `UiCx::focus`, or by
  a dialog or a menu that opens or closes, follows the last input. One set before any input, at the start, shows it.
  Text fields always show it, unless the ring is turned off. `theme.controls.focus_ring_always = true` draws it for every focused
  widget; it does not change the menus below.
- `Element::focus_ring(false)`, experimental, turns the ring off for one element, which keeps the focus and its keys. The
  application must then show the focus itself, or a keyboard user cannot see where it is.
- `theme.controls.focus_ring_width = 0` draws no ring at all.
- The ring of a widget at the edge of a scroll area, a split pane or a dock panel is no longer cut off: the sides without
  room are drawn inside the edge, and the layout does not change. A side that is scrolled out of view stays open, and a
  widget at the edge of the window can still lose part of its ring.
- In a `Menu` or `Select`, moving the pointer onto an item makes it the active item, so Enter picks the
  highlighted one. In one opened with the mouse, the first ↓ goes to the first item. Until a key is pressed or the pointer
  moves, nothing shows that the first item is active, and Enter picks it.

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

- [docs/GUIDE.md](docs/GUIDE.md) goes from `cargo new` to a list of tasks. The README lists the thirteen examples.
- The licence is `MIT OR Apache-2.0`.

### Good to know

- **After a lost GPU device, create your textures again** at `PlatformEvent::GpuRestored`. Every earlier `TextureHandle` is
  invalid. This was tested with a simulated loss only.
- The environment variable `WGPU_BACKEND` (`dx12`, `vulkan`, ...) selects the graphics backend, also when it was set for
  another program. A value that the machine cannot satisfy is an error.
- While the window is minimized or covered, it does not redraw. Use a timer or a wake-up for background work. The function
  given to `Application::title` runs after those too, so it is called more often than the view is built.
- Alt with a letter does not insert text, except on macOS. Ctrl+Alt and AltGr do.
- On Windows the first finger, or the tip of a pen, acts as the mouse. A swipe does not scroll.
- A `Canvas` that holds the pointer can get `CanvasEvent::CaptureLost` instead of the release.
- `Element::on_context_menu` on a `Canvas` with `on_event` takes the right click and the menu keys, and the event handler
  does not see them. Without it the handler gets them.
- A focused text field takes the keys of undo and redo, so they do not reach `Ui::on_platform_event`. `Ui::on_key` and the
  shortcuts come first.
- Rows, list items and `CanvasPaint` are not `UnwindSafe`, and `CanvasPaint` is not `Send` or `Sync`.

### Known limits

The main limits that come from macon-engine and macon-ui. The full lists are in the
[release notes of the engine](https://github.com/maconsw/macon-engine/blob/647a7a1ff6a8209d54dad571c8c4dedec5dd9d2a/docs/RELEASE_NOTES.md),
in Vietnamese, and in the
[README of macon-ui](https://github.com/maconsw/macon-ui/blob/dfce26492d13db965b0d1d5c1b834444087bf254/README.md#known-limits).

- **Screen readers cannot read an application.**
- **AMD and Intel GPUs were not tried on Windows.** The engine was checked in real windows on one Windows 11 machine with an
  NVIDIA GPU. On Linux it never opened a window on a real display, and macOS was never run.
- **Memory grows by about 4 MiB an hour** when an application draws 60 frames a second without a pause, on Windows with
  Vulkan and NVIDIA. The driver is the likely cause. `WGPU_BACKEND=dx12` may avoid it.
- **An idle window holds much memory**: 228 MiB for the process with Vulkan and 376 MiB with DirectX 12, measured by the
  engine at 1080p on one machine.
- Losing the GPU can leak memory. After `PlatformEvent::GpuUnavailable` the user may have to start the application again. In
  rare cases the graphics library can still end the process.
- A window draws every frame in full, even when little changed.
- One window for each application. Files dropped on it arrive only as `PlatformEvent::FilesDropped`, without the place of
  the drop, and not on Wayland, the web or a phone. The engine tested this without a real drag.
- An application cannot open its minimized window or ask for attention. A question that `Application::on_close` leads to
  stays unseen until the user opens the window; only the title can show it, in the task bar.
- A path that is too complex is left out, for example a filled chart of 10,000 points.
- A picture shown at less than half its size looks rough.
- A font without a bold face draws bold text as regular. Emoji that a font has only as SVG stay blank, and so do COLR v1
  emoji that are too complex or larger than 1024 pixels. Thai text does not break between words.
- Load fonts only from sources you trust. The known ways in which a damaged font makes drawing text very slow are blocked,
  and the glyphs concerned stay blank.

### Not in this version

- Names for the italic style of a font, for the alignment of a text in a canvas, and for the density of a theme
  (`Theme::with_density`). macon-ui or the engine has them.
- `.width(320.0)`, `.height(48.0)`, `.padding(16.0)` and `.center()`; [docs/FLUENT-GAP.md](docs/FLUENT-GAP.md) says what to
  write today.
- A package on crates.io.

### Coming from an earlier commit

- The minimum Rust version is 1.101.0. It was 1.96.0.
- `macon::Error` was the error type of macon-engine and is an enum of the SDK now. Code that matches the variants of the
  engine matches `Error::Platform(error)` first. The methods of `UiCx` still return the error of the engine.
- `macon::app::run` returns the new `Error`.
- `Application::on_error` gets a frame out of GPU memory as `Error::ResourceExhausted`. It was `Error::Platform` with the
  `Device` error of the engine.
- A lost GPU device is the engine's `DeviceLost` error, no longer `Device`. Code that matches `Device` for it still compiles
  but no longer matches.
- The user can move the tabs of a dock, so an application that applies only some of the actions receives
  `DockAction::Move` now.
- A horizontal wheel scrolls a `TabBar` in the other direction, the same as `scroll_row`.
- The focus ring is no longer drawn after a click or a touch, a ring width of 0 draws none, and menus react to the
  pointer and to the first ↓ differently: see [Focus ring and menus](#focus-ring-and-menus). A test that compares the
  text of `dump_display_list` after a click no longer finds the ring.
- `VirtualRow`, `TableRow`, `ListItem`, `ListSection`, `ListView` and `CanvasPaint` are no longer `UnwindSafe` or
  `RefUnwindSafe`, and `CanvasPaint` is no longer `Send` or `Sync`.
- A rectangle covers each pixel by its centre, and one thinner than a pixel by its exact area, so edges and hairlines can
  look different.
- `Element::radius` on an image cuts the picture too, not only its background and border.
- The smallest height of a button is `theme.controls.control_height`. It was always 32, the value of the built-in themes.
- A `Canvas` with both `on_event` and `on_context_menu` gets the message of the menu now, instead of the event.
- `PlatformEvent` has new variants, and `WindowConfig` has the new fields `msaa`, `min_size`, `resizable`, `icon`,
  `pinch` and `app_id`.
- On Windows, X11 and macOS, `Ui::on_platform_event` gets `FilesHovered`, `FilesDropped` and `FilesHoverCancelled` when the
  user drags files over the window, without being asked for.
- COLR v1 emoji are drawn. They were blank.
- A filled path made of many shapes that touch no longer has gaps along the shared edges, and is no longer left out for
  them. It can need up to about 4 times as many vertices, which count towards the resource budget of the engine.
- A glyph of a CFF font that asks for too much work stays blank, and so does every glyph of a font whose only outlines are in
  a CFF table that cannot be read.
- An application also builds the crate `glam`, a new dependency of macon-engine.
- The texts of macon-ui errors, such as `DockError`, are in English now, and so is the documentation of its public items.
  They were Vietnamese. Code that compares these texts no longer matches; compare the variants.
- With DirectX 12 or Vulkan, closing the window no longer waits for ever for a graphics driver that hangs: the window
  disappears, and the wait ends after at most 5 seconds. Tested with a simulation only.
- A glyph that a font builds from too many nested parts, or from a `VARC` table, stays blank. Such a font could freeze the
  application before.
- The full list of small changes is in the history of this file, up to commit `eb6dae9`.
