//! A workspace of panels in tabs, which the user drags, splits and closes, with a layout that can be saved and reset.
//!
//! Run: `cargo run -p macon-sdk --example workspace`.
//!
//! The application keeps the layout, a `DockTree`. The dock sends a `DockAction` for everything that the user does to it,
//! and `DockTree::apply` carries it out. An application that wants to keep a panel open ignores the action.
//!
//! Only the selected panel of each group is in the tree of widgets, so what has to survive a change of the tab, here the
//! text of the notes, is in the state of the application.

use macon::prelude::*;
use macon::theme::ColorRole;
use macon::widgets::{
    Dock, DockAction, DockError, DockSide, DockSpec, DockTab, DockTarget, DockTree, Icon,
    StatusBadge, WidgetKey,
};

/// The panels: the key in the layout, which is also what a saved layout has, and the title of the tab.
const PANELS: [(&str, &str); 5] = [
    ("main", "main.rs"),
    ("lib", "lib.rs"),
    ("notes", "Notes"),
    ("folder", "Folder"),
    (BUILD, "Build"),
];
const BUILD: &str = "build";

/// What the widgets and the shortcuts can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// The user changed the layout.
    Dock(DockAction),
    /// Go back to the first layout, with all panels.
    Reset,
    /// Keep the layout as it is now.
    Save,
    /// Go back to the kept layout.
    Load,
    /// Build again. Every other build fails.
    Build,
    /// The new text of the notes.
    Notes(String),
}

/// The state of the application.
pub struct Workspace {
    /// The layout.
    pub tree: DockTree,
    /// The layout that `Msg::Save` kept. A real application writes it to a file: a `DockSpec` is plain data.
    pub saved: Option<DockSpec>,
    /// The last build failed.
    pub failed: bool,
    /// The text of the notes.
    pub notes: String,
    /// What happened last.
    pub status: String,
}

/// Three panels in one group, the folder on their left and the build below both.
fn first_layout() -> Result<DockTree, DockError> {
    let mut tree = DockTree::new(["main", "lib", "notes"].map(WidgetKey::new))?;
    tree.insert(WidgetKey::new("folder"), DockTarget::Edge(DockSide::Left))?;
    tree.insert(WidgetKey::new(BUILD), DockTarget::Edge(DockSide::Bottom))?;
    Ok(tree)
}

impl Ui for Workspace {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Dock(action) => {
                let result = self.tree.apply(action);
                self.report(result, "Layout changed");
            }
            Msg::Reset => {
                let result = first_layout().map(|tree| self.tree = tree);
                self.report(result.map(|()| true), "Layout reset");
            }
            Msg::Save => {
                self.saved = Some(self.tree.to_spec());
                self.status = "Layout saved".to_owned();
            }
            Msg::Load => match self.saved.clone() {
                Some(saved) => {
                    let result = DockTree::from_spec(saved).map(|tree| self.tree = tree);
                    self.report(result.map(|()| true), "Layout loaded");
                }
                None => self.status = "No layout was saved".to_owned(),
            },
            Msg::Build => self.failed = !self.failed,
            Msg::Notes(text) => self.notes = text,
        }
    }

    fn view(&self) -> Element<Msg> {
        // In a narrow window the buttons scroll to the side, and the status has a line of its own.
        let buttons = Element::scroll_row(vec![
            button("Reset layout", Msg::Reset).with_key("reset"),
            button("Save layout", Msg::Save).with_key("save"),
            button("Load layout", Msg::Load)
                .disabled(self.saved.is_none())
                .with_key("load"),
        ])
        .fill_width()
        .padding(Insets::all(8.0))
        .gap(8.0);
        let status = label(&self.status)
            .caption()
            .wrap(true)
            .fill_width()
            .padding(Insets::symmetric(8.0, 4.0));
        // Shown when the user closed every panel.
        let empty = column([
            label("All panels are closed"),
            button("Open them again", Msg::Reset).with_key("open"),
        ])
        .align_center()
        .justify_center()
        .gap(8.0)
        .fill();
        let dock = Dock::new(
            &self.tree,
            |panel| self.tab(panel),
            |panel| self.panel(panel),
            Msg::Dock,
        );
        let dock = Element::dock(dock.empty(empty)).with_key("dock");
        column([buttons, status, dock]).fill()
    }
}

impl Workspace {
    /// The application at its start.
    pub fn new() -> Result<Self, DockError> {
        Ok(Self {
            tree: first_layout()?,
            saved: None,
            failed: true,
            notes: String::new(),
            status: String::new(),
        })
    }

    /// Tells the user about a change of the layout. After an error the layout is what it was, for example when a panel
    /// would be split too often.
    fn report(&mut self, result: Result<bool, DockError>, changed: &str) {
        match result {
            Ok(true) => self.status = changed.to_owned(),
            Ok(false) => {}
            Err(error) => self.status = format!("The layout did not change: {error:?}"),
        }
    }

    fn tab(&self, panel: &WidgetKey) -> DockTab {
        let title = PANELS.iter().find(|(key, _)| *key == panel.as_str());
        let tab = DockTab::new(title.map_or(panel.as_str(), |(_, title)| title)).closable(true);
        if panel.as_str() != BUILD {
            return tab;
        }
        // An icon and a text, because a colour alone does not tell everybody.
        tab.status(if self.failed {
            StatusBadge::new(Icon::StatusError, ColorRole::Error, "Failed").text("2 errors")
        } else {
            StatusBadge::new(Icon::StatusDone, ColorRole::Success, "Done").text("done")
        })
    }

    fn panel(&self, panel: &WidgetKey) -> Element<Msg> {
        let content = match panel.as_str() {
            "notes" => textarea(&self.notes, Msg::Notes)
                .fill_width()
                .with_key("text"),
            "folder" => column([label("src/main.rs"), label("src/lib.rs"), label("notes.md")]),
            BUILD => column([
                label(if self.failed {
                    "The build failed with 2 errors."
                } else {
                    "The build is done."
                }),
                button("Build again", Msg::Build).with_key("again"),
            ])
            .align(Align::Start)
            .gap(8.0),
            name => label(format!("The text of {name}.rs")).mono(),
        };
        // The way to move a panel without dragging its tab.
        let to = DockTarget::Edge(DockSide::Right);
        let panel = panel.clone();
        let right = button(
            "Move to the right",
            Msg::Dock(DockAction::Move { panel, to }),
        );
        // The dock cuts its panels off at their edge, so a panel that is too small for its content scrolls, down and to
        // the side. The padding leaves room for the focus ring.
        let content = Element::scroll_view(vec![content, right.with_key("right")])
            .align(Align::Start)
            .padding(Insets::all(12.0))
            .gap(12.0)
            .fill();
        Element::scroll_row(vec![content])
    }
}

/// The application with everything around its state.
pub fn application() -> Result<Application<Workspace>, DockError> {
    Ok(Application::new("Workspace", Workspace::new()?)
        .size(960.0, 600.0)
        .shortcut("Ctrl+R", Msg::Reset)
        .shortcut("Ctrl+S", Msg::Save)
        .shortcut("Ctrl+L", Msg::Load))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    application()?.run()?;
    Ok(())
}
