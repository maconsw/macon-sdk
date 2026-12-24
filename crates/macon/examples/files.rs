//! A folder with thousands of files: a table whose columns are sized and sorted by the user, beside a pane with details.
//!
//! Run: `cargo run -p macon-sdk --example files`.
//!
//! The application keeps everything: the sizes of the panes and the columns, the order of the rows, the selected file
//! and the marked ones. The table only sends messages and shows what `view` gives it.
//!
//! A message names a file and not a row, so the selection and the marks stay on their files when the rows are sorted.

use std::collections::BTreeSet;
use std::sync::Arc;

use macon::prelude::*;
use macon::widgets::{
    Checkbox, Pane, RowHeight, SortOrder, SplitPane, Table, TableColumn, TableRow, VirtualList,
    VirtualRow, WidgetKey,
};

/// How many files the folder has. Only the rows around the visible ones are built.
const COUNT: usize = 5_000;

/// The first column of the table: the name of the file.
pub const NAME: usize = 0;
/// The column with the size, aligned to the right.
pub const SIZE: usize = 1;
/// The column with the date of the last change.
pub const MODIFIED: usize = 2;
/// The column with the checkboxes. It cannot be sorted.
pub const MARKED: usize = 3;

/// The sizes at the start. The pane and the column that fill the rest have a weight, the others are in dp.
const PANES: [f32; 2] = [200.0, 1.0];
const COLUMNS: [f32; 4] = [1.0, 90.0, 120.0, 80.0];

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// The new sizes of all panes.
    Panes(Vec<f32>),
    /// The new widths of all columns.
    Columns(Vec<f32>),
    /// Go back to the first sizes: the way to size a column without dragging.
    DefaultSizes,
    /// The title of this column was pressed.
    Sort(usize),
    /// Select this file.
    Select(usize),
    /// Mark this file, or remove its mark.
    Mark(usize),
    /// Remove all marks.
    ClearMarks,
}

/// A file of the folder.
pub struct File {
    /// Its name.
    pub name: String,
    /// Its size in KB.
    pub size: usize,
    /// Year, month and day of the last change.
    pub modified: (usize, usize, usize),
}

/// The state of the application. A file is known by its place in `files`, which never changes.
pub struct Files {
    /// The folder. The rows share it with the application, so that `view` copies no file.
    pub files: Arc<[File]>,
    /// The file in each row.
    pub rows: Arc<[usize]>,
    /// The column that the rows are sorted by, and how.
    pub sorted: (usize, SortOrder),
    /// The selected file.
    pub selected: Option<usize>,
    /// The marked files.
    pub marked: Arc<BTreeSet<usize>>,
    /// The sizes of the panes.
    pub panes: Vec<f32>,
    /// The widths of the columns.
    pub columns: Vec<f32>,
}

impl Default for Files {
    fn default() -> Self {
        let mut files = Self {
            files: (0..COUNT).map(file).collect(),
            rows: Arc::default(),
            sorted: (NAME, SortOrder::Ascending),
            selected: None,
            marked: Arc::default(),
            panes: PANES.to_vec(),
            columns: COLUMNS.to_vec(),
        };
        files.arrange();
        files
    }
}

impl Ui for Files {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Panes(sizes) => self.panes = sizes,
            Msg::Columns(widths) => self.columns = widths,
            Msg::DefaultSizes => {
                self.panes = PANES.to_vec();
                self.columns = COLUMNS.to_vec();
            }
            Msg::Sort(column) => {
                // The same title again turns the order around.
                let order = match self.sorted {
                    (sorted, SortOrder::Ascending) if sorted == column => SortOrder::Descending,
                    _ => SortOrder::Ascending,
                };
                self.sorted = (column, order);
                self.arrange();
            }
            Msg::Select(file) => self.selected = Some(file),
            Msg::Mark(file) => {
                let marked = Arc::make_mut(&mut self.marked);
                if !marked.remove(&file) {
                    marked.insert(file);
                }
            }
            Msg::ClearMarks => self.marked = Arc::default(),
        }
    }

    fn view(&self) -> Element<Msg> {
        // A table that is wider than its pane scrolls to the side.
        let table = Element::scroll_row(vec![self.table().with_key("files")]).fill();
        let panes = vec![
            Pane::fixed(self.details(), self.panes[0]).min(160.0),
            Pane::fill(table, self.panes[1]).min(200.0),
        ];
        Element::split_pane(SplitPane::row(panes, Msg::Panes))
    }
}

