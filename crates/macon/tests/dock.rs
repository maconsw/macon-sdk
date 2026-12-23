//! A dock, written with names of the SDK only: its tabs select and close panels, and the layout can be saved and read
//! again. CPU only (the macon-ui test harness).

use macon::app::{UiCx, WidgetId};
use macon::prelude::*;
use macon::theme::ColorRole;
use macon::widgets::{
    Dock, DockAction, DockError, DockSide, DockSpec, DockTab, DockTarget, DockTree, GroupId, Icon,
    SplitAxis, StatusBadge, Tab, TabBar, WidgetKey, dock_panel_key, dock_tabs_key,
};
use macon_ui::testing::{Harness, dump_display_list};

#[derive(Clone)]
enum Msg {
    Focus(WidgetId),
    Dock(DockAction),
}

struct Workspace {
    tree: DockTree,
}

impl Ui for Workspace {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        if let Msg::Dock(action) = msg {
            self.tree.apply(action).expect("an action of the dock");
        }
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Focus(id) => assert!(cx.focus(&id), "{id:?} did not get the focus"),
            msg => self.update(msg),
        }
    }

    fn view(&self) -> Element<Msg> {
        Element::dock(Dock::new(
            &self.tree,
            |panel| DockTab::new(panel.as_str()).closable(true),
            |panel| label(format!("Content of {}", panel.as_str())),
            Msg::Dock,
        ))
    }
}

/// Two files in one group, and a log below them.
fn workspace() -> Result<DockTree, DockError> {
    let mut tree = DockTree::new(["main", "lib"].map(WidgetKey::new))?;
    tree.insert(WidgetKey::new("log"), DockTarget::Edge(DockSide::Bottom))?;
    Ok(tree)
}

fn start() -> Harness<Workspace> {
    let tree = workspace().expect("a layout");
    Harness::new(Workspace { tree }, Size::new(600.0, 400.0))
}

fn group_of(ui: &Harness<Workspace>, panel: &str) -> GroupId {
    let group = ui.app().tree.group_of(&WidgetKey::new(panel));
    group.expect("a group")
}

#[test]
fn a_dock_shows_its_tabs_and_the_selected_panels() {
    let mut ui = start();
    let painted = dump_display_list(ui.render());
    for text in ["main", "lib", "log", "Content of main", "Content of log"] {
        assert!(painted.contains(text), "`{text}` is not in:\n{painted}");
    }
    assert!(!painted.contains("Content of lib"), "{painted}");
    let panel = WidgetId::root().keyed_child(dock_panel_key(&WidgetKey::new("main")));
    assert!(ui.layout().get(&panel).is_some(), "no {panel:?}");
}

#[test]
fn the_tabs_of_a_group_select_and_close_its_panels() {
    let mut ui = start();
    let tabs = WidgetId::root().keyed_child(dock_tabs_key(group_of(&ui, "main")));
    ui.post([Msg::Focus(tabs)]);
    ui.press("ArrowRight");
    assert!(dump_display_list(ui.render()).contains("Content of lib"));
    ui.press("Delete");
    assert_eq!(ui.app().tree.group_of(&WidgetKey::new("lib")), None);
}

/// A tab shows its state with an icon and a colour, written with names of the SDK only.
#[test]
fn a_tab_shows_its_status_badge() {
    struct Build;

    impl Ui for Build {
        type Msg = ();

        fn update(&mut self, (): ()) {}

        fn view(&self) -> Element<()> {
            let badge =
                StatusBadge::new(Icon::StatusError, ColorRole::Error, "Failed").text("3 errors");
            Element::tab_bar(TabBar::new(vec![
                Tab::new("build", "Build", ()).status(badge),
            ]))
        }
    }

    let mut ui = Harness::new(Build, Size::new(600.0, 400.0));
    let painted = dump_display_list(ui.render());
    for text in ["Build", "3 errors", "\u{2715}"] {
        assert!(painted.contains(text), "`{text}` is not in:\n{painted}");
    }
}

#[test]
fn a_layout_is_read_again_as_it_was_saved() {
    let tree = workspace().expect("a layout");
    let saved = tree.to_spec();
    assert!(matches!(
        saved,
        DockSpec::Split {
            axis: SplitAxis::Column,
            ..
        }
    ));
    let read = DockTree::from_spec(saved.clone()).expect("the saved layout");
    assert_eq!(read.to_spec(), saved);
}
