//! A panel of settings with checkboxes, and a picture that follows them.
//!
//! Run: `cargo run -p macon-sdk --example settings`.
//!
//! The picture is made here, so the example needs no file. For a PNG file, `macon::app::decode_png` gives the same
//! `DecodedImage`. A large one is better decoded on a thread that then calls `UiCx::proxy` to wake the application.
//!
//! A window that loses its GPU device gets a new one, without the textures: the example creates the picture again at
//! `PlatformEvent::GpuRestored`.

use macon::app::{DecodedImage, EventFlow, PlatformEvent, TextureHandle, TextureStatus, UiCx};
use macon::prelude::*;
use macon::widgets::{CheckState, Checkbox, Image, ImageFit, ImageSampling, ImageSource};

/// The size of the picture in pixels. It is shown larger, so that the setting for smooth pixels makes a difference.
const PIXELS: (u32, u32) = (24, 16);

/// The settings, in the order of the panel.
const OPTIONS: [&str; 3] = ["Show the picture", "Smooth pixels", "Fill the frame"];
const SHOW: usize = 0;
const SMOOTH: usize = 1;
const FILL: usize = 2;

/// What the widgets and the start can tell the application.
#[derive(Clone)]
pub enum Msg {
    /// Create the picture. Sent once, at the start.
    Load,
    /// Change one setting.
    Toggle(usize),
    /// Turn all settings on, or all off when they are on.
    ToggleAll,
}

/// The picture of the application.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Picture {
    /// Not created yet.
    #[default]
    Loading,
    /// It can be drawn. The application owns the texture.
    Shown {
        /// What `UiCx::create_texture` returned.
        texture: TextureHandle,
        /// The GPU confirmed it.
        ready: bool,
    },
    /// Why there is none.
    Failed(String),
}

/// The state of the application.
pub struct Settings {
    /// Which of the settings are on.
    pub on: [bool; OPTIONS.len()],
    /// The picture under them.
    pub picture: Picture,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            on: [true, false, false],
            picture: Picture::Loading,
        }
    }
}

impl Ui for Settings {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Toggle(option) => self.on[option] = !self.on[option],
            // When only some are on, the rest is turned on.
            Msg::ToggleAll => self.on = [self.all() != CheckState::Checked; OPTIONS.len()],
            Msg::Load => {} // handled in `on_message`
        }
    }

    fn on_message(&mut self, msg: Msg, cx: &mut UiCx<'_>) {
        match msg {
            Msg::Load => self.load(cx),
            msg => self.update(msg),
        }
    }

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        match event {
            PlatformEvent::TextureStatus { texture, status } => {
                self.texture_changed(*texture, *status, cx);
            }
            // The window has a new GPU device, and the old texture is gone with the old one.
            PlatformEvent::GpuRestored => self.load(cx),
            _ => {}
        }
        EventFlow::Continue
    }

    fn view(&self) -> Element<Msg> {
        let all = Checkbox::new("All", self.all(), Msg::ToggleAll);
        let options = OPTIONS.iter().zip(self.on).enumerate();
        let options = options.map(|(option, (text, on))| {
            Element::checkbox(Checkbox::new(*text, on, Msg::Toggle(option))).with_key(*text)
        });
        let settings = panel([
            Element::checkbox(all).with_key("all"),
            column(options)
                .align(Align::Start)
                .padding(Insets::new(0.0, 0.0, 0.0, 24.0))
                .with_key("options"),
        ])
        .align(Align::Start)
        .padding(Insets::all(8.0))
        .gap(4.0);
        column([
            settings.with_key("settings"),
            label(self.status()).caption(),
            // The panel is the frame: it stays visible when there is no picture.
            panel([self.picture().with_key("picture")]).with_key("frame"),
        ])
        .fill()
        .align(Align::Start)
        .padding(Insets::all(16.0))
        .gap(8.0)
    }
}

impl Settings {
    /// What the box above the others shows.
    fn all(&self) -> CheckState {
        match self.on.iter().filter(|on| **on).count() {
            0 => CheckState::Unchecked,
            n if n == OPTIONS.len() => CheckState::Checked,
            _ => CheckState::Mixed,
        }
    }

    fn status(&self) -> String {
        match &self.picture {
            Picture::Loading => "Loading the picture".to_owned(),
            Picture::Shown { .. } => format!("A picture of {} x {} pixels", PIXELS.0, PIXELS.1),
            Picture::Failed(reason) => format!("No picture: {reason}"),
        }
    }

    /// The picture, or an empty place of the same size.
    fn picture(&self) -> Element<Msg> {
        let source = match self.picture {
            Picture::Shown { texture, .. } if self.on[SHOW] => {
                ImageSource::new(texture, PIXELS.0, PIXELS.1)
            }
            _ => ImageSource::placeholder(PIXELS.0, PIXELS.1),
        };
        let image = Image::new(source)
            .fit(if self.on[FILL] {
                ImageFit::Cover
            } else {
                ImageFit::Contain
            })
            .sampling(if self.on[SMOOTH] {
                ImageSampling::Linear
            } else {
                ImageSampling::Nearest
            });
        Element::image(image).size(240.0, 120.0)
    }

    fn load(&mut self, cx: &mut UiCx<'_>) {
        let created = draw_picture().and_then(|image| {
            let created = cx.create_texture(&image);
            created.map_err(macon::Error::Platform)
        });
        self.picture = match created {
            Ok(texture) => Picture::Shown {
                texture,
                ready: false,
            },
            Err(error) => Picture::Failed(error.to_string()),
        };
    }

    /// The answer of the GPU comes later than the texture. None of these calls draws a frame, so ask for one.
    fn texture_changed(
        &mut self,
        changed: TextureHandle,
        status: TextureStatus,
        cx: &mut UiCx<'_>,
    ) {
        let Picture::Shown { texture, ready } = &mut self.picture else {
            return;
        };
        if *texture != changed {
            return;
        }
        match status {
            TextureStatus::Ready => *ready = true,
            TextureStatus::Failed(reason) => {
                // A texture that failed is never drawn again, but it keeps its memory until it is destroyed. An error
                // here only says that it is gone already.
                let _ = cx.destroy_texture(changed);
                self.picture = Picture::Failed(format!("the GPU reported {reason:?}"));
            }
            _ => return,
        }
        cx.request_redraw();
    }
}

/// Colours from left to right and from top to bottom, with a white border.
fn draw_picture() -> Result<DecodedImage, macon::Error> {
    let (width, height) = PIXELS;
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let border = x == 0 || y == 0 || x == width - 1 || y == height - 1;
            rgba.extend(if border {
                [255, 255, 255, 255]
            } else {
                [(x * 255 / width) as u8, (y * 255 / height) as u8, 160, 255]
            });
        }
    }
    DecodedImage::from_rgba8(width, height, rgba).map_err(macon::Error::Platform)
}

/// The application with everything around its state.
pub fn application() -> Application<Settings> {
    Application::new("Settings", Settings::default())
        .size(320.0, 360.0)
        .on_start(Msg::Load)
}

fn main() -> Result<(), macon::Error> {
    application().run()
}
