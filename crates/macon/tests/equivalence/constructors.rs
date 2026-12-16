//! The free constructors against the constructors of `Element`.

use macon_ui::components::Element;
use macon_ui::engine::input::NamedKey;
use macon_ui::id::WidgetId;
use macon_ui::layouts::Length;
use macon_ui::testing::Harness;
use macon_ui::widgets::text_area::TextArea;
use macon_ui::widgets::text_input::TextInput;

use crate::support::{
    Api, App, Msg, PARENTS, ROOMY, State, assert_same, assert_same_frame, declared, frame,
    frame_of, placed, screens, start,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Column,
    Row,
    Stack,
    Panel,
    Label,
    Button,
    Input,
    Textarea,
}

impl Kind {
    pub const ALL: [Self; 8] = [
        Self::Column,
        Self::Row,
        Self::Stack,
        Self::Panel,
        Self::Label,
        Self::Button,
        Self::Input,
        Self::Textarea,
    ];

    /// The name of the SDK constructor.
    fn name(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::Row => "row",
            Self::Stack => "stack",
            Self::Panel => "panel",
            Self::Label => "label",
            Self::Button => "button",
            Self::Input => "input",
            Self::Textarea => "textarea",
        }
    }

    pub fn is_container(self) -> bool {
        matches!(self, Self::Column | Self::Row | Self::Stack | Self::Panel)
    }

    /// Containers take `children`, the other kinds take `text`.
    pub fn build(
        self,
        api: Api,
        text: &str,
        children: impl IntoIterator<Item = Element<Msg>>,
    ) -> Element<Msg> {
        match (api, self) {
            (Api::Sdk, Self::Column) => macon::constructors::column(children),
            (Api::Sdk, Self::Row) => macon::constructors::row(children),
            (Api::Sdk, Self::Stack) => macon::constructors::stack(children),
            (Api::Sdk, Self::Panel) => macon::constructors::panel(children),
            (Api::Sdk, Self::Label) => macon::constructors::label(text),
            (Api::Sdk, Self::Button) => macon::constructors::button(text, Msg::Press),
            (Api::Sdk, Self::Input) => macon::constructors::input(text, Msg::Text),
            (Api::Sdk, Self::Textarea) => macon::constructors::textarea(text, Msg::Notes),
            (Api::Upstream, Self::Column) => Element::column(children.into_iter().collect()),
            (Api::Upstream, Self::Row) => Element::row(children.into_iter().collect()),
            (Api::Upstream, Self::Stack) => Element::stack(children.into_iter().collect()),
            (Api::Upstream, Self::Panel) => Element::panel(children.into_iter().collect()),
            (Api::Upstream, Self::Label) => Element::label(text),
            (Api::Upstream, Self::Button) => Element::button(text, Msg::Press),
            (Api::Upstream, Self::Input) => Element::text_input(TextInput::new(text, Msg::Text)),
            (Api::Upstream, Self::Textarea) => Element::text_area(TextArea::new(text, Msg::Notes)),
        }
    }

    /// The kind with some content.
    pub fn sample(self, api: Api) -> Element<Msg> {
        self.build(api, "some text", children())
    }
}

/// Children of different sizes, so that their arrangement shows.
pub fn children() -> [Element<Msg>; 3] {
    [
        Element::label("one"),
        Element::button("second", Msg::Press),
        Element::label("the third"),
    ]
}

#[test]
fn every_constructor_has_a_case() {
    let mut names = Kind::ALL.map(Kind::name).to_vec();
    names.push("screen"); // `screen_matches_upstream`
    names.sort_unstable();
    let source = include_str!("../../src/constructors.rs");
    assert_eq!(names, declared(source, "pub fn "));
}

