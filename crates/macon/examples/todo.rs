//! A list of tasks: the application that `docs/GUIDE.md` builds step by step.
//!
//! It has tabs, a list that scrolls, a question before tasks are removed, two themes, a notice that goes away after some
//! seconds, an import on a thread of its own, and buttons for the clipboard. The tasks are not saved.
//!
//! Run: `cargo run -p macon-sdk --example todo`.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use macon::app::{ClipboardError, EventFlow, PlatformEvent, TimerId, UiCx};
use macon::prelude::*;
use macon::widgets::{Checkbox, Modal, Tab, TabBar, TextInput};

/// How long a notice stays.
pub const NOTICE_TIME: Duration = Duration::from_secs(4);

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// The text of the field changed.
    Draft(String),
    /// Add the text of the field as a task.
    Add,
    /// Change whether the task with this id is done.
    Toggle(u64),
    /// Show these tasks.
    Show(Filter),
    /// Ask whether to remove the tasks that are done.
    AskClear,
    /// Close the question and keep them.
    Keep,
    /// Remove them.
    Clear,
    /// Change between the light and the dark theme.
    ToggleTheme,
    /// Read tasks from the file, one for each line.
    Import,
    /// Copy the tasks to the clipboard.
    Copy,
    /// Add the lines of the clipboard as tasks.
    Paste,
}

/// Which tasks are shown. Each is a tab.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Filter {
    /// All tasks.
    #[default]
    All,
    /// Tasks that are not done.
    Open,
    /// Tasks that are done.
    Done,
}

/// One task.
pub struct Task {
    /// Never used again, also when the task is gone, so it can be the key of a widget.
    pub id: u64,
    /// What to do.
    pub text: String,
    /// It is done.
    pub done: bool,
}

/// The state of the application.
#[derive(Default)]
pub struct Todo {
    /// The tasks, the oldest first.
    pub tasks: Vec<Task>,
    /// The id of the next task.
    pub next_id: u64,
    /// The text of the field.
    pub draft: String,
    /// The tab that is selected.
    pub filter: Filter,
    /// The question is open.
    pub asking: bool,
    /// The theme is the dark one.
    pub dark: bool,
    /// What happened last. Empty after some seconds.
    pub notice: String,
    /// The timer that ends the notice.
    pub notice_timer: Option<TimerId>,
    /// The file that `Import` reads.
    pub file: PathBuf,
    /// Where the thread of a running import sends its result.
    pub import: Option<Receiver<io::Result<String>>>,
}

impl Ui for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Draft(text) => self.draft = text,
            Msg::Add => {
                let text = std::mem::take(&mut self.draft);
                self.add(&text);
            }
            Msg::Toggle(id) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
                    task.done = !task.done;
                }
            }
            Msg::Show(filter) => self.filter = filter,
            Msg::AskClear => self.asking = true,
            Msg::Keep => self.asking = false,
            Msg::Clear => {
                self.tasks.retain(|task| !task.done);
                self.asking = false;
            }
            Msg::ToggleTheme => self.dark = !self.dark,
            Msg::Import | Msg::Copy | Msg::Paste => {} // handled in `on_message`
        }
    }

    // Only for messages that need the window; the others go to `update`.
    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Import => self.start_import(cx),
            Msg::Copy => {
                let lines: Vec<_> = self.shown().map(|task| task.text.as_str()).collect();
                match cx.set_clipboard_text(lines.join("\n")) {
                    Ok(()) => self.notify("Copied", cx),
                    Err(error) => self.notify(format!("Cannot copy: {error}"), cx),
                }
            }
            // The answer comes to `on_platform_event`.
            Msg::Paste => cx.request_clipboard_text(),
            msg => self.update(msg),
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        match event {
            PlatformEvent::Timer(id) if Some(*id) == self.notice_timer => {
                self.notice_timer = None;
                self.notice.clear();
            }
            PlatformEvent::Woken => {
                let result = self
                    .import
                    .as_ref()
                    .and_then(|import| import.try_recv().ok());
                if let Some(result) = result {
                    self.import = None;
                    self.finish_import(result, cx);
                }
            }
            PlatformEvent::ClipboardText(Ok(text)) => self.add_lines(text, cx),
            PlatformEvent::ClipboardText(Err(ClipboardError::NotText)) => {
                self.notify("There is no text to paste", cx);
            }
            PlatformEvent::ClipboardText(Err(error)) => {
                self.notify(format!("Cannot paste: {error}"), cx);
            }
            _ => return EventFlow::Continue,
        }
        // These events do not draw a frame by themselves.
        cx.request_redraw();
        EventFlow::Handled
    }

    fn view(&self) -> Element<Msg> {
        // The question comes last, so it is in front of the page.
        let mut layers = vec![self.page().with_key("page")];
        if self.asking {
            layers.push(self.question().with_key("question"));
        }
        stack(layers)
    }

    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

