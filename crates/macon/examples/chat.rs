//! A chat: messages as tall as their text, which stay at the newest one until the user scrolls back.
//!
//! The text can be selected and copied, also with a menu on the right mouse button. Nothing is sent anywhere: a button
//! plays the other side.
//!
//! Run: `cargo run -p macon-sdk --example chat`.

use std::sync::Arc;

use macon::app::{UiCx, WidgetId};
use macon::drawing::Point;
use macon::prelude::*;
use macon::theme::SurfaceRole;
use macon::widgets::{
    Anchor, Menu, MenuItem, RichText, RowHeight, TextInput, TextRun, VirtualList, VirtualRow,
};

/// The messages that are there at the start.
const HISTORY: u64 = 200;

/// What the widgets can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// The text of the field changed.
    Draft(String),
    /// Send the text of the field.
    Send,
    /// The other side writes something.
    Receive,
    /// The chat reached its end (`true`) or left it.
    AtEnd(bool),
    /// Go to the newest message.
    Latest,
    /// Open the menu of the message with this id at this point.
    Menu(u64, Point),
    /// Close the menu.
    CloseMenu,
    /// Copy what is selected in the message with this id.
    Copy(u64),
    /// Select all of it.
    SelectAll(u64),
}

/// One message.
pub struct Message {
    /// Never used again, so it can be the key of a row. The position would not do: it changes when older messages are
    /// added above.
    pub id: u64,
    /// The user wrote it.
    pub mine: bool,
    /// What it says.
    pub text: RichText,
}

/// The state of the application.
pub struct Chat {
    /// The messages, the oldest first. Shared with the list, which builds its rows outside `view` too.
    pub messages: Arc<Vec<Arc<Message>>>,
    /// The text of the field.
    pub draft: String,
    /// The newest message is in view.
    pub at_end: bool,
    /// The message whose menu is open, and where.
    pub menu: Option<(u64, Point)>,
}

fn row_key(id: u64) -> String {
    format!("message-{id}")
}

/// The scroll area of the chat.
fn area() -> WidgetId {
    WidgetId::from_keys(["page", "chat"])
}

/// The text of the message with this id.
pub fn text_of(id: u64) -> WidgetId {
    let row = row_key(id);
    WidgetId::from_keys(["page", "chat", "messages", &row, "bubble", "text"])
}

/// What the other side writes: one to six sentences.
fn reply(id: u64) -> RichText {
    let mut runs = vec![
        TextRun::new("Answer "),
        TextRun::new(id.to_string()).bold(),
        TextRun::new(": run "),
        TextRun::new("cargo test").code(),
        TextRun::new("."),
    ];
    for _ in 0..id * 7 % 6 {
        runs.push(TextRun::new(" A longer answer makes a taller row."));
    }
    RichText::new(runs)
}

impl Chat {
    /// A chat with some history.
    pub fn new() -> Self {
        let mut chat = Self {
            messages: Arc::default(),
            draft: String::new(),
            at_end: true,
            menu: None,
        };
        for id in 0..HISTORY {
            chat.add(id % 3 == 0, reply(id));
        }
        chat
    }

    fn add(&mut self, mine: bool, text: RichText) {
        let id = self.messages.len() as u64;
        // Copies the list, not the messages, and only while the rows of the last view still share it.
        Arc::make_mut(&mut self.messages).push(Arc::new(Message { id, mine, text }));
    }

    /// The messages. Only the rows near the visible part are built.
    fn list(&self) -> Element<Msg> {
        let (keys, rows) = (Arc::clone(&self.messages), Arc::clone(&self.messages));
        let list = VirtualList::new(
            rows.len(),
            // A guess for the rows that were never built. It only affects the scroll bar.
            RowHeight::Estimated(80.0),
            move |i| row_key(keys[i].id).into(),
            move |i| VirtualRow::content(row_key(rows[i].id), bubble(&rows[i])),
        );
        Element::scroll_view(vec![Element::virtual_list(list).with_key("messages")])
            .fill()
            .follow_end(true)
            .on_end_change(Msg::AtEnd)
    }

    fn actions(&self) -> Element<Msg> {
        let field = TextInput::new(&self.draft, Msg::Draft)
            .placeholder("Write a message")
            .on_submit(Msg::Send);
        let mut actions = vec![
            Element::text_input(field).fill_width().with_key("draft"),
            button("Send", Msg::Send).primary().with_key("send"),
            button("Receive", Msg::Receive)
                .tooltip("The other side writes")
                .with_key("receive"),
        ];
        if !self.at_end {
            actions.push(button("Latest", Msg::Latest).with_key("latest"));
        }
        row(actions).fill_width().gap(8.0)
    }
}

impl Default for Chat {
    fn default() -> Self {
        Self::new()
    }
}

/// One message, as tall as its text.
fn bubble(message: &Message) -> Element<Msg> {
    let id = message.id;
    let (name, surface) = if message.mine {
        ("You", SurfaceRole::SurfaceVariant)
    } else {
        ("Ada", SurfaceRole::Surface)
    };
    column([
        label(name).caption(),
        Element::rich_text(message.text.clone())
            .on_context_menu(move |point| Msg::Menu(id, point))
            .with_key("text"),
    ])
    .surface(surface)
    .padding(Insets::all(8.0))
    .with_key("bubble")
}

impl Ui for Chat {
    type Msg = Msg;

    fn update(&mut self, _: Msg) {} // handled in `on_message`

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Draft(text) => self.draft = text,
            Msg::Send => {
                let text = std::mem::take(&mut self.draft);
                if !text.trim().is_empty() {
                    self.add(true, RichText::new([text.trim()]));
                    // The user wants to see it, also after scrolling back.
                    cx.scroll_to_end(&area());
                }
            }
            // The chat follows only a user who is at its end.
            Msg::Receive => self.add(false, reply(self.messages.len() as u64)),
            Msg::AtEnd(at_end) => self.at_end = at_end,
            Msg::Latest => {
                cx.scroll_to_end(&area());
            }
            Msg::Menu(id, point) => self.menu = Some((id, point)),
            Msg::CloseMenu => self.menu = None,
            Msg::Copy(id) => {
                self.menu = None;
                if let Some(text) = cx.selected_text(&text_of(id)) {
                    // Without a clipboard there is nothing else to do here.
                    let _ = cx.set_clipboard_text(text);
                }
            }
            Msg::SelectAll(id) => {
                self.menu = None;
                cx.select_all_text(&text_of(id));
            }
        }
    }

    fn view(&self) -> Element<Msg> {
        let page = column([
            self.list().with_key("chat"),
            self.actions().with_key("actions"),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(8.0);
        // The menu comes last, so it is in front of the page.
        let mut layers = vec![page.with_key("page")];
        if let Some((id, point)) = self.menu {
            let menu = Menu::new(Anchor::Point(point), Msg::CloseMenu)
                .item(MenuItem::new("copy", "Copy", Msg::Copy(id)))
                .item(MenuItem::new("all", "Select all", Msg::SelectAll(id)));
            layers.push(Element::menu(menu).with_key("menu"));
        }
        stack(layers)
    }
}

fn main() -> Result<(), macon::Error> {
    Application::new("Chat", Chat::new())
        .size(480.0, 560.0)
        .run()
}
