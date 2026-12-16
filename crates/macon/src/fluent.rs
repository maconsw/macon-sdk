//! Short forms of common [`Element`] builders: `label("Hi").title()`.
//!
//! macon-ui defines `Element`, so the SDK adds methods to it with a trait. The trait is in the
//! [`prelude`](crate::prelude). Every method only calls public builders of `Element`, so short and long forms can be
//! mixed, and a later call replaces an earlier one for the same property.

use crate::layout::{Align, Insets, Justify, Length};
use crate::theme::{TextRole, Tone};
use crate::widgets::Element;

mod sealed {
    /// Keeps [`ElementExt`](super::ElementExt) for `Element` alone, so that adding a method breaks nobody.
    pub trait Sealed {}

    impl<Msg> Sealed for super::Element<Msg> {}
}

/// Short forms of common [`Element`] builders.
///
/// The SDK implements this trait for `Element`, and nothing else can implement it.
///
/// # Alignment
///
/// `align_*` and `justify_*` place the **children** of a container, like [`Element::align`] and
/// [`Element::justify`], and depend on its direction:
///
/// | Container | `align_*` | `justify_*` |
/// |---|---|---|
/// | `column`, `panel` | horizontal | vertical |
/// | `row` | vertical | horizontal |
/// | `stack` | horizontal | vertical |
///
/// They show only when the container is larger than its children, for example after [`Element::fill`].
///
/// # Text roles
///
/// An element has one text role, so the last call wins: `.title().mono()` is monospace text at its own size, not a
/// monospace title. Children do not inherit it: on a container these methods change nothing.
///
/// # Button tones
///
/// Only buttons have a tone. On any other element these methods change nothing.
pub trait ElementExt: sealed::Sealed + Sized {
    /// A fixed width and height, in logical pixels.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let card: Element<()> = panel(vec![label("Total")]).size(320.0, 180.0);
    /// assert_eq!(card.layout_props().width, Length::Fixed(320.0));
    /// assert_eq!(card.layout_props().height, Length::Fixed(180.0));
    /// ```
    #[must_use]
    fn size(self, width: f32, height: f32) -> Self;

    /// Takes the free width of the container; the height stays as it is.
    ///
    /// Elements that fill the same row share its free width equally. [`Length::Fill`] has other weights.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let save = button("Save", ()).fill_width();
    /// assert_eq!(save.layout_props().width, Length::Fill(1.0));
    /// assert_eq!(save.layout_props().height, Length::Hug);
    /// ```
    #[must_use]
    fn fill_width(self) -> Self;

    /// Takes the free height of the container; the width stays as it is.
    ///
    /// Elements that fill the same column share its free height equally. [`Length::Fill`] has other weights.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let sidebar: Element<()> = column(vec![label("Inbox")]).fill_height();
    /// assert_eq!(sidebar.layout_props().width, Length::Hug);
    /// assert_eq!(sidebar.layout_props().height, Length::Fill(1.0));
    /// ```
    #[must_use]
    fn fill_height(self) -> Self;

    /// Padding of `x` on the left and the right, and of `y` at the top and the bottom.
    ///
    /// Replaces the default padding of panels and buttons, even when both values are zero.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let card: Element<()> = panel(vec![label("Total")]).padding_xy(24.0, 12.0);
    /// let padding = card.layout_props().padding;
    /// assert_eq!((padding.left, padding.right), (24.0, 24.0));
    /// assert_eq!((padding.top, padding.bottom), (12.0, 12.0));
    /// ```
    #[must_use]
    fn padding_xy(self, x: f32, y: f32) -> Self;

    /// Centres the children across the direction of the container ([alignment](ElementExt#alignment)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// // The label is in the middle of the window horizontally, and at its top.
    /// let page: Element<()> = column(vec![label("Hello")]).fill().align_center();
    /// assert_eq!(page.layout_props().align, Align::Center);
    /// assert_eq!(page.layout_props().justify, Justify::Start);
    /// ```
    #[must_use]
    fn align_center(self) -> Self;

    /// Centres the children along the direction of the container ([alignment](ElementExt#alignment)).
    ///
    /// Changes nothing while a child fills the container in that direction.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// // The label is at the left edge of the window, in the middle vertically.
    /// let page: Element<()> = column(vec![label("Hello")]).fill().justify_center();
    /// assert_eq!(page.layout_props().justify, Justify::Center);
    /// assert_eq!(page.layout_props().align, Align::Start);
    /// ```
    #[must_use]
    fn justify_center(self) -> Self;

