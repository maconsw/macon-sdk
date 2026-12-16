//! The methods of `ElementExt` against the builders of `Element`.

use macon::fluent::ElementExt;
use macon_ui::components::{Element, TextRole, Tone};
use macon_ui::layouts::{Align, Insets, Justify, Length};

use crate::constructors::Kind;
use crate::support::{
    Api, Msg, PARENTS, ROOMY, Screen, assert_same, declared, frame_of, placed, screens,
};

/// One call of `ElementExt`, with its arguments.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Size(f32, f32),
    FillWidth,
    FillHeight,
    PaddingXy(f32, f32),
    AlignCenter,
    JustifyCenter,
    JustifyBetween,
    Headline,
    Title,
    Body,
    Caption,
    Mono,
    Primary,
    Secondary,
    Danger,
    Ghost,
}

impl Op {
    /// The two arguments of a call differ, so exchanging them shows.
    pub const ALL: [Self; 16] = [
        Self::Size(310.0, 130.0),
        Self::FillWidth,
        Self::FillHeight,
        Self::PaddingXy(21.0, 9.0),
        Self::AlignCenter,
        Self::JustifyCenter,
        Self::JustifyBetween,
        Self::Headline,
        Self::Title,
        Self::Body,
        Self::Caption,
        Self::Mono,
        Self::Primary,
        Self::Secondary,
        Self::Danger,
        Self::Ghost,
    ];