impl Files {
    /// Puts the rows in the order that the titles show. Files that are equal in it stay in the order of the folder.
    fn arrange(&mut self) {
        let (column, order) = self.sorted;
        let mut rows: Vec<usize> = (0..self.files.len()).collect();
        rows.sort_by(|&a, &b| {
            let (a, b) = (&self.files[a], &self.files[b]);
            let ascending = match column {
                SIZE => a.size.cmp(&b.size),
                MODIFIED => a.modified.cmp(&b.modified),
                _ => a.name.cmp(&b.name),
            };
            match order {
                SortOrder::Ascending => ascending,
                SortOrder::Descending => ascending.reverse(),
            }
        });
        self.rows = rows.into();
    }

    /// The pane beside the table.
    fn details(&self) -> Element<Msg> {
        let selected = match self.selected.map(|file| &self.files[file]) {
            Some(file) => column([
                label(&file.name),
                label(size(file)).caption(),
                label(date(file)).caption(),
            ]),
            None => column([label("No file selected")]),
        };
        column([
            label(format!("{} files", self.files.len())).title(),
            selected.gap(4.0),
            label(format!("{} marked", self.marked.len())),
            button("Clear marks", Msg::ClearMarks)
                .disabled(self.marked.is_empty())
                .with_key("clear"),
            button("Default sizes", Msg::DefaultSizes).with_key("sizes"),
        ])
        .align(Align::Start)
        .padding(Insets::all(12.0))
        .gap(12.0)
    }

    fn table(&self) -> Element<Msg> {
        // `None` is a column that can be sorted, but is not now.
        let order = |column| (self.sorted.0 == column).then_some(self.sorted.1);
        let columns = vec![
            TableColumn::fill("Name", self.columns[NAME])
                .min(140.0)
                .sort(order(NAME)),
            TableColumn::fixed("Size", self.columns[SIZE])
                .align_end()
                .sort(order(SIZE)),
            TableColumn::fixed("Modified", self.columns[MODIFIED]).sort(order(MODIFIED)),
            TableColumn::fixed("Marked", self.columns[MARKED]),
        ];

        // The table asks for its rows later, while it scrolls, so the closures own what they read.
        let keys = Arc::clone(&self.rows);
        let (files, rows) = (Arc::clone(&self.files), Arc::clone(&self.rows));
        let (selected, marked) = (self.selected, Arc::clone(&self.marked));
        let list = VirtualList::new(
            self.rows.len(),
            // High enough for the checkbox.
            RowHeight::Fixed(36.0),
            move |row| key(keys[row]),
            move |row| {
                let at = rows[row];
                let file = &files[at];
                let cells = [file.name.clone(), size(file), date(file)];
                let mark = Checkbox::new("", marked.contains(&at), Msg::Mark(at));
                let mark = Element::checkbox(mark).with_key(format!("mark-{at}"));
                VirtualRow::Cells(
                    TableRow::new(key(at), cells, Msg::Select(at))
                        .selected(selected == Some(at))
                        .widget(MARKED, mark),
                )
            },
        )
        .first_selected(selected.and_then(|file| self.rows.iter().position(|&at| at == file)));
        Element::table(Table::new(columns, list, Msg::Columns).on_sort(Msg::Sort))
    }
}

/// The key of the row of a file. It belongs to the file, so the row keeps its state when it moves.
fn key(file: usize) -> WidgetKey {
    WidgetKey::new(format!("file-{file}"))
}

fn size(file: &File) -> String {
    format!("{} KB", file.size)
}

fn date(file: &File) -> String {
    let (year, month, day) = file.modified;
    format!("{year}-{month:02}-{day:02}")
}

/// Makes up a file, so that the example needs no folder.
fn file(at: usize) -> File {
    let (name, extension) = [
        ("report", "pdf"),
        ("photo", "png"),
        ("notes", "md"),
        ("table", "csv"),
    ][at % 4];
    File {
        name: format!("{name}-{at:04}.{extension}"),
        size: 1 + at * 37 % 900,
        modified: (2020 + at % 7, 1 + at % 12, 1 + at % 28),
    }
}

/// The application with everything around its state.
pub fn application() -> Application<Files> {
    Application::new("Files", Files::default()).size(820.0, 520.0)
}

fn main() -> Result<(), macon::Error> {
    application().run()
}
