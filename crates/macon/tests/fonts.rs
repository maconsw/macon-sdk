//! An application loads a font of its own and chooses it in its theme, with names of the SDK only. CPU only: the harness
//! reads the font file with the engine, but does not measure text with it.

use macon::app::{EngineError, EventFlow, PlatformEvent, UiCx};
use macon::prelude::*;
use macon::testing::{Harness, dump_display_list};
use macon::theme::{FontFamily, FontId, FontWeight};

const FONT: &[u8] = include_bytes!("fonts/MaconGallerySymbols.ttf");
const WINDOW: Size = Size::new(320.0, 240.0);

/// Loads `file` before the first view, like the example of the guide.
struct App {
    file: &'static [u8],
    font: Option<Result<FontId, EngineError>>,
    generic: Option<Result<(), EngineError>>,
    system: Option<FontId>,
}

impl App {
    fn new(file: &'static [u8]) -> Self {
        Self {
            file,
            font: None,
            generic: None,
            system: None,
        }
    }
}

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn on_platform_event(&mut self, event: &PlatformEvent, cx: &mut UiCx<'_>) -> EventFlow {
        if matches!(event, PlatformEvent::Resized { .. }) && self.font.is_none() {
            let font = cx.load_font(self.file.to_vec());
            if let Ok(font) = font {
                self.generic = Some(cx.set_generic(FontFamily::Monospace, font));
            }
            self.font = Some(font);
            self.system = cx.system_font("No Such Family 7f3a");
        }
        EventFlow::Continue
    }

    fn view(&self) -> Element<()> {
        column([
            label("Heading").title(),
            label("Text"),
            label("Code").mono(),
        ])
    }

    fn theme(&self) -> Theme {
        let mut theme = Theme::light();
        if let Some(Ok(font)) = self.font {
            theme.typography.family = FontFamily::Font(font);
            theme.typography.title_weight = FontWeight::BOLD;
        }
        theme
    }
}

/// The line of the picture that draws `text`.
fn line_of(ui: &mut Harness<App>, text: &str) -> String {
    let picture = dump_display_list(ui.render());
    let quoted = format!("\"{text}\"");
    let line = picture.lines().find(|line| line.contains(&quoted));
    line.unwrap_or_else(|| panic!("{text} is not in:\n{picture}"))
        .to_owned()
}

#[test]
fn a_loaded_font_draws_the_text_of_the_theme() {
    let mut ui = Harness::new(App::new(FONT), WINDOW);
    let font = ui.app().font.clone().expect("no font was loaded");
    let family = format!(
        "family={:?} ",
        FontFamily::Font(font.expect("a valid font"))
    );

    let text = line_of(&mut ui, "Text");
    assert!(text.contains(&family), "no {family} in {text}");
    // The family for code is another field of the theme.
    let code = line_of(&mut ui, "Code");
    assert!(code.contains("family=Monospace "), "{code}");
    assert_eq!(ui.app().generic, Some(Ok(())));
    assert_eq!(ui.app().system, None);
}

#[test]
fn a_theme_makes_its_titles_bold() {
    let mut ui = Harness::new(App::new(FONT), WINDOW);
    let title = line_of(&mut ui, "Heading");
    let text = line_of(&mut ui, "Text");
    assert!(title.contains("weight=700"), "{title}");
    assert!(!text.contains("weight="), "{text}");
}

#[test]
fn a_file_that_is_no_font_is_an_error_and_the_text_stays() {
    let mut ui = Harness::new(App::new(b"not a font"), WINDOW);
    let font = ui.app().font.clone();
    assert!(matches!(font, Some(Err(EngineError::Font(_)))), "{font:?}");
    let text = line_of(&mut ui, "Text");
    assert!(text.contains("family=SansSerif "), "{text}");
}