    /// The name of the method.
    pub fn name(self) -> &'static str {
        match self {
            Self::Size(..) => "size",
            Self::FillWidth => "fill_width",
            Self::FillHeight => "fill_height",
            Self::PaddingXy(..) => "padding_xy",
            Self::AlignCenter => "align_center",
            Self::JustifyCenter => "justify_center",
            Self::JustifyBetween => "justify_between",
            Self::Headline => "headline",
            Self::Title => "title",
            Self::Body => "body",
            Self::Caption => "caption",
            Self::Mono => "mono",
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Danger => "danger",
            Self::Ghost => "ghost",
        }
    }

    pub fn apply(self, api: Api, e: Element<Msg>) -> Element<Msg> {
        match api {
            Api::Sdk => self.sdk(e),
            Api::Upstream => self.upstream(e),
        }
    }

    fn sdk(self, e: Element<Msg>) -> Element<Msg> {
        match self {
            Self::Size(w, h) => e.size(w, h),
            Self::FillWidth => e.fill_width(),
            Self::FillHeight => e.fill_height(),
            Self::PaddingXy(x, y) => e.padding_xy(x, y),
            Self::AlignCenter => e.align_center(),
            Self::JustifyCenter => e.justify_center(),
            Self::JustifyBetween => e.justify_between(),
            Self::Headline => e.headline(),
            Self::Title => e.title(),
            Self::Body => e.body(),
            Self::Caption => e.caption(),
            Self::Mono => e.mono(),
            Self::Primary => e.primary(),
            Self::Secondary => e.secondary(),
            Self::Danger => e.danger(),
            Self::Ghost => e.ghost(),
        }
    }

    fn upstream(self, e: Element<Msg>) -> Element<Msg> {
        match self {
            Self::Size(w, h) => e.width(Length::Fixed(w)).height(Length::Fixed(h)),
            Self::FillWidth => e.width(Length::Fill(1.0)),
            Self::FillHeight => e.height(Length::Fill(1.0)),
            // Top, right, bottom, left.
            Self::PaddingXy(x, y) => e.padding(Insets::new(y, x, y, x)),
            Self::AlignCenter => e.align(Align::Center),
            Self::JustifyCenter => e.justify(Justify::Center),
            Self::JustifyBetween => e.justify(Justify::SpaceBetween),
            Self::Headline => e.text_role(TextRole::Headline),
            Self::Title => e.text_role(TextRole::Title),
            Self::Body => e.text_role(TextRole::Body),
            Self::Caption => e.text_role(TextRole::Caption),
            Self::Mono => e.text_role(TextRole::Mono),
            Self::Primary => e.tone(Tone::Primary),
            Self::Secondary => e.tone(Tone::Secondary),
            Self::Danger => e.tone(Tone::Danger),
            Self::Ghost => e.tone(Tone::Ghost),
        }
    }

    /// Gives the property of the call another value, so that the call shows even when it sets the default.
    fn contrast(self, e: Element<Msg>) -> Element<Msg> {
        match self {
            Self::Size(..) | Self::FillWidth | Self::FillHeight => {
                e.width(Length::Fixed(40.0)).height(Length::Fixed(36.0))
            }
            Self::PaddingXy(..) => e.padding(Insets::ZERO),
            Self::AlignCenter => e.align(Align::Start),
            Self::JustifyCenter | Self::JustifyBetween => e.justify(Justify::Start),
            Self::Body => e.text_role(TextRole::Headline),
            Self::Headline | Self::Title | Self::Caption | Self::Mono => {
                e.text_role(TextRole::Body)
            }
            Self::Secondary => e.tone(Tone::Primary),
            Self::Primary | Self::Danger | Self::Ghost => e.tone(Tone::Secondary),
        }
    }

    /// The kinds on which the call can be seen, as its documentation says.
    fn shows_on(self, kind: Kind) -> bool {
        match self {
            Self::Size(..) | Self::FillWidth | Self::FillHeight | Self::PaddingXy(..) => true,
            Self::AlignCenter | Self::JustifyCenter => kind.is_container(),
            Self::JustifyBetween => kind.is_container() && kind != Kind::Stack,
            Self::Headline | Self::Title | Self::Body | Self::Caption | Self::Mono => {
                !kind.is_container()
            }
            Self::Primary | Self::Secondary | Self::Danger | Self::Ghost => kind == Kind::Button,
        }
    }

    /// Calling `later` after `self` leaves nothing of `self`.
    fn is_replaced_by(self, later: Self) -> bool {
        let roles = [
            Self::Headline,
            Self::Title,
            Self::Body,
            Self::Caption,
            Self::Mono,
        ];
        let tones = [Self::Primary, Self::Secondary, Self::Danger, Self::Ghost];
        let distributions = [Self::JustifyCenter, Self::JustifyBetween];
        let within = |group: &[Self]| group.contains(&self) && group.contains(&later);
        self == later
            || within(&roles)
            || within(&tones)
            || within(&distributions)
            || matches!(
                (self, later),
                (Self::FillWidth | Self::FillHeight, Self::Size(..))
            )
    }
}

/// The kind with some content. Containers are larger than their children, so that alignment shows.
fn host(kind: Kind) -> Element<Msg> {
    let sample = kind.sample(Api::Upstream);
    if kind.is_container() {
        sample
            .width(Length::Fixed(280.0))
            .height(Length::Fixed(170.0))
    } else {
        sample
    }
}

#[test]
fn every_method_has_a_case() {
    let mut names = Op::ALL.map(Op::name);
    names.sort_unstable();
    let source = include_str!("../../src/fluent.rs");
    let (_, after) = source.split_once("pub trait ElementExt").unwrap();
    let (methods, _) = after.split_once("\n}").unwrap();
    assert_eq!(names.as_slice(), declared(methods, "    fn "));
}

#[test]
fn methods_match_upstream() {
    for op in Op::ALL {
        for kind in Kind::ALL {
            for parent in PARENTS {
                for before in [host(kind), op.contrast(host(kind))] {
                    let [sdk, upstream] = [Api::Sdk, Api::Upstream]
                        .map(|api| placed(parent, op.apply(api, before.clone())));
                    let what = format!("{} on {kind:?}", op.name());
                    assert_same(&what, &screens(), &sdk, &upstream);
                }
            }
        }
    }
}

