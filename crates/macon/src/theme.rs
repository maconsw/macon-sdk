//! Themes, and the roles an element picks from the current theme.
//!
//! An application loads a font of its own with [`UiCx::load_font`](crate::app::UiCx::load_font), or finds one of the system
//! with [`UiCx::system_font`](crate::app::UiCx::system_font). It keeps the [`FontId`] in its state, and
//! [`Ui::theme`](crate::app::Ui::theme) names it: `theme.typography.family = FontFamily::Font(id)`. The message of
//! [`Application::on_start`](crate::app::Application::on_start) is the place to load it, because it comes before the first
//! view.
//!
//! [`Elevation`] is how far an element is raised, and an [`ElevationLevel`] in `Theme::elevation` is what that looks like.

// The return type of `Ui::theme`.
#[doc(inline)]
pub use macon_ui::themes::Theme;

// `Element::text_role`: caption, body, title, headline, mono.
#[doc(inline)]
pub use macon_ui::components::TextRole;

// `Element::tone`: the four button tones.
#[doc(inline)]
pub use macon_ui::components::Tone;

// `Element::surface` and `Element::border`: the background and the border of an element, by their roles in the theme.
#[doc(inline)]
pub use macon_ui::components::BorderRole;
#[doc(inline)]
pub use macon_ui::components::SurfaceRole;

// `Theme::mode`: whether a theme is the light or the dark one.
#[doc(inline)]
pub use macon_ui::themes::ThemeMode;

// The type of the fields of `Theme::colors`, and the short way to write one: `hex(0x0B6E4F)`. The channels are sRGB, like
// the colours of a design tool. `Color` is defined by the engine. Experimental.
#[doc(inline)]
pub use macon_ui::engine::geometry::Color;
#[doc(inline)]
pub use macon_ui::styles::hex;

// `StatusBadge::new`: the colour of a status badge, by its role in the theme. Experimental.
#[doc(inline)]
pub use macon_ui::themes::ColorRole;

/// **Experimental.** The family of a text, for `family` and `mono` of `Theme::typography`: one of the three generic families,
/// or `Font` with the [`FontId`] of a certain font. [`UiCx::set_generic`](crate::app::UiCx::set_generic) takes one too.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::text::FontFamily;

/// **Experimental.** A font that [`UiCx::load_font`](crate::app::UiCx::load_font) loaded or
/// [`UiCx::system_font`](crate::app::UiCx::system_font) found. It is valid until the application ends, and only there: do
/// not save it.
// An application keeps it in its state, so it has to name the type. Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::text::FontId;

/// **Experimental.** How bold a text is: `title_weight` and its neighbours in `Theme::typography`,
/// [`Element::font_weight`](crate::widgets::Element::font_weight) and [`TextRun::weight`](crate::widgets::TextRun::weight)
/// take it. It chooses among the fonts of one family. A family without a bold font draws bold text as regular.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::text::FontWeight;

// `Element::elevation`: how far an element is raised. Experimental.
#[doc(inline)]
pub use macon_ui::components::Elevation;

// The fields of `Theme::elevation`, which an application sets for a look of its own. Experimental.
#[doc(inline)]
pub use macon_ui::themes::ElevationLevel;

/// **Experimental.** A shadow outside or inside an element: what [`ElevationLevel::new`] takes. `BoxShadow::css` has the
/// numbers of `box-shadow` in CSS: right, down, blur and spread.
// Defined by the engine, reached through macon-ui.
#[doc(inline)]
pub use macon_ui::engine::graphics::effect::BoxShadow;
