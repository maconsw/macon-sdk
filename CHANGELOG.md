# Changelog

Each release lists the macon-ui and macon-engine commits it was built against; the full table is in
[API-POLICY.md](API-POLICY.md#compatibility).

## Unreleased (0.1.0-alpha.3, Application SDK)

Upstream: macon-ui `ad037f3236c17a9c6359b9432158a3fd895bd7c9`, macon-engine
`95481b9b907fcef935f62d4dce65149d1da1c1ff`.

### Changed by the upstream pins

No name of the SDK changed. What an application can see (the one SDK code change is under "Changed" below):

- A window that loses its GPU device creates a new one instead of staying blank until the application restarts.
  `Ui::on_platform_event` gets two new events. At `PlatformEvent::GpuRestored` every earlier `TextureHandle` is invalid
  (`EngineError::InvalidHandle`): **an application that shows pictures has to create its textures again there.**
  `PlatformEvent::GpuUnavailable` means that no more attempts follow on their own and nothing is drawn;
  `Application::on_error` hears of it, see "Changed" below. There is no `RedrawRequested` while there is no device. The engine tested
  this with a simulated loss only. The example `settings` creates its picture again.
- The environment variable `WGPU_BACKEND` (`dx12`, `vulkan`, ...) now selects the graphics backend, also when it was set
  for another program. A value that the machine cannot satisfy is an error when the renderer is created.
- When the GPU fails while the window is set up, `run` returns `Error::Platform` (the engine's `Budget` or `Device`
  error). It was a line on standard error, and the window stayed open with a renderer that did not work.
- A surface that cannot be configured, for example wider than 8192 physical pixels, no longer panics. Each frame reports
  a GPU error or exhausted resources.
- A frame that runs out of GPU memory and also fails validation is now `FrameOutcome::ResourceExhausted`, not
  `GpuError`. `Application::on_error` still hears about it, see "Changed" below.
- Minimizing the window keeps the focus, the text being composed and the scroll positions.
- A filled rectangle takes its coverage from the centre of each pixel, so pixels on an edge or a rounded corner can differ.
- A list row whose text cannot be measured is laid out without that part, also when only the primary text fails.
- `macon::app::WindowConfig` has a new field `msaa`, off by default. Its type is `macon::app::Msaa`, see "Added" below.
- A frame makes 7 or 8 heap allocations fewer (the form of `tools/allocations`, on Linux).
- The window stays hidden until the first frame, so it no longer opens white. The first `RedrawRequested` comes before
  the first `FocusChanged`.
- While the window is minimized or covered, redraw requests are held and become one `RedrawRequested` when it shows
  again. Use a timer or a wake-up for background work.
- On Windows, timers keep running while the user drags or resizes the window, and also while a system menu opened by
  `WindowCommand::show_menu` is open. The menu opens right after the current event, and a new request for it while it
  is open is dropped. `UiCx::exit` while a system menu is open or the window is being dragged (from a timer, for
  example) closes the menu or ends the drag and quits at once. A menu requested while the Alt+Space menu is open or the
  window is being dragged is dropped.
- A key release that comes from a window always has `repeat: false`, also in the key events of a `Canvas`.
- If releasing a lost GPU device panics, the application does not crash: the engine reports
  `PlatformEvent::GpuUnavailable`. A surface that is lost after the window was covered or timed out several times no
  longer replaces the whole renderer at once.
- The user moves the tabs of a dock: by dragging one to another tab bar, to a side of a group or to an outer edge, or,
  with a tab bar focused, with Ctrl+Shift+Left/Right, Alt+Shift+arrow or Ctrl+Alt+Shift+arrow (to an outer edge of the
  dock). The dock sends `DockAction::Move` for all of them, so **an application that applies only some of the actions now
  receives `Move` from the user**. These keys on a tab bar reach `Ui::on_key` and the shortcuts first. Escape while a
  tab is being dragged cancels the drag and reaches neither of them. A tab held near an end of an overflowing tab bar
  scrolls the bar, and the focus follows the last panel that is moved out of a focused group. Not checked on a real
  window.
- `Element::scroll_row` lays its children out in a row and scrolls them sideways. A table inside it scrolls sideways,
  header and rows together, instead of shrinking its columns; in it, the text of a list row is clipped in the middle of
  a letter at the left edge instead of being dropped. Where the row is so low that its scroll bar would cover the
  table header, it has no thumb; wheel and keys still scroll. Not checked with a real touchpad or window.
- `TableRow::widget` puts any element, for example a button or a checkbox, in a cell of a table. Tab reaches only the
  widgets of the active row. Not checked on a real window.
- A splitter of a split pane or of a table header that is dragged or scrolled out of view keeps the drag.
- `TableRow` and `VirtualRow` are no longer `UnwindSafe` or `RefUnwindSafe`, because a row can now hold an element.
  Only code that carries a row across `std::panic::catch_unwind` notices.
- Tab, Shift+Tab and `UiCx::focus` reach a widget that a scroll view clips out entirely and scroll it into view; before,
  they skipped or refused it. A focused widget that is scrolled out keeps the focus, its keys and the text being
  composed. Tested with simulated events only.
- Typing, composing or moving the caret in a text field inside a scroll view keeps the caret line in view. Tested with
  simulated events only.
- The splitters of split panes, table headers and docks show the column or row resize cursor instead of the hand cursor.
- A table column can be aligned to the right with `TableColumn::align_end`. A click on a title can also sort the table
  (`TableColumn::sort`, `Table::on_sort`); the application keeps the order and sorts its own rows.
- Pixel sizes of clips, pictures, viewports and offscreen targets no longer get an extra pixel from `f32` rounding
  (25 dp at scale 1.2 is 30 pixels, not 31).
- A viewport that lies entirely outside its clip or the target no longer takes a texture or part of the GPU budget.
- A frame that only waits for the GPU to return the bytes of destroyed textures is retried less and less often, up to
  every 128 ms, and `PlatformEvent::Frame` reports it once instead of at every retry.
- On a window surface of the `PostMultiplied` kind, a frame over the resource budget is refused earlier and retried when
  memory comes back.
- On Windows and X11, a key that is already held when the window gets the focus does not arrive as a press, text or
  repeat until it is pressed again, with the limits in the release notes of the engine. After `UiCx::exit` no more
  events arrive.
- A lost GPU device is `Error::Platform` with the engine's new `DeviceLost` error, with the text
  `GPU device lost: <reason>`. It was the `Device` error. Code that matches `Device` or its text to find a lost device
  still compiles but no longer matches.
- Except on macOS, Alt with a letter (with or without Shift) no longer inserts text. The key still reaches the
  application. Ctrl+Alt and AltGr still type.
- A text field that loses the focus while an IME is composing keeps the unfinished text instead of dropping it, and so
  does pressing inside the composing field. Tested with simulated events only, not with a real IME.
- `textarea` and `TextArea` keep and show the tabs of their value, and no longer cut a value from the application that
  is longer than their byte limit.
- The window behaviour above is from the notes of the engine and was not checked on a real window here.
- A window wider or taller than 8192 physical pixels is drawn, up to the limit of the GPU and the resource budget.
- A rectangle with an empty side draws nothing. It left a faint line at fractional scales.
- A wrapping label no longer loses its last word at a fractional scale.
- U+001C to U+001E, U+0085 and U+2029 break a line in all text.
- `PlatformEvent::MaximizedChanged` is a new variant, sent to `Ui::on_platform_event`.
- `PlatformEvent::TextureStatus` is a new variant, sent to `Ui::on_platform_event`, only to an application that creates
  textures.
- While the user drags a splitter, turning the wheel over a scroll view around it keeps the splitter under the pointer.
- A split pane with `live` no longer loses the last step of a drag that ends before the next frame.
- A `TabBar` scrolls for a horizontal wheel or touchpad in the same direction as `scroll_row`: a positive `x` now goes
  towards the first tab. The vertical wheel is unchanged. Not checked with a real touchpad.
- `input`, `textarea`, `TextInput` and `TextArea` have undo and redo: Ctrl+Z, and Ctrl+Y or Ctrl+Shift+Z. Each sends
  `on_change` like typing. A focused field takes these keys even when there is nothing to undo, so **they no longer reach
  `Ui::on_platform_event` there**; `Ui::on_key` and the shortcuts still come first, and a shortcut on one of these keys
  takes it from the fields. Setting a value that differs from the text of the field clears the history. Tested with
  simulated events only.
- `TextInput::masked` draws dots for a password: no copy or cut, no undo, and the input method is off while the field
  has the focus. The application gets the real text, and it is not wiped from memory. Not checked on a real window.
- `CanvasPaint::text_size` measures a text, so a painter can centre it or align it to the right. **`CanvasPaint` is no
  longer `Send`, `Sync`, `UnwindSafe` or `RefUnwindSafe`**: a painter that passes it to another thread or into
  `std::panic::catch_unwind` has to pass the fields it needs, or wrap the closure in `AssertUnwindSafe`.
- `dump_display_list` prints ` weight=` and ` style=` for a text that is not regular and upright. The SDK has no names
  for the weight and style that `Element::font_weight` and `Element::font_style` of macon-ui take.
- A driver that hangs or runs out of memory while a lost GPU device is released no longer freezes the window (desktop,
  Vulkan and DirectX 12); it is reported as `PlatformEvent::GpuUnavailable`. From the notes of the engine, not tried with
  a real driver.
- In a window, a frame that does not fit the resource budget at all is still reported at every attempt, but the next
  requests are served less and less often, from 8 up to every 128 ms.
- A text event makes 3 heap allocations more than with macon-ui `833af13` (the form of `tools/allocations`, on Linux).
  The facade itself still adds nothing.
- macon-ui added `Menu`, `Select`, `Popup` and `Anchor`; macon-sdk does not re-export them yet, so the menu items below
  matter only to an application that depends on macon-ui directly.
- `Element::on_context_menu`, and `on_context_menu` of `ListItem` and `TableRow`, send a message with the position of a
  right click, or of the ContextMenu key or Shift+F10; the application opens a `Menu` at that `Anchor::Point`. Where an
  element has one, `Ui::on_platform_event` no longer gets that press and release, and a focused widget no longer gets
  those two keys; `Ui::on_key` and the shortcuts still come first, and a `Canvas` with `on_event` is unchanged. A right
  click outside an open menu neither closes it nor opens another one. Not checked on a real window.
- **`ListItem`, and with it `ListSection` and `ListView`, are no longer `UnwindSafe` or `RefUnwindSafe`**, because an item
  can now hold the closure of `on_context_menu`. Only code that carries one across `std::panic::catch_unwind` notices.
- `Element::tooltip` shows a short plain text next to an element 500 ms after the pointer rests on it or Tab focuses it.
  It takes no focus and blocks no click. A row of a list or table and a tab cannot have one, and touch users do not see
  it. Not checked on a real window.
- Typing a letter in an open `Menu` or `Select` goes to the next enabled item that starts with it, and the Down key on a
  focused `Select` button opens its list.
- On Windows, the first finger on a touch screen, or the tip of a pen, now acts as the pointer and the primary button;
  before, touch and pen were dropped. Other fingers are ignored, a swipe does not scroll, and a touch that Windows
  cancels as a palm can arrive as a click. Not tried on a touch screen or with a pen.
- A touch that the system cancels (on Windows: focus lost, Alt+Space, the window menu) no longer clicks the pressed widget
  or drops a dragged tab ([macon-ui#136](https://github.com/maconsw/macon-ui/issues/136)). The rule behind it holds for
  the mouse too: a release of the primary button after `PlatformEvent::PointerLeft`, with no `PointerMoved` in between,
  cancels the press. **A `Canvas` that holds the pointer then gets `CanvasEvent::CaptureLost` instead of the release**, and a
  slider or splitter keeps the last value it sent. Tested with simulated events only.
- A touch goes on when the mouse leaves the window while the finger is down. Not tried on a touch screen.
- `PlatformEvent::SafeAreaChanged` is a new variant, sent to `Ui::on_platform_event` on Android and iOS only: how much of
  each edge the system covers. Nothing insets the layout by it, and it requests no frame by itself. The engine also
  loads the system fonts there. The SDK is not tested on phones.
- In multi-line Arabic or Hebrew text without a `max_width`, a short line is now aligned to the right edge of the text box
  instead of the left, and the caret, the selection and the drawing follow. Measured sizes and left-to-right text do not
  change.
- A rectangle with a side thinner than one physical pixel now covers each pixel by its exact area, so hairlines look
  fainter than before, and its corner radius is ignored. There is no way to get the old drawing back. This is the
  exception to the rule above about the centre of each pixel.
- When the window surface gives no image, or a frame fails before it is presented, several times in a row, the first
  retry is still immediate and the later ones are spaced from 8 up to 128 ms. Not reproduced on a real window.
- `macon::app::WindowConfig` has the new fields `min_size`, `resizable` and `icon`. Their defaults keep the window as it
  was. A minimum that is negative or not finite, and an icon that is not a square of 16 to 256 pixels, are errors of
  `run`, before the window opens.
- `PlatformEvent::SystemThemeChanged` is a new variant, sent to `Ui::on_platform_event` when the user changes the light or
  dark mode of the system, and `UiCx::system_theme` reads the mode, also at the start. macon-ui does not change
  `Ui::theme` by it. Not checked on a real window.

### Changed

- `Application::on_error` also reports `FrameOutcome::ResourceExhausted`, as `Error::Platform` with the engine's `Device`
  error, so that a frame out of GPU memory is not silent. This includes frames that were not reported before: out of
  memory without a validation error, over the resource budget, or a full glyph atlas. It is reported once until a good
  frame, apart from GPU errors, and by default is one line on standard error.
- `Application::on_error` hears when the engine stops trying to get a GPU back, as the new variant
  `Error::GpuUnavailable` with the engine's error. It was silent: the application learned of the loss only. A later focus
  or show of the window gets one more attempt, so `PlatformEvent::GpuRestored` can still arrive, for
  `Ui::on_platform_event` only. Not checked with a real loss of a device.
- `Application::on_error` reports a GPU error again after `PlatformEvent::GpuRestored`, also when it is the same as the
  one before. A second lost device was silent when the engine noticed it outside a frame.

### Added

- Names for a title bar that the application draws, in `macon::app`: `WindowFrame` for `WindowConfig::with_frame`,
  `WindowCommand` for `UiCx::window_command`, and `PointerButton` and `ButtonState`. And in `macon::widgets`: `Canvas` and
  `CanvasEvent`, because only a canvas tells the application that the user drags. Not checked on a real window.
- `Application::frame(WindowFrame::Custom)`: opens the window without the title bar of the system, and keeps the shortcuts,
  `on_close`, the title and the error reports. Without it nothing changes. Give `on_close` the message of the close button,
  because `UiCx::exit` does not send it. The example `header` does.
- Names for tables, in `macon::widgets`: `Table`, `TableColumn`, `TableRow`, `TableCell` and `table_rows_id` for
  `Element::table`, and `VirtualList`, `VirtualRow` and `RowHeight` for its rows. `SortOrder` for `TableColumn::sort`,
  also not in the prelude.
- Names for areas with splitters that the user drags, in `macon::widgets`: `SplitPane`, `Pane` and `splitter_key` for
  `Element::split_pane`.
- Example `header`: a title bar that the application draws. None of the names above is in the prelude.
- Names for checkboxes, in `macon::widgets`: `Checkbox` for `Element::checkbox`, and `CheckState`, which is unchecked,
  checked or mixed. The application keeps the state. A click anywhere in the element or the space key sends the message.
- Names for images. In `macon::widgets`: `Image` for `Element::image`, `ImageSource`, `ImageFit`, `ImageSampling` and
  `PixelRegion`. In `macon::app`, for the textures in them: `DecodedImage` and `TextureHandle` for the new
  `UiCx::create_texture`, `UiCx::update_texture` and `UiCx::destroy_texture`, `decode_png` and `DecodeLimits` for PNG
  files, and `TextureStatus` and `TextureFailure` for the answer of the GPU in `PlatformEvent::TextureStatus`. The
  application owns its textures and destroys them. `UiCx::max_texture_dimension` is new too.
- Example `settings`: checkboxes, and a picture that follows them. None of these names is in the prelude, and none of
  this was checked on a real window.
- `macon::drawing`, experimental: names to draw rectangles, lines and text in a `Canvas` with: `DisplayList`,
  `RectPrimitive`, `TextPrimitive`, `Point` and `Rect`. And `macon::widgets::CanvasPaint`, the argument of the painter. None
  is in the prelude. The new example `meter` uses them, and it was not checked on a real window.
- Paths in a `Canvas`, for slanted lines, curves and icons. In `macon::drawing`, experimental and not in the prelude:
  `PathBuilder`, `PathPrimitive` for `DisplayList::push_path`, `StrokeStyle` and `FillRule`. A path that cannot be built,
  for example from a value that is not a number, is an `EngineError`; the painter leaves it out and draws the rest. The
  edges of a path are jagged unless the window takes more samples, see the next entry.
- `Application::msaa(Msaa::Auto)` and `macon::app::Msaa`, experimental and not in the prelude: smooth edges for paths.
  Without the option nothing changes. A frame with a path then needs memory of the GPU for the whole window, 31.6 MiB at
  1920 x 1080 with 4 bytes for each pixel; a frame without one needs none. Over the resource budget the paths are jagged
  again, and nothing is reported. A GPU without support is `Error::Platform` with `EngineError::Unsupported`.
- Example `chart`: a line chart with an icon and smooth edges. Not checked on a real window.
- Options for the window, experimental: `Application::min_size(width, height)` for the smallest size that the user can
  drag to, `Application::resizable(false)` for a window of a fixed size, and `Application::icon(DecodedImage)`. Without
  them nothing changes. A minimum or an icon that cannot be used is `Error::Platform` with `EngineError::InvalidSize`,
  before the window opens. The icon does nothing on macOS and Wayland.
- `macon::app::SystemTheme`, experimental and not in the prelude: the light or dark mode of the system, which
  `UiCx::system_theme` returns, from the first event on, and `PlatformEvent::SystemThemeChanged` holds. The application
  keeps it in its state and answers `Ui::theme` with it; nothing follows the system without that. Linux never tells it.
- Example `window`: an icon, a smallest size and the theme of the system. Neither the options nor the theme were checked
  on a real window.
- `macon::app::EngineError`, experimental and not in the prelude: the name of the error that the texture calls of `UiCx`
  and `decode_png` return and that `Error::Platform` holds, so that an application can tell their failures apart.
- Names for docks, experimental, in `macon::widgets`: `Dock`, `DockTab`, `DockTree`, `DockAction`, `DockTarget`,
  `DockSide`, `DockSpec`, `DockError`, `GroupId`, `SplitId`, `SplitAxis`, `dock_tabs_key` and `dock_panel_key` for
  `Element::dock`, and `WidgetKey`, the name of macon-ui's `id::Key`, for the panels. None of these names is in the prelude, and docks were
  not checked on a real window.
- Names for the status badge of a tab, which `Tab::status` and `DockTab::status` take: `macon::widgets::StatusBadge` and
  `Icon`, and `macon::theme::ColorRole`, experimental. None is in the prelude.
- [docs/GUIDE.md](docs/GUIDE.md), "Your first application": from `cargo new` to a list of tasks with tabs, a list that
  scrolls, a dialog, themes, a timer, a thread and the clipboard, and what to do when something goes wrong. The tests
  compile its Rust blocks. The README lists the requirements.
- Example `todo`: the finished application of the guide. Tested without a window only.
- `macon::testing`, experimental and not in the prelude: `Harness`, which runs an application in a test without a window, a
  GPU or fonts, and `dump_display_list`, which turns its picture into text. It runs a `Ui`, not an `Application`, so there
  are no shortcuts, start and close messages, title or error reports. The guide has a section about it.
- Names for arguments that a builder of an exported type takes and that had no name in the SDK, experimental and not in the
  prelude. In `macon::widgets`: `Placement` for `Modal::placement`, `Wrap` for `TextArea::wrap`, `ListHeader` for
  `VirtualRow::Header`, `CursorIcon` for `Element::cursor_icon` and `Canvas::cursor`, and `KeyCapture` for
  `Element::key_capture` and `Canvas::key_capture`. In `macon::theme`: `SurfaceRole` for `Element::surface` and
  `BorderRole` for `Element::border`.
- Names for what an application keeps or compares, also experimental and not in the prelude: `macon::app::Proxy`, which
  `UiCx::proxy` returns and a background thread wakes the application with; `macon::app::ClipboardError`, the error of the
  clipboard calls and of `PlatformEvent::ClipboardText`; and `macon::theme::ThemeMode`, the type of `Theme::mode`.
- Names to set a colour of a theme, experimental and not in the prelude: `macon::theme::Color`, the type of the fields of
  `Theme::colors`, and `macon::theme::hex`, which writes one as `hex(0x0B6E4F)`. The guide shows both, and how to check the
  contrast of the result.
- Example `files`: a split pane and a table of 5000 files, with columns that the user sizes and sorts, a selection, and
  a checkbox in each row. Not checked on a real window.
- Example `workspace`: a dock with tabs that the user drags, splits and closes, a status badge, and a layout that is
  saved in memory, loaded and reset. Not checked on a real window.

- Copy, cut and paste in text fields, from macon-ui: `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+Insert`, `Shift+Delete` and
  `Shift+Insert` in `input`, `textarea`, `TextInput` and `TextArea`. Pasted text goes through the same filters and
  limits as typed text. A cut deletes the selection only when the clipboard reads back exactly the text it wrote, and
  is a copy otherwise. Tested without a window only, not with the clipboard of an operating system.
- The clipboard for application code, from macon-ui: `UiCx::set_clipboard_text` and `UiCx::request_clipboard_text`; the
  answer comes to `Ui::on_platform_event` as `PlatformEvent::ClipboardText`. A read is allowed only while a key or a
  mouse button is handled, so it works in the message of a shortcut and not in the start or close message.
- The documentation of `Application::shortcut` says that a shortcut on a key of the clipboard takes it from text fields.

- Licence `MIT OR Apache-2.0`: `LICENSE-MIT`, `LICENSE-APACHE`, `license` in `[workspace.package]` and inherited by the
  member crate. `publish = false` is unchanged.
- `macon::widgets::{ListItem, ListSection, ListView}`: named re-exports for `Element::list`, needed by the Native
  Gallery. The prelude is unchanged.

- `macon::app::Application`, also in the prelude: opens the window of an application and runs it. `new(title, state)`,
  `size(width, height)` (default 800 x 600), `title(|state| ..)` for a title that follows the state, `on_error(..)` and
  `run()`.
- `Application::shortcut("Ctrl+S", msg)`: sends a message when a chord is pressed, after the `on_key` of the application
  and before the widget with the focus. A chord that cannot be read, is bound twice or is one plain character is an error
  of `run`.
- `Application::on_start(msg)`: sends a message once, before the first view.
- `Application::on_close(msg)`: sends a message when the user asks to close the window, which then stays open until
  `UiCx::exit`.
- `macon::constructors::screen(key, content)`, also in the prelude: one screen of an application that has several. The
  focus, the caret and the scroll position of a screen do not move to the next one of the same shape. The key is part of
  the path to every widget inside.
- `macon::app::WidgetId`, the argument of `UiCx::focus` and `UiCx::scroll_into_view`. It is not in the prelude.
- Examples `form` and `screens`. `counter` and `hello` run with `Application`.
- Names for an application that overrides `on_key` or `on_platform_event`, in `macon::app`: `KeyPress`, `EventFlow`,
  `PlatformEvent`, `Key`, `NamedKey`, `Modifiers`, `TimerId`, `Shortcuts`, `KeyChord`, `ChordParseError`. And in
  `macon::widgets`: `Modal`, `TabBar`, `Tab`. None of them is in the prelude.
- `Application` reports failures that were silent before, such as a view with a duplicate key: one line on standard
  error for each, also in release builds, with line breaks in the text escaped. `on_error` replaces that.

### Fixed

- API-POLICY.md said that a path that cannot be drawn is an error where it is made. That holds for one that cannot be
  built. The renderer can still leave out a path that was built, and the documentation of `macon::drawing` now says so.
- The README said that the tabs of a dock cannot be dragged. They can, and the application gets `DockAction::Move`.
- `docs/FLUENT-GAP.md` described earlier commits of macon-ui and macon-engine. Its line numbers and statements are now
  those of the pinned commits.

### Changed (incompatible)

- `macon::Error` is an enum of the SDK, with the variants `Platform`, `View`, `Shortcut` and `PlainShortcut`. It was the
  error type of macon-engine, which is now inside `Error::Platform`. `fn main() -> Result<(), macon::Error>` stays as it is. Code that matches the
  variants of the engine matches `Error::Platform(error)` first. The methods of `UiCx` still return the engine error.
- `macon::app::run` is a function of the SDK. It takes the same arguments and returns the new `Error`.

## Unreleased (0.1.0-alpha.2, Fluent API Core)

Upstream: the same commits as 0.1.0-alpha.1.

### Added

- `macon::constructors`: `column`, `row`, `stack`, `panel`, `label`, `button`, `input` and `textarea`.
  Those with children take an array, a `Vec` or any other `IntoIterator` of elements: `column([label("a"), row([])])`.
- `macon::fluent::ElementExt`: methods of `Element` for text roles (`headline`, `title`, `body`, `caption`, `mono`),
  button tones (`primary`, `secondary`, `danger`, `ghost`) and layout (`size`, `fill_width`, `fill_height`,
  `padding_xy`, `align_center`, `justify_center`, `justify_between`).
- `macon::prelude` exports the constructors and `ElementExt`.
- Example `counter`.

## Unreleased (0.1.0-alpha.1, Foundation)

Upstream: macon-ui `1124a1153518334065f688e3dd2ac5797928704f`, macon-engine
`b77f1d0e69329029afcd4a032f868d235b50ba9b`.

### Added

- Package `macon-sdk` with the library `macon`.
- `macon::prelude` and the modules `app`, `layout`, `theme` and `widgets`: named re-exports of macon-ui items.
- `macon::Error`, the error type of `run`.
- Example `hello`.