/// Otherwise `methods_match_upstream` would accept a method that does nothing. It also checks what the
/// documentation says about the elements that ignore a method.
#[test]
fn methods_show_exactly_where_the_documentation_says() {
    for op in Op::ALL {
        for kind in Kind::ALL {
            for parent in PARENTS {
                let before = op.contrast(host(kind));
                let after = op.apply(Api::Sdk, before.clone());
                let [before, after] =
                    [before, after].map(|tree| frame_of(&placed(parent, tree), ROOMY));
                let shows = before != after;
                assert_eq!(shows, op.shows_on(kind), "{} on {kind:?}", op.name());
            }
        }
    }
}

#[test]
fn two_methods_match_upstream_in_either_order() {
    let small = Screen {
        width: 300.0,
        height: 200.0,
        scale: 1.25,
        dark: true,
    };
    for first in Op::ALL {
        for second in Op::ALL {
            for kind in Kind::ALL {
                let [sdk, upstream] = [Api::Sdk, Api::Upstream].map(|api| {
                    let element = second.apply(api, first.apply(api, host(kind)));
                    placed(Element::row, element)
                });
                let what = format!("{} then {} on {kind:?}", first.name(), second.name());
                assert_same(&what, &[ROOMY, small], &sdk, &upstream);
            }
        }
    }
}

#[test]
fn the_last_call_for_a_property_wins() {
    let mut pairs = 0;
    for first in Op::ALL {
        for last in Op::ALL {
            if !first.is_replaced_by(last) {
                continue;
            }
            pairs += 1;
            for kind in Kind::ALL {
                let sdk = last.apply(Api::Sdk, first.apply(Api::Sdk, host(kind)));
                let upstream = last.apply(Api::Upstream, host(kind));
                let what = format!("{} then {} on {kind:?}", first.name(), last.name());
                let [sdk, upstream] = [sdk, upstream].map(|tree| placed(Element::column, tree));
                assert_same(&what, &[ROOMY], &sdk, &upstream);
            }
        }
    }
    // 16 methods repeated, 5 roles, 4 tones and 2 distributions replacing each other, `size` over both fills.
    assert_eq!(pairs, 16 + 5 * 4 + 4 * 3 + 2 + 2);
}

/// Every order of `items`.
fn orders(items: &[Op]) -> Vec<Vec<Op>> {
    if items.is_empty() {
        return vec![Vec::new()];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, first);
            all.push(order);
        }
    }
    all
}

#[test]
fn methods_for_different_properties_commute() {
    let calls = [
        Op::Size(310.0, 130.0),
        Op::PaddingXy(21.0, 9.0),
        Op::AlignCenter,
        Op::JustifyBetween,
        Op::Title,
        Op::Danger,
    ];
    let orders = orders(&calls);
    assert_eq!(orders.len(), 720);
    for kind in Kind::ALL {
        let build = |api, order: &[Op]| {
            let element = order.iter().fold(host(kind), |e, op| op.apply(api, e));
            placed(Element::column, element)
        };
        let upstream = build(Api::Upstream, &calls);
        for order in &orders {
            let what = format!("{order:?} on {kind:?}");
            assert_same(&what, &[ROOMY], &build(Api::Sdk, order), &upstream);
        }
    }
}

/// Panels and buttons have a default padding that only an explicit one replaces, even when it is zero.
#[test]
fn zero_padding_xy_replaces_the_default_padding() {
    for kind in [Kind::Panel, Kind::Button] {
        let bare = kind.sample(Api::Upstream);
        let sdk = bare.clone().padding_xy(0.0, 0.0);
        let upstream = bare.clone().padding(Insets::ZERO);
        assert_same("padding_xy(0, 0)", &screens(), &sdk, &upstream);
        let changed = frame_of(&sdk, ROOMY) != frame_of(&bare, ROOMY);
        assert!(changed, "{kind:?} has no default padding");
    }
}
