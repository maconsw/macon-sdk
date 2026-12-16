//! An application with two screens, and buttons and shortcuts to go from one to the other.
//!
//! Run: `cargo run -p macon-sdk --example screens`.

use macon::prelude::*;

/// The screens of the application.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Screen {
    /// A greeting.
    #[default]
    Home,
    /// Who greets, and the theme.
    Settings,
}

/// What the widgets and the shortcuts can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// Show this screen.
    Go(Screen),
    /// The name of the guest changed.
    Guest(String),
    /// The name of the host changed.
    Host(String),
    /// Change between the light and the dark theme.
    ToggleTheme,
}

/// The state of the application. It holds what every screen shows, so nothing is lost when a screen is left.
#[derive(Default)]
pub struct Screens {
    /// The screen that is shown.
    pub screen: Screen,
    /// Who is greeted, on the home screen.
    pub guest: String,
    /// Who greets, on the settings screen.
    pub host: String,
    /// The theme is the dark one.
    pub dark: bool,
}

impl Ui for Screens {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Go(screen) => self.screen = screen,
            Msg::Guest(guest) => self.guest = guest,
            Msg::Host(host) => self.host = host,
            Msg::ToggleTheme => self.dark = !self.dark,
        }
    }

    fn view(&self) -> Element<Msg> {
        // Both screens have a field `"name"` at the same place. `screen` keeps the focus and the caret of one from
        // going to the other, for example when Ctrl+2 is pressed while the field has the focus.
        let content = match self.screen {
            Screen::Home => screen("home", self.home()),
            Screen::Settings => screen("settings", self.settings()),
        };
        column([self.navigation().with_key("navigation"), content])
            .fill()
            .padding(Insets::all(16.0))
            .gap(16.0)
    }

    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

impl Screens {
    fn navigation(&self) -> Element<Msg> {
        let link = |text, screen| {
            let link = button(text, Msg::Go(screen)).with_key(text);
            if self.screen == screen {
                link.primary()
            } else {
                link.ghost()
            }
        };
        row([
            link("Home", Screen::Home),
            link("Settings", Screen::Settings),
        ])
        .gap(8.0)
    }

    fn home(&self) -> Element<Msg> {
        let guest = or(&self.guest, "stranger");
        let host = or(&self.host, "Nobody");
        column([
            label(format!("Hello, {guest}!")).headline(),
            label("Name of the guest").caption(),
            input(&self.guest, Msg::Guest).with_key("name"),
            label(format!("{host} is glad to see you.")),
        ])
        .gap(8.0)
    }

    fn settings(&self) -> Element<Msg> {
        let theme = if self.dark {
            "Use the light theme"
        } else {
            "Use the dark theme"
        };
        column([
            label("Settings").headline(),
            label("Your name").caption(),
            input(&self.host, Msg::Host).with_key("name"),
            button(theme, Msg::ToggleTheme).with_key("theme"),
        ])
        .gap(8.0)
    }
}

/// `text`, or `other` when there is none.
fn or<'a>(text: &'a str, other: &'a str) -> &'a str {
    if text.is_empty() { other } else { text }
}

/// The application with everything around its state.
pub fn application() -> Application<Screens> {
    Application::new("Screens", Screens::default())
        .size(480.0, 320.0)
        .shortcut("Ctrl+1", Msg::Go(Screen::Home))
        .shortcut("Ctrl+2", Msg::Go(Screen::Settings))
        .shortcut("F2", Msg::ToggleTheme)
}

fn main() -> Result<(), macon::Error> {
    application().run()
}