/// `screen` has no constructor of macon-ui behind it, so it is compared with the tree that its documentation promises.
#[test]
fn screen_matches_upstream() {
    for kind in Kind::ALL {
        // The size and the key of the content are replaced.
        let content = |api| kind.sample(api).width(Length::Fixed(30.0)).with_key("own");
        let sdk = macon::constructors::screen("home", content(Api::Sdk));
        let filled = content(Api::Upstream).fill().with_key("home");
        let upstream = Element::stack(vec![filled]).fill();
        let what = format!("screen of {}", kind.name());
        assert_same(&what, &screens(), &sdk, &upstream);
        for parent in PARENTS {
            let [sdk, upstream] = [&sdk, &upstream].map(|tree| placed(parent, tree.clone()));
            assert_same(&what, &screens(), &sdk, &upstream);
        }
    }
}

#[test]
fn constructors_match_upstream() {
    for kind in Kind::ALL {
        for parent in PARENTS {
            let [sdk, upstream] =
                [Api::Sdk, Api::Upstream].map(|api| placed(parent, kind.sample(api)));
            assert_same(kind.name(), &screens(), &sdk, &upstream);
        }
    }
}

#[test]
fn empty_constructors_match_upstream() {
    for kind in Kind::ALL {
        // Not as the root: the root fills the window, which hides the height of the element.
        let [sdk, upstream] =
            [Api::Sdk, Api::Upstream].map(|api| placed(Element::column, kind.build(api, "", [])));
        assert_same(kind.name(), &screens(), &sdk, &upstream);
    }
}

/// Otherwise `constructors_match_upstream` would accept one constructor in place of another.
#[test]
fn the_samples_tell_the_constructors_apart() {
    for a in Kind::ALL {
        for b in Kind::ALL {
            let [left, right] = [a, b].map(|kind| frame_of(&kind.sample(Api::Upstream), ROOMY));
            assert_eq!(left == right, a == b, "{a:?} and {b:?}");
        }
    }
}

/// A form with one widget of each interactive kind.
fn form(api: Api, state: &State) -> Element<Msg> {
    Element::column(vec![
        Kind::Button.build(api, "Press", []).with_key("button"),
        Kind::Input.build(api, &state.text, []).with_key("input"),
        Kind::Textarea
            .build(api, &state.notes, [])
            .with_key("textarea"),
    ])
}

#[test]
fn interactive_constructors_deliver_the_same_messages() {
    type Step = fn(&mut Harness<App<'_>>);
    let steps: [(&str, Step); 8] = [
        ("click the button", |ui| {
            ui.click(&WidgetId::from_keys(["button"]));
        }),
        ("press Enter on the button", |ui| {
            ui.key(NamedKey::Enter);
        }),
        ("tab to the input", |ui| {
            ui.key(NamedKey::Tab);
        }),
        ("type into the input", |ui| {
            ui.type_text("Adam");
        }),
        ("erase a character", |ui| {
            ui.key(NamedKey::Backspace);
        }),
        ("click the textarea", |ui| {
            ui.click(&WidgetId::from_keys(["textarea"]));
        }),
        ("type into the textarea", |ui| {
            ui.type_text("one");
        }),
        ("break the line", |ui| {
            ui.key(NamedKey::Enter);
        }),
    ];
    let expected = State {
        presses: 2,
        text: "Ada".to_owned(),
        notes: "one\n".to_owned(),
    };
    let sdk_view = |state: &State| form(Api::Sdk, state);
    let upstream_view = |state: &State| form(Api::Upstream, state);
    for screen in screens().into_iter().filter(|s| s.height >= 300.0) {
        let (mut sdk, mut upstream) = (start(&sdk_view, screen), start(&upstream_view, screen));
        for (what, step) in steps {
            step(&mut sdk);
            step(&mut upstream);
            assert_eq!(sdk.app().state, upstream.app().state, "{what}");
            assert_eq!(sdk.focused(), upstream.focused(), "{what}");
            assert_same_frame(what, screen, &frame(&mut sdk), &frame(&mut upstream));
        }
        assert_eq!(sdk.app().state, expected);
    }
}