// What is shown.
impl Todo {
    /// The tasks of the selected tab.
    fn shown(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|task| match self.filter {
            Filter::All => true,
            Filter::Open => !task.done,
            Filter::Done => task.done,
        })
    }

    fn page(&self) -> Element<Msg> {
        column([
            tabs(self.filter).with_key("tabs"),
            self.new_task().with_key("new"),
            self.list().with_key("list"),
            self.actions().with_key("actions"),
            label(&self.notice).caption().with_key("notice"),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(8.0)
    }

    fn new_task(&self) -> Element<Msg> {
        let field = TextInput::new(&self.draft, Msg::Draft)
            .placeholder("What is there to do?")
            .on_submit(Msg::Add);
        row([
            Element::text_input(field).fill_width().with_key("draft"),
            button("Add", Msg::Add).primary().with_key("add"),
        ])
        .fill_width()
        .gap(8.0)
    }

    fn list(&self) -> Element<Msg> {
        let rows = self.shown().map(|task| {
            Element::checkbox(Checkbox::new(&task.text, task.done, Msg::Toggle(task.id)))
                .with_key(task.id.to_string())
        });
        Element::scroll_view(rows.collect()).fill()
    }

    fn actions(&self) -> Element<Msg> {
        let theme = if self.dark { "Light" } else { "Dark" };
        row([
            button("Import", Msg::Import).with_key("import"),
            button("Copy", Msg::Copy).with_key("copy"),
            button("Paste", Msg::Paste).with_key("paste"),
            button("Remove done", Msg::AskClear).with_key("clear"),
            button(theme, Msg::ToggleTheme).ghost().with_key("theme"),
        ])
        .gap(8.0)
    }

    /// Escape and a click beside the question answer it like `Keep`.
    fn question(&self) -> Element<Msg> {
        let done = self.tasks.iter().filter(|task| task.done).count();
        let content = column([
            label(format!("Remove the tasks that are done ({done})?")).title(),
            row([
                button("Keep", Msg::Keep).with_key("keep"),
                button("Remove", Msg::Clear).danger().with_key("remove"),
            ])
            .gap(8.0),
        ])
        .padding(Insets::all(16.0))
        .gap(16.0);
        Element::modal(Modal::new(content).on_dismiss(Msg::Keep))
    }

    fn window_title(&self) -> String {
        let open = self.tasks.iter().filter(|task| !task.done).count();
        format!("Tasks ({open} open)")
    }
}

fn tabs(selected: Filter) -> Element<Msg> {
    let tab = |key, text, filter| Tab::new(key, text, Msg::Show(filter));
    let selected = match selected {
        Filter::All => "all",
        Filter::Open => "open",
        Filter::Done => "done",
    };
    Element::tab_bar(
        TabBar::new(vec![
            tab("all", "All", Filter::All),
            tab("open", "Open", Filter::Open),
            tab("done", "Done", Filter::Done),
        ])
        .selected(selected),
    )
}

// What changes the state.
impl Todo {
    fn add(&mut self, text: &str) {
        let text = text.trim();
        if !text.is_empty() {
            let (id, text) = (self.next_id, text.to_owned());
            self.next_id += 1;
            self.tasks.push(Task {
                id,
                text,
                done: false,
            });
        }
    }

    fn add_lines(&mut self, text: &str, cx: &mut UiCx<'_>) {
        let before = self.tasks.len();
        text.lines().for_each(|line| self.add(line));
        self.notify(format!("New tasks: {}", self.tasks.len() - before), cx);
    }

    /// Shows a text for some seconds.
    fn notify(&mut self, text: impl Into<String>, cx: &mut UiCx<'_>) {
        if let Some(timer) = self.notice_timer.take() {
            cx.cancel_timer(timer);
        }
        self.notice = text.into();
        self.notice_timer = cx.set_timer_after(NOTICE_TIME).ok();
    }

    /// Reads the file on a thread of its own, so that the window does not wait for the disk.
    fn start_import(&mut self, cx: &mut UiCx<'_>) {
        let file = self.file.clone();
        let Some(proxy) = cx.proxy() else {
            // Without the engine there is nothing to wake, so read the file here.
            return self.finish_import(std::fs::read_to_string(file), cx);
        };
        let (sender, receiver) = channel();
        self.import = Some(receiver);
        thread::spawn(move || {
            // Send first, then wake. Both fail only when nobody waits for the result any more.
            if sender.send(std::fs::read_to_string(file)).is_ok() {
                let _ = proxy.wake();
            }
        });
    }

    fn finish_import(&mut self, result: io::Result<String>, cx: &mut UiCx<'_>) {
        match result {
            Ok(text) => self.add_lines(&text, cx),
            Err(error) => self.notify(format!("Cannot read {}: {error}", self.file.display()), cx),
        }
    }
}

/// The application with everything around its state.
pub fn application(file: impl Into<PathBuf>) -> Application<Todo> {
    let state = Todo {
        file: file.into(),
        ..Todo::default()
    };
    Application::new("Tasks", state)
        .size(560.0, 480.0)
        .title(Todo::window_title)
}

fn main() -> Result<(), macon::Error> {
    application("todo.txt").run()
}
