//! An application changes a colour of its theme with names of the SDK only: the colour is what is painted, and the contrast
//! of the result can be checked.

use macon::prelude::*;
use macon::theme::{BorderRole, BoxShadow, Color, Elevation, ElevationLevel, SurfaceRole, hex};
use macon_ui::testing::{Harness, dump_display_list};

const BRAND: Color = hex(0x0B6E4F);
const BRAND_ON_DARK: Color = hex(0x6FDDB6);

/// The theme of the guide.
fn branded(dark: bool) -> Theme {
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    theme.colors.primary = if dark { BRAND_ON_DARK } else { BRAND };
    theme.colors.focus_ring = theme.colors.primary;
    theme
}

/// The names of the pairs that are too close to each other.
fn failures(theme: &Theme) -> Vec<&'static str> {
    let checks = theme.colors.contrast_checks();
    let failed = checks.iter().filter(|check| !check.passes());
    failed.map(|check| check.name).collect()
}

struct App {
    theme: Theme,
}

/// A card at `elevation`, in a window with `theme`.
struct Card {
    theme: Theme,
    elevation: Elevation,
}

impl Ui for Card {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        column([panel([label("Total")]).elevation(self.elevation)]).padding(Insets::all(16.0))
    }

    fn theme(&self) -> Theme {
        self.theme
    }
}

fn picture_of(theme: Theme, elevation: Elevation) -> String {
    let mut ui = Harness::new(Card { theme, elevation }, Size::new(320.0, 240.0));
    dump_display_list(ui.render())
}

impl Ui for App {
    type Msg = ();

    fn update(&mut self, (): ()) {}

    fn view(&self) -> Element<()> {
        column([button("Save", ()).primary().with_key("save")])
    }

    fn theme(&self) -> Theme {
        self.theme
    }
}

#[test]
fn a_colour_is_written_in_srgb() {
    assert_eq!(hex(0xFF8000), Color::rgb(1.0, 128.0 / 255.0, 0.0));
    assert_eq!(hex(0xFFFFFF), Color::WHITE);
}

#[test]
fn an_accent_colour_is_painted() {
    for (dark, fill, text) in [
        (false, "fill=#0B6E4FFF", "color=#FFFFFFFF"),
        (true, "fill=#6FDDB6FF", "color=#0B1F3FFF"),
    ] {
        let app = App {
            theme: branded(dark),
        };
        let mut ui = Harness::new(app, Size::new(320.0, 240.0));
        let painted = dump_display_list(ui.render());
        let button = painted.lines().any(|line| line.contains(fill));
        assert!(button, "{fill} is not in:\n{painted}");
        let label = painted
            .lines()
            .any(|line| line.contains("\"Save\"") && line.contains(text));
        assert!(label, "no label with {text} in:\n{painted}");
    }
}

#[test]
fn the_contrast_of_a_changed_theme_can_be_checked() {
    for dark in [false, true] {
        assert_eq!(failures(&branded(dark)), [""; 0], "dark: {dark}");
    }

    // One colour for both themes is not enough, and the check says where.
    let mut theme = Theme::dark();
    theme.colors.primary = BRAND;
    let failed = failures(&theme);
    for pair in ["primary/surface", "on_primary/primary"] {
        assert!(failed.contains(&pair), "{pair} is not in {failed:?}");
    }
}

#[test]
fn only_a_raised_element_has_a_shadow() {
    for theme in [Theme::light(), Theme::dark()] {
        let flat = picture_of(theme, Elevation::None);
        assert!(!flat.contains("shadow="), "{flat}");
        let mut seen = vec![flat];
        for elevation in [Elevation::Low, Elevation::Medium, Elevation::High] {
            let raised = picture_of(theme, elevation);
            assert!(raised.contains(" shadow="), "{elevation:?}:\n{raised}");
            assert!(
                !seen.contains(&raised),
                "{elevation:?} is like a level below"
            );
            seen.push(raised);
        }
    }
}

/// The level of the guide: a sharp shadow and an outline.
#[test]
fn a_theme_sets_the_look_of_a_level() {
    let mut theme = Theme::light();
    let shadow = BoxShadow::css(4.0, 4.0, 0.0, 0.0, Color::BLACK);
    theme.elevation.low = ElevationLevel::new(
        Some(shadow),
        None,
        SurfaceRole::Surface,
        BorderRole::Outline,
    );
    theme.colors.outline = hex(0x123456);
    let card = picture_of(theme, Elevation::Low);
    let drawn = card.lines().any(|line| {
        line.contains(" shadow=4.00,4.00/0.00/0.00/#000000FF") && line.contains("/#123456FF")
    });
    assert!(drawn, "{card}");
}
