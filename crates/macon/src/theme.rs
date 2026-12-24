//! Themes, and the roles an element picks from the current theme.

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
