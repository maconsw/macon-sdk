//! Every name of the prelude resolves and has a reason to be there. The names of upstream items are those items
//! themselves, not copies; the constructors can stand in for the upstream constructors. `Application`, `run` and
//! `Error` belong to the SDK, so their signatures are checked.

use macon::prelude;
use macon_ui::engine;

/// The smallest application, written against the prelude's `Ui`.
struct Probe;

impl prelude::Ui for Probe {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> prelude::Element<()> {
        prelude::Element::label("probe")
    }
}

/// The names that `src/prelude.rs` exports, read from its `pub use` lines.
fn exported_names() -> Vec<&'static str> {
    let mut names: Vec<_> = include_str!("../src/prelude.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .map(|path| {
            let name = path.trim_end_matches(';').rsplit("::").next().unwrap();
            assert!(
                name.chars().all(char::is_alphanumeric),
                "the prelude lists one name per line: `{path}`"
            );
            name
        })
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn every_group_of_the_prelude_states_its_reason() {
    let mut above = "";
    for line in include_str!("../src/prelude.rs").lines() {
        if line.starts_with("pub use ") {
            let explained = above.starts_with("// ") || above.starts_with("pub use ");
            assert!(explained, "no reason above `{line}`");
        }
        above = line;
    }
}

#[test]
fn every_prelude_name_is_the_item_it_stands_for() {
    let mut checked = Vec::new();

    // `|x| x` only type-checks when both sides are the same type.
    macro_rules! same_type {
        ($name:ident, $upstream:ty) => {{
            let _: fn(prelude::$name) -> $upstream = |x| x;
            checked.push(stringify!($name));
        }};
    }
    same_type!(Align, macon_ui::layouts::Align);
    same_type!(Insets, macon_ui::layouts::Insets);
    same_type!(Justify, macon_ui::layouts::Justify);
    same_type!(Length, macon_ui::layouts::Length);
    same_type!(Size, engine::geometry::Size);
    same_type!(TextRole, macon_ui::components::TextRole);
    same_type!(Theme, macon_ui::themes::Theme);
    same_type!(Tone, macon_ui::components::Tone);
    same_type!(WindowConfig, engine::platform::WindowConfig);

    let _: fn(prelude::Element<u8>) -> macon_ui::components::Element<u8> = |x| x;
    checked.push("Element");

    // `Probe` implements the prelude's trait; this accepts only implementors of the upstream one.
    fn upstream_ui<A: macon_ui::runtime::Ui>(_: &A) {}
    upstream_ui(&Probe);
    checked.push("Ui");

    let _: fn(engine::platform::WindowConfig, Probe) -> Result<(), macon::Error> =
        prelude::run::<Probe>;
    checked.push("run");

    let _: fn(prelude::Application<Probe>) -> macon::app::Application<Probe> = |x| x;
    let _: fn(&'static str, Probe) -> prelude::Application<Probe> = prelude::Application::new;
    let _: fn(prelude::Application<Probe>) -> Result<(), macon::Error> = prelude::Application::run;
    checked.push("Application");

    // Both sides coerce to the same function pointer type, so the SDK accepts what upstream accepts.
    type Tree = prelude::Element<u8>;
    macro_rules! accepts_the_same {
        ($name:ident, $ty:ty) => {{
            let _: [$ty; 2] = [prelude::$name, macon_ui::components::Element::$name];
            checked.push(stringify!($name));
        }};
    }
    accepts_the_same!(column, fn(Vec<Tree>) -> Tree);
    accepts_the_same!(row, fn(Vec<Tree>) -> Tree);
    accepts_the_same!(stack, fn(Vec<Tree>) -> Tree);
    accepts_the_same!(panel, fn(Vec<Tree>) -> Tree);
    accepts_the_same!(label, fn(String) -> Tree);
    accepts_the_same!(button, fn(String, u8) -> Tree);

    // Containers accept more than upstream: an array, or anything else with elements in it.
    let _: [fn([Tree; 2]) -> Tree; 4] = [
        prelude::column,
        prelude::row,
        prelude::stack,
        prelude::panel,
    ];

    // These two also wrap the description of the widget, so they take the arguments of its constructor.
    type Field = fn(&'static str, fn(String) -> u8) -> Tree;
    let _: Field = prelude::input;
    checked.push("input");
    let _: Field = prelude::textarea;
    checked.push("textarea");

    // No constructor of macon-ui is behind this one. The key is what `Element::with_key` takes.
    let _: fn(&'static str, Tree) -> Tree = prelude::screen;
    let _: fn(String, Tree) -> Tree = prelude::screen;
    let _: fn(macon_ui::id::Key, Tree) -> Tree = prelude::screen;
    checked.push("screen");

    // Accepts only implementors of the SDK trait.
    fn sdk_trait<E: macon::fluent::ElementExt>() {}
    fn prelude_trait<E: prelude::ElementExt>() {
        sdk_trait::<E>();
    }
    prelude_trait::<Tree>();
    checked.push("ElementExt");

    checked.sort_unstable();
    assert_eq!(
        checked,
        exported_names(),
        "a prelude name has no check here, or a check has no name"
    );
}

#[test]
fn names_outside_the_prelude_are_the_upstream_items() {
    let _: for<'a, 'b> fn(&'a mut macon::app::UiCx<'b>) -> &'a mut macon_ui::app::UiCx<'b> = |x| x;
    let _: fn(macon::widgets::TextInput<u8>) -> macon_ui::widgets::text_input::TextInput<u8> =
        |x| x;
    let _: fn(macon::widgets::TextArea<u8>) -> macon_ui::widgets::text_area::TextArea<u8> = |x| x;
    let _: fn(macon::widgets::Modal<u8>) -> macon_ui::widgets::modal::Modal<u8> = |x| x;
    let _: fn(macon::widgets::TabBar<u8>) -> macon_ui::widgets::tabs::TabBar<u8> = |x| x;
    let _: fn(macon::widgets::Tab<u8>) -> macon_ui::widgets::tabs::Tab<u8> = |x| x;
    let _: fn(macon::widgets::ListItem<u8>) -> macon_ui::widgets::list::ListItem<u8> = |x| x;
    let _: fn(macon::widgets::ListSection<u8>) -> macon_ui::widgets::list::ListSection<u8> = |x| x;
    let _: fn(macon::widgets::ListView<u8>) -> macon_ui::widgets::list::ListView<u8> = |x| x;

    let _: fn(macon::app::KeyPress) -> macon_ui::runtime::KeyPress = |x| x;
    let _: fn(macon::app::EventFlow) -> macon_ui::runtime::EventFlow = |x| x;
    let _: fn(macon::app::Shortcuts<u8>) -> macon_ui::shortcuts::Shortcuts<u8> = |x| x;
    let _: fn(macon::app::KeyChord) -> macon_ui::shortcuts::KeyChord = |x| x;
    let _: fn(macon::app::ChordParseError) -> macon_ui::shortcuts::ChordParseError = |x| x;
    let _: fn(macon::app::PlatformEvent) -> engine::platform::PlatformEvent = |x| x;
    let _: fn(macon::app::Key) -> engine::input::Key = |x| x;
    let _: fn(macon::app::NamedKey) -> engine::input::NamedKey = |x| x;
    let _: fn(macon::app::Modifiers) -> engine::input::Modifiers = |x| x;
    let _: fn(macon::app::WidgetId) -> macon_ui::id::WidgetId = |x| x;
    let _: fn(macon::app::TimerId) -> engine::scheduler::TimerId = |x| x;
}

/// The names for a title bar that the application draws, for tables and for split panes.
#[test]
fn window_table_and_split_names_are_the_upstream_items() {
    use macon::{app, widgets};
    use macon_ui::widgets::{canvas, split, table, virtual_list};

    let _: fn(app::WindowCommand) -> engine::platform::WindowCommand = |x| x;
    let _: fn(app::WindowFrame) -> engine::platform::WindowFrame = |x| x;
    let _: fn(app::Msaa) -> engine::graphics::msaa::Msaa = |x| x;
    let _: fn(app::SystemTheme) -> engine::platform::SystemTheme = |x| x;
    let _: fn(app::PointerButton) -> engine::input::PointerButton = |x| x;
    let _: fn(app::ButtonState) -> engine::input::ButtonState = |x| x;
    let _: fn(app::ScrollDelta) -> engine::input::ScrollDelta = |x| x;
    let _: fn(widgets::Canvas<u8>) -> canvas::Canvas<u8> = |x| x;
    let _: fn(widgets::CanvasEvent) -> canvas::CanvasEvent = |x| x;

    let _: fn(widgets::Pane<u8>) -> split::Pane<u8> = |x| x;
    let _: fn(widgets::SplitPane<u8>) -> split::SplitPane<u8> = |x| x;
    assert_eq!(widgets::splitter_key(1), split::splitter_key(1));

    let _: fn(widgets::SortOrder) -> table::SortOrder = |x| x;
    let _: fn(widgets::Table<u8>) -> table::Table<u8> = |x| x;
    let _: fn(widgets::TableCell) -> table::TableCell = |x| x;
    let _: fn(widgets::TableColumn) -> table::TableColumn = |x| x;
    let _: fn(widgets::TableRow<u8>) -> table::TableRow<u8> = |x| x;
    let files = app::WidgetId::from_keys(["files"]);
    assert_eq!(widgets::table_rows_id(&files), table::table_rows_id(&files));
    let _: fn(widgets::VirtualList<u8>) -> virtual_list::VirtualList<u8> = |x| x;
    let _: fn(widgets::VirtualRow<u8>) -> virtual_list::VirtualRow<u8> = |x| x;
    let _: fn(widgets::RowHeight) -> virtual_list::RowHeight = |x| x;
}

/// The names for `Element::dock`.
#[test]
fn dock_names_are_the_upstream_items() {
    use macon::widgets;
    use macon_ui::widgets::dock;

    let _: fn(widgets::Dock<u8>) -> dock::Dock<u8> = |x| x;
    let _: fn(widgets::DockAction) -> dock::DockAction = |x| x;
    let _: fn(widgets::DockError) -> dock::DockError = |x| x;
    let _: fn(widgets::DockSide) -> dock::DockSide = |x| x;
    let _: fn(widgets::DockSpec) -> dock::DockSpec = |x| x;
    let _: fn(widgets::DockTab) -> dock::DockTab = |x| x;
    let _: fn(widgets::DockTarget) -> dock::DockTarget = |x| x;
    let _: fn(widgets::DockTree) -> dock::DockTree = |x| x;
    let _: fn(widgets::GroupId) -> dock::GroupId = |x| x;
    let _: fn(widgets::SplitId) -> dock::SplitId = |x| x;
    let _: fn(widgets::SplitAxis) -> dock::SplitAxis = |x| x;
    let _: fn(widgets::WidgetKey) -> macon_ui::id::Key = |x| x;
    let panel = widgets::WidgetKey::new("log");
    assert_eq!(
        widgets::dock_panel_key(&panel),
        dock::dock_panel_key(&panel)
    );
    let tree = widgets::DockTree::new([panel.clone()]).expect("a layout");
    let group = tree.group_of(&panel).expect("a group");
    assert_eq!(widgets::dock_tabs_key(group), dock::dock_tabs_key(group));
}

/// The names to draw in a canvas with.
#[test]
fn drawing_names_are_the_upstream_items() {
    use macon::drawing;

    let _: fn(drawing::DisplayList) -> engine::display_list::DisplayList = |x| x;
    let _: fn(drawing::RectPrimitive) -> engine::display_list::RectPrimitive = |x| x;
    let _: fn(drawing::TextPrimitive) -> engine::display_list::TextPrimitive = |x| x;
    let _: fn(drawing::PathPrimitive) -> engine::display_list::PathPrimitive = |x| x;
    let _: fn(drawing::PathBuilder) -> engine::graphics::path::PathBuilder = |x| x;
    let _: fn(drawing::StrokeStyle) -> engine::graphics::path::StrokeStyle = |x| x;
    let _: fn(drawing::FillRule) -> engine::graphics::path::FillRule = |x| x;
    let _: fn(drawing::Point) -> engine::geometry::Point = |x| x;
    let _: fn(drawing::Rect) -> engine::geometry::Rect = |x| x;
    let _: for<'a> fn(
        macon::widgets::CanvasPaint<'a>,
    ) -> macon_ui::widgets::canvas::CanvasPaint<'a> = |x| x;
}

/// The names for `Element::rich_text`.
#[test]
fn rich_text_names_are_the_upstream_items() {
    use macon::widgets;
    use macon_ui::widgets::rich_text;

    let _: fn(widgets::RichText) -> rich_text::RichText = |x| x;
    let _: fn(widgets::TextRun) -> rich_text::TextRun = |x| x;
    let text = widgets::RichText::new([widgets::TextRun::new("cargo "), "test".into()]);
    assert_eq!(text.text(), "cargo test");
    let _ = widgets::Element::<u8>::rich_text(text);
}

/// The names for `Element::menu`.
#[test]
fn menu_names_are_the_upstream_items() {
    use macon::widgets;
    use macon_ui::widgets::{menu, popup};

    let _: fn(widgets::Menu<u8>) -> menu::Menu<u8> = |x| x;
    let _: fn(widgets::MenuItem<u8>) -> menu::MenuItem<u8> = |x| x;
    let _: fn(widgets::Anchor) -> popup::Anchor = |x| x;
    let anchor = widgets::Anchor::Widget(widgets::WidgetKey::from("more"));
    let item = widgets::MenuItem::new("copy", "Copy", 1_u8).enabled(false);
    let menu = widgets::Menu::new(anchor, 0_u8)
        .item(item)
        .match_width(true);
    let _ = widgets::Element::menu(menu);
}

/// The name for `Element::switch`.
#[test]
fn the_switch_name_is_the_upstream_item() {
    let _: fn(macon::widgets::Switch<u8>) -> macon_ui::widgets::switch::Switch<u8> = |x| x;
}

/// The name for `Element::slider`.
#[test]
fn the_slider_name_is_the_upstream_item() {
    let _: fn(macon::widgets::Slider<u8>) -> macon_ui::widgets::slider::Slider<u8> = |x| x;
}

/// The name for `Element::radio_group`.
#[test]
fn the_radio_group_name_is_the_upstream_item() {
    let _: fn(macon::widgets::RadioGroup<u8>) -> macon_ui::widgets::radio::RadioGroup<u8> = |x| x;
}

/// The name for `Element::progress_bar`.
#[test]
fn the_progress_bar_name_is_the_upstream_item() {
    let _: fn(macon::widgets::ProgressBar) -> macon_ui::widgets::progress::ProgressBar = |x| x;
}

/// The name for a select box, which makes its button and its menu itself.
#[test]
fn the_select_name_is_the_upstream_item() {
    let _: fn(macon::widgets::Select<u8>) -> macon_ui::widgets::select::Select<u8> = |x| x;
}

/// The names for the fonts of a theme, and for `Element::elevation` and the levels of a theme.
#[test]
fn font_and_elevation_names_are_the_upstream_items() {
    use macon::{app, theme};

    let _: fn(theme::FontFamily) -> engine::text::FontFamily = |x| x;
    let _: fn(theme::FontId) -> engine::text::FontId = |x| x;
    let _: fn(theme::FontWeight) -> engine::text::FontWeight = |x| x;
    let _: fn(theme::Elevation) -> macon_ui::components::Elevation = |x| x;
    let _: fn(theme::ElevationLevel) -> macon_ui::themes::ElevationLevel = |x| x;
    let _: fn(theme::BoxShadow) -> engine::graphics::effect::BoxShadow = |x| x;

    let _: for<'a, 'b> fn(&'a mut app::UiCx<'b>) -> Result<theme::FontId, app::EngineError> =
        |cx| cx.load_font(Vec::new());
    let _: prelude::Element<u8> = prelude::label("").font_weight(theme::FontWeight::BOLD);
}

/// The name for `Element::popup`.
#[test]
fn the_popup_name_is_the_upstream_item() {
    let _: fn(macon::widgets::Popup<u8>) -> macon_ui::widgets::popup::Popup<u8> = |x| x;
}

/// The names for the status badge of a tab.
#[test]
fn status_badge_names_are_the_upstream_items() {
    let _: fn(macon::widgets::StatusBadge) -> macon_ui::widgets::tabs::StatusBadge = |x| x;
    let _: fn(macon::widgets::Icon) -> macon_ui::icons::Icon = |x| x;
    let _: fn(macon::theme::ColorRole) -> macon_ui::themes::ColorRole = |x| x;
}

/// The names for arguments of builders that the SDK exported without a name for the argument, and for what an application
/// keeps or matches. Each is used the way an application would, because a name that no builder takes has no reason.
#[test]
fn argument_names_are_the_upstream_items() {
    use macon::{app, theme, widgets};
    use macon_ui::widgets::{list, modal, text_area};

    let _: fn(widgets::Placement) -> modal::Placement = |x| x;
    let _: fn(widgets::Wrap) -> text_area::Wrap = |x| x;
    let _: fn(widgets::ListHeader<u8>) -> list::ListHeader<u8> = |x| x;
    let _: fn(widgets::KeyCapture) -> macon_ui::components::KeyCapture = |x| x;
    let _: fn(widgets::CursorIcon) -> engine::input::CursorIcon = |x| x;
    let _: fn(theme::SurfaceRole) -> macon_ui::components::SurfaceRole = |x| x;
    let _: fn(theme::BorderRole) -> macon_ui::components::BorderRole = |x| x;
    let _: fn(theme::ThemeMode) -> macon_ui::themes::ThemeMode = |x| x;
    let _: fn(theme::Color) -> engine::geometry::Color = |x| x;
    assert_eq!(theme::hex(0x0B6E4F), macon_ui::styles::hex(0x0B6E4F));
    let _: fn(app::Proxy) -> engine::scheduler::Proxy = |x| x;
    let _: fn(app::ClipboardError) -> engine::clipboard::ClipboardError = |x| x;

    let _: prelude::Element<u8> = prelude::label("")
        .surface(theme::SurfaceRole::Surface)
        .border(theme::BorderRole::Outline)
        .cursor_icon(widgets::CursorIcon::Pointer)
        .key_capture(widgets::KeyCapture::NONE.with_tab(true));
    let _ = widgets::Modal::<u8>::new(prelude::label(""))
        .placement(widgets::Placement::TopCenter { offset: 48.0 });
    let _ = widgets::TextArea::new("", |_| 0u8).wrap(widgets::Wrap::None);
    let _ = widgets::VirtualRow::<u8>::Header(widgets::ListHeader::new("group", "Group"));
    assert_eq!(prelude::Theme::dark().mode, theme::ThemeMode::Dark);
    let _: for<'a, 'b> fn(&'a app::UiCx<'b>) -> Option<app::Proxy> = |cx| cx.proxy();
    let _: for<'a, 'b> fn(&'a mut app::UiCx<'b>) -> Result<(), app::ClipboardError> =
        |cx| cx.set_clipboard_text("");
}

/// The names for checkboxes, images and the textures in them.
#[test]
fn checkbox_and_image_names_are_the_upstream_items() {
    use macon::{app, widgets};
    use macon_ui::widgets::{checkbox, image};

    let _: fn(widgets::Checkbox<u8>) -> checkbox::Checkbox<u8> = |x| x;
    let _: fn(widgets::CheckState) -> checkbox::CheckState = |x| x;
    let _: fn(widgets::Image) -> image::Image = |x| x;
    let _: fn(widgets::ImageFit) -> image::ImageFit = |x| x;
    let _: fn(widgets::ImageSource) -> image::ImageSource = |x| x;
    let _: fn(widgets::ImageSampling) -> engine::display_list::ImageSampling = |x| x;
    let _: fn(widgets::PixelRegion) -> engine::graphics::texture::PixelRegion = |x| x;

    let _: fn(app::DecodedImage) -> engine::graphics::image::DecodedImage = |x| x;
    let _: fn(app::DecodeLimits) -> engine::graphics::image::DecodeLimits = |x| x;
    let _: fn(&[u8], &app::DecodeLimits) -> Result<app::DecodedImage, engine::Error> =
        app::decode_png;
    let _: fn(app::TextureHandle) -> engine::graphics::texture::TextureHandle = |x| x;
    let _: fn(app::TextureStatus) -> engine::graphics::texture::TextureStatus = |x| x;
    let _: fn(app::TextureFailure) -> engine::graphics::texture::TextureFailure = |x| x;
}

/// What an application relies on when it returns the error from `main`, sends it to a thread or looks inside.
#[test]
fn the_error_of_the_sdk_holds_the_upstream_errors() {
    fn usable<E: std::error::Error + Clone + PartialEq + Send + Sync + 'static>() {}
    usable::<macon::Error>();
    let _: fn(macon::Error) -> macon::app::Error = |x| x;
    let _: fn(engine::Error) -> macon::Error = macon::Error::Platform;
    let _: fn(macon::app::UiError) -> macon::Error = macon::Error::View;
    let _: fn(macon::app::UiError) -> macon_ui::app::UiError = |x| x;
    let _: fn(macon::app::ReconcileError) -> macon_ui::runtime::ReconcileError = |x| x;
    let _: fn(macon::app::LayoutError) -> macon_ui::layouts::LayoutError = |x| x;
    let _: fn(macon::app::VirtualListError) -> macon_ui::widgets::virtual_list::VirtualListError =
        |x| x;
}

/// The error of the texture calls has a name, so that an application can tell their failures apart.
#[test]
fn an_application_can_tell_texture_failures_apart() {
    use macon::app::{DecodeLimits, DecodedImage, EngineError, UiCx, decode_png};

    fn explain(error: &EngineError) -> &'static str {
        match error {
            EngineError::InvalidSize(_) => "size",
            EngineError::Image(_) => "file",
            EngineError::Budget(_) => "memory",
            _ => "other",
        }
    }
    // Every texture call of `UiCx` answers with this type. It only has to compile.
    fn textures(cx: &mut UiCx<'_>, image: &DecodedImage) -> Result<(), EngineError> {
        let texture = cx.create_texture(image)?;
        cx.update_texture(texture, (0, 0), image)?;
        cx.destroy_texture(texture)
    }
    let _ = textures;
    let _: fn(EngineError) -> engine::Error = |x| x;
    let _: fn(EngineError) -> macon::Error = macon::Error::Platform;

    let not_a_png = decode_png(b"not a PNG", &DecodeLimits::default()).unwrap_err();
    assert_eq!(explain(&not_a_png), "file");
    let too_few_pixels = DecodedImage::from_rgba8(2, 2, vec![0; 4]).unwrap_err();
    assert_eq!(explain(&too_few_pixels), "size");
}

/// The names for the tests of an application.
#[test]
fn testing_names_are_the_upstream_items() {
    use macon::testing;

    let _: fn(testing::Harness<Probe>) -> macon_ui::testing::Harness<Probe> = |x| x;
    let empty = engine::display_list::DisplayList::new();
    assert_eq!(
        testing::dump_display_list(&empty),
        macon_ui::testing::dump_display_list(&empty)
    );
}

#[test]
fn list_descriptors_build_a_tree_using_sdk_names() {
    use macon::widgets::{Element, ListItem, ListSection, ListView};

    let _: Element<u8> = Element::list(ListView::new(vec![ListSection::new(
        "section",
        vec![ListItem::new("item", "Item", 1_u8).selected(true)],
    )]));
}