    /// Puts the free space between the children: the first is at the start of the container and the last at its end
    /// ([alignment](ElementExt#alignment)).
    ///
    /// Changes nothing while a child fills the container in that direction, and in a `stack`.
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let header: Element<()> = row(vec![label("Inbox"), label("3")])
    ///     .fill_width()
    ///     .justify_between();
    /// assert_eq!(header.layout_props().justify, Justify::SpaceBetween);
    /// ```
    #[must_use]
    fn justify_between(self) -> Self;

    /// The largest text ([text roles](ElementExt#text-roles)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let text: Element<()> = label("Welcome").headline();
    /// assert_eq!(text.style_props().text, TextRole::Headline);
    /// ```
    #[must_use]
    fn headline(self) -> Self;

    /// The text of a section title ([text roles](ElementExt#text-roles)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let text: Element<()> = label("Settings").title();
    /// assert_eq!(text.style_props().text, TextRole::Title);
    /// ```
    #[must_use]
    fn title(self) -> Self;

    /// Ordinary text, the default ([text roles](ElementExt#text-roles)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let text: Element<()> = label("Ready").title().body();
    /// assert_eq!(text, label("Ready"));
    /// ```
    #[must_use]
    fn body(self) -> Self;

    /// Small text, for notes and captions ([text roles](ElementExt#text-roles)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let text: Element<()> = label("Saved a minute ago").caption();
    /// assert_eq!(text.style_props().text, TextRole::Caption);
    /// ```
    #[must_use]
    fn caption(self) -> Self;

    /// Monospace text ([text roles](ElementExt#text-roles)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let text: Element<()> = label("cargo run").mono();
    /// assert_eq!(text.style_props().text, TextRole::Mono);
    /// ```
    #[must_use]
    fn mono(self) -> Self;

    /// The main action of a view ([button tones](ElementExt#button-tones)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let save = button("Save", ()).primary();
    /// assert_eq!(save.style_props().tone, Tone::Primary);
    /// ```
    #[must_use]
    fn primary(self) -> Self;

    /// An ordinary action, the default ([button tones](ElementExt#button-tones)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let open = button("Open", ()).primary().secondary();
    /// assert_eq!(open, button("Open", ()));
    /// ```
    #[must_use]
    fn secondary(self) -> Self;

    /// An action that destroys something ([button tones](ElementExt#button-tones)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let delete = button("Delete", ()).danger();
    /// assert_eq!(delete.style_props().tone, Tone::Danger);
    /// ```
    #[must_use]
    fn danger(self) -> Self;

    /// A button without a background or a border, for minor actions ([button tones](ElementExt#button-tones)).
    ///
    /// ```
    /// use macon::prelude::*;
    ///
    /// let cancel = button("Cancel", ()).ghost();
    /// assert_eq!(cancel.style_props().tone, Tone::Ghost);
    /// ```
    #[must_use]
    fn ghost(self) -> Self;
}

impl<Msg> ElementExt for Element<Msg> {
    fn size(self, width: f32, height: f32) -> Self {
        self.width(Length::Fixed(width))
            .height(Length::Fixed(height))
    }

    fn fill_width(self) -> Self {
        self.width(Length::Fill(1.0))
    }

    fn fill_height(self) -> Self {
        self.height(Length::Fill(1.0))
    }

    fn padding_xy(self, x: f32, y: f32) -> Self {
        self.padding(Insets::symmetric(x, y))
    }

    fn align_center(self) -> Self {
        self.align(Align::Center)
    }

    fn justify_center(self) -> Self {
        self.justify(Justify::Center)
    }

    fn justify_between(self) -> Self {
        self.justify(Justify::SpaceBetween)
    }

    fn headline(self) -> Self {
        self.text_role(TextRole::Headline)
    }

    fn title(self) -> Self {
        self.text_role(TextRole::Title)
    }

    fn body(self) -> Self {
        self.text_role(TextRole::Body)
    }

    fn caption(self) -> Self {
        self.text_role(TextRole::Caption)
    }

    fn mono(self) -> Self {
        self.text_role(TextRole::Mono)
    }

    fn primary(self) -> Self {
        self.tone(Tone::Primary)
    }

    fn secondary(self) -> Self {
        self.tone(Tone::Secondary)
    }

    fn danger(self) -> Self {
        self.tone(Tone::Danger)
    }

    fn ghost(self) -> Self {
        self.tone(Tone::Ghost)
    }
}
