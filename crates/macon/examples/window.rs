//! A window with an icon and a smallest size, which follows the light or dark mode of the system.
//!
//! Run: `cargo run -p macon-sdk --example window`, and change the mode in the settings of the system. Linux does not tell
//! the mode, so the window stays light there.

use macon::app::{DecodedImage, EventFlow, PlatformEvent, SystemTheme, UiCx};
use macon::prelude::*;

/// The sides of the icon, in pixels.
const ICON: u32 = 64;

/// The state of the application.
#[derive(Default)]
pub struct Window {
    /// The mode of the system, or `None` when it does not tell.
    pub system: Option<SystemTheme>,
}

impl Ui for Window {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        // The first `Resized` comes before the first view, so the window opens in the right theme.
        if let PlatformEvent::Resized { .. } | PlatformEvent::SystemThemeChanged { .. } = event {
            self.system = cx.system_theme();
            cx.request_redraw();
        }
        EventFlow::Continue
    }

    fn view(&self) -> Element<()> {
        let mode = match self.system {
            Some(SystemTheme::Dark) => "The system is dark",
            Some(SystemTheme::Light) => "The system is light",
            _ => "The system does not tell its mode",
        };
        column([
            label(mode).headline(),
            label("This window does not get smaller than 320 by 200."),
        ])
        .fill()
        .padding(Insets::all(16.0))
        .gap(8.0)
    }

    fn theme(&self) -> Theme {
        if self.system == Some(SystemTheme::Dark) {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

/// A green disc on a transparent ground. An application with a PNG file uses `macon::app::decode_png`.
fn icon() -> Result<DecodedImage, macon::Error> {
    let radius = ICON as f32 / 2.0;
    let mut rgba = Vec::new();
    for y in 0..ICON {
        for x in 0..ICON {
            let (x, y) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let inside = x * x + y * y <= radius * radius;
            rgba.extend(if inside { [11, 110, 79, 255] } else { [0; 4] });
        }
    }
    DecodedImage::from_rgba8(ICON, ICON, rgba).map_err(macon::Error::Platform)
}

/// The application with everything around its state.
pub fn application() -> Result<Application<Window>, macon::Error> {
    let application = Application::new("Window", Window::default())
        .size(480.0, 320.0)
        .min_size(320.0, 200.0)
        .icon(icon()?);
    Ok(application)
}

fn main() -> Result<(), macon::Error> {
    application()?.run()
}
