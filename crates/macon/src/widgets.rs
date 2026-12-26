//! The element tree and the descriptions of the widgets that need more than a constructor argument.

// The tree that `Ui::view` returns, with its constructors and builders.
#[doc(inline)]
pub use macon_ui::components::Element;

// The argument of `Element::text_input`.
#[doc(inline)]
pub use macon_ui::widgets::text_input::TextInput;

// The argument of `Element::text_area`, and that of `TextArea::wrap`.
#[doc(inline)]
pub use macon_ui::widgets::text_area::TextArea;
#[doc(inline)]
pub use macon_ui::widgets::text_area::Wrap;

// The argument of `Element::modal`, and that of `Modal::placement`.
#[doc(inline)]
pub use macon_ui::widgets::modal::Modal;
#[doc(inline)]
pub use macon_ui::widgets::modal::Placement;

/// The user leaves a widget that keeps Tab with `Ctrl+Shift+F6`, or with the chord given to
/// [`Application::focus_escape`](crate::app::Application::focus_escape).
// The argument of `Element::key_capture` and `Canvas::key_capture`: the keys that a widget with the focus keeps.
#[doc(inline)]
pub use macon_ui::components::KeyCapture;

// The argument of `Element::cursor_icon` and `Canvas::cursor`. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::input::CursorIcon;

// The argument of `Element::tab_bar`, and what it is made of.
#[doc(inline)]
pub use macon_ui::widgets::tabs::Tab;
#[doc(inline)]
pub use macon_ui::widgets::tabs::TabBar;

// The argument of `Tab::status` and `DockTab::status`, and the icon in it. Its colour is a `macon::theme::ColorRole`.
#[doc(inline)]
pub use macon_ui::icons::Icon;
#[doc(inline)]
pub use macon_ui::widgets::tabs::StatusBadge;

// The argument of `Element::list`, its sections and their items.
#[doc(inline)]
pub use macon_ui::widgets::list::ListItem;
#[doc(inline)]
pub use macon_ui::widgets::list::ListSection;
#[doc(inline)]
pub use macon_ui::widgets::list::ListView;

// The argument of `Element::checkbox`, and the state that it shows.
#[doc(inline)]
pub use macon_ui::widgets::checkbox::CheckState;
#[doc(inline)]
pub use macon_ui::widgets::checkbox::Checkbox;

// The argument of `Element::switch`, a setting that is on or off and takes effect at once. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::switch::Switch;

// The argument of `Element::slider`, a number within a range. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::slider::Slider;

// The argument of `Element::radio_group`, one choice out of a few that are all visible. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::radio::RadioGroup;

// The argument of `Element::progress_bar`, the part of a task that is done. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::progress::ProgressBar;

// The argument of `Element::image`, the texture in it, and how the picture fits its frame. The texture itself comes from
// `UiCx::create_texture`.
#[doc(inline)]
pub use macon_ui::widgets::image::Image;
#[doc(inline)]
pub use macon_ui::widgets::image::ImageFit;
#[doc(inline)]
pub use macon_ui::widgets::image::ImageSource;

// The arguments of `Image::sampling` and `ImageSource::region`. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::display_list::ImageSampling;
#[doc(inline)]
pub use macon_ui::engine::graphics::texture::PixelRegion;

// The argument of `Element::split_pane`, what it is made of, and the key of a splitter, for `UiCx::focus`.
#[doc(inline)]
pub use macon_ui::widgets::split::Pane;
#[doc(inline)]
pub use macon_ui::widgets::split::SplitPane;
#[doc(inline)]
pub use macon_ui::widgets::split::splitter_key;

// The argument of `Element::dock` and what it is made of: the layout that the application keeps, what the user asks it to
// change, and the keys of the tabs and panels, for `UiCx::focus`. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::dock::Dock;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockAction;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockError;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockSide;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockSpec;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockTab;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockTarget;
#[doc(inline)]
pub use macon_ui::widgets::dock::DockTree;
#[doc(inline)]
pub use macon_ui::widgets::dock::GroupId;
#[doc(inline)]
pub use macon_ui::widgets::dock::SplitAxis;
#[doc(inline)]
pub use macon_ui::widgets::dock::SplitId;
#[doc(inline)]
pub use macon_ui::widgets::dock::dock_panel_key;
#[doc(inline)]
pub use macon_ui::widgets::dock::dock_tabs_key;

// The name of a panel in a `DockTree`: the key of a widget. `Key` is the key of a keyboard in `macon::app`.
#[doc(inline)]
pub use macon_ui::id::Key as WidgetKey;

// The argument of `Element::rich_text`, text in several styles that the user can select and copy, and the runs that it is
// made of. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::rich_text::RichText;
#[doc(inline)]
pub use macon_ui::widgets::rich_text::TextRun;

// The argument of `Element::menu`, a list of commands such as the context menu that `Element::on_context_menu` asks for:
// its items, and the point or the widget next to which it opens. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::menu::Menu;
#[doc(inline)]
pub use macon_ui::widgets::menu::MenuItem;
#[doc(inline)]
pub use macon_ui::widgets::popup::Anchor;

// One choice out of a list that opens from a button. No builder takes it: it makes the button and the menu of its
// `MenuItem`s itself, and without the name an application would have to repeat how the two belong together. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::select::Select;

// The argument of `Element::popup`, any element next to an `Anchor`, for what is not a list of commands. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::popup::Popup;

// The argument of `Element::table`, what it is made of, and the id of its rows, for `UiCx::focus`.
#[doc(inline)]
pub use macon_ui::widgets::table::Table;
#[doc(inline)]
pub use macon_ui::widgets::table::TableCell;
#[doc(inline)]
pub use macon_ui::widgets::table::TableColumn;
#[doc(inline)]
pub use macon_ui::widgets::table::TableRow;
#[doc(inline)]
pub use macon_ui::widgets::table::table_rows_id;
// The argument of `TableColumn::sort`: without the name an application cannot say the order of a sorted column.
#[doc(inline)]
pub use macon_ui::widgets::table::SortOrder;

// `Table::new` takes its rows as a `VirtualList`, which is made of the others. `ListHeader` is what `VirtualRow::Header`
// holds.
#[doc(inline)]
pub use macon_ui::widgets::list::ListHeader;
#[doc(inline)]
pub use macon_ui::widgets::virtual_list::RowHeight;
#[doc(inline)]
pub use macon_ui::widgets::virtual_list::VirtualList;
#[doc(inline)]
pub use macon_ui::widgets::virtual_list::VirtualRow;

// The argument of `Element::canvas`, an area that the application draws itself, and what its events hold. It is also the
// area by which the user drags a window without a title bar of the system: only a canvas tells the application that the
// primary button went down and that the pointer moves, and `WindowCommand::Drag` needs both.
#[doc(inline)]
pub use macon_ui::widgets::canvas::Canvas;
#[doc(inline)]
pub use macon_ui::widgets::canvas::CanvasEvent;

// The argument of the painter of a canvas, for a painter that is a function with a name. What it returns is in
// `macon::drawing`. Experimental.
#[doc(inline)]
pub use macon_ui::widgets::canvas::CanvasPaint;
