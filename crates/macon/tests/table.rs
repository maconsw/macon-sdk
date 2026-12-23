//! A table in a split pane, written with names of the SDK only: it is laid out and painted, and its sizes and its
//! selection reach `update`. CPU only (the macon-ui test harness).

use macon::app::{UiCx, WidgetId};
use macon::prelude::*;
use macon::widgets::{
    Pane, RowHeight, SortOrder, SplitPane, Table, TableCell, TableColumn, TableRow, VirtualList,
    VirtualRow, splitter_key, table_rows_id,
};
use macon_ui::testing::{Harness, dump_display_list};

const FILES: [(&str, &str); 3] = [("main.rs", "2 KB"), ("lib.rs", "7 KB"), ("app.rs", "9 KB")];

#[derive(Clone)]
enum Msg {
    Panes(Vec<f32>),
    Columns(Vec<f32>),
    Select(usize),
    Focus(WidgetId),
}

struct Files {
    sidebar: f32,
    columns: Vec<f32>,
    selected: Option<usize>,
}

impl Ui for Files {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Panes(sizes) => self.sidebar = sizes[0],
            Msg::Columns(widths) => self.columns = widths,
            Msg::Select(row) => self.selected = Some(row),
            Msg::Focus(_) => {}
        }
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Focus(id) => assert!(cx.focus(&id), "{id:?} did not get the focus"),
            msg => self.update(msg),
        }
    }

    fn view(&self) -> Element<Msg> {
        let columns = vec![
            TableColumn::fill("Name", self.columns[0]).min(80.0),
            TableColumn::fixed("Size", self.columns[1]),
        ];
        let selected = self.selected;
        let rows = VirtualList::new(
            FILES.len(),
            RowHeight::Fixed(28.0),
            |row| FILES[row].0.into(),
            move |row| {
                let (name, size) = FILES[row];
                let cells = [TableCell::new(name), TableCell::new(size)];
                VirtualRow::Cells(
                    TableRow::new(name, cells, Msg::Select(row)).selected(selected == Some(row)),
                )
            },
        )
        .first_selected(selected);
        let table = Element::table(Table::new(columns, rows, Msg::Columns)).with_key("files");
        Element::split_pane(SplitPane::row(
            vec![
                Pane::fixed(label("Sidebar"), self.sidebar),
                Pane::fill(table, 1.0).min(200.0),
            ],
            Msg::Panes,
        ))
    }
}

fn start() -> Harness<Files> {
    let files = Files {
        sidebar: 150.0,
        columns: vec![1.0, 100.0],
        selected: None,
    };
    Harness::new(files, Size::new(600.0, 400.0))
}

#[test]
fn a_table_shows_its_header_and_its_cells() {
    let painted = dump_display_list(start().render());
    for text in ["Sidebar", "Name", "Size", "main.rs", "7 KB", "app.rs"] {
        assert!(painted.contains(text), "`{text}` is not in:\n{painted}");
    }
}

#[test]
fn a_splitter_has_the_key_of_the_sdk_and_reports_the_new_sizes() {
    let mut ui = start();
    let splitter = WidgetId::root().keyed_child(splitter_key(0));
    ui.post([Msg::Focus(splitter)]).press("ArrowRight");
    assert!(ui.app().sidebar > 150.0, "{}", ui.app().sidebar);
}

#[test]
fn the_rows_have_the_id_of_the_sdk_and_report_the_selection() {
    let mut ui = start();
    let rows = table_rows_id(&WidgetId::from_keys(["files"]));
    // The arrow moves to the second row, and Space selects it.
    ui.post([Msg::Focus(rows)]).press("ArrowDown");
    assert_eq!(ui.app().selected, None);
    ui.press("Space");
    assert_eq!(ui.app().selected, Some(1));
}

#[test]
fn a_column_reports_the_widths_of_all_columns() {
    let mut ui = start();
    // The splitters of the columns are in the header, which has no name in the SDK. Tab reaches the first one after the
    // splitter of the panes.
    ui.post([Msg::Focus(WidgetId::root().keyed_child(splitter_key(0)))]);
    ui.press("Tab").press("ArrowLeft");
    let widths = &ui.app().columns;
    assert_eq!(widths.len(), 2);
    assert!(widths[1] > 100.0, "{widths:?}");
}

/// A table with two columns that sort. The application keeps which one is sorted, and in which order.
#[derive(Default)]
struct Sorting {
    sorted: Option<(usize, SortOrder)>,
}

#[derive(Clone)]
enum SortMsg {
    Columns,
    Sort(usize),
}

impl Ui for Sorting {
    type Msg = SortMsg;

    fn update(&mut self, msg: SortMsg) {
        match msg {
            SortMsg::Columns => {}
            SortMsg::Sort(column) => {
                let order = match self.sorted {
                    Some((at, SortOrder::Ascending)) if at == column => SortOrder::Descending,
                    _ => SortOrder::Ascending,
                };
                self.sorted = Some((column, order));
            }
        }
    }

    fn view(&self) -> Element<SortMsg> {
        let order = |column| {
            self.sorted
                .filter(|sorted| sorted.0 == column)
                .map(|sorted| sorted.1)
        };
        let columns = vec![
            TableColumn::fixed("Name", 150.0).sort(order(0)),
            TableColumn::fixed("Size", 100.0).sort(order(1)),
        ];
        let rows = VirtualList::new(
            0,
            RowHeight::Fixed(28.0),
            |row| FILES[row].0.into(),
            |_| unreachable!("the table has no rows"),
        );
        let table = Table::new(columns, rows, |_| SortMsg::Columns).on_sort(SortMsg::Sort);
        Element::table(table)
    }
}

#[test]
fn a_click_on_a_title_reports_the_column_and_the_title_shows_the_order() {
    let mut ui = Harness::new(Sorting::default(), Size::new(600.0, 400.0));
    // The header has no name in the SDK; its titles that sort are the only buttons, in the order of the columns.
    let titles: Vec<WidgetId> = ui
        .layout()
        .nodes()
        .iter()
        .filter(|node| node.tag == "button")
        .map(|node| node.id.clone())
        .collect();
    assert_eq!(titles.len(), 2);

    ui.click(&titles[1]);
    assert_eq!(ui.app().sorted, Some((1, SortOrder::Ascending)));
    let painted = dump_display_list(ui.render());
    assert!(painted.contains("Size \u{25B4}"), "{painted}");

    ui.click(&titles[1]);
    assert_eq!(ui.app().sorted, Some((1, SortOrder::Descending)));
    let painted = dump_display_list(ui.render());
    assert!(painted.contains("Size \u{25BE}"), "{painted}");
}
