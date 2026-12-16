//! What the constructors accept: every form of children and of text builds the tree that macon-ui builds from a `Vec`
//! and a `&str`.

use std::borrow::Cow;
use std::iter;

use macon::prelude::*;
use macon_ui::widgets::text_area::TextArea;
use macon_ui::widgets::text_input::TextInput;

use crate::constructors::{Kind, children};
use crate::support::{Api, Msg, assert_same, placed, screens};

/// Every container of the SDK accepts what `given` returns, and builds the tree of macon-ui with `expected` in it.
fn assert_children<C>(form: &str, given: fn() -> C, expected: &[Element<Msg>])
where
    C: IntoIterator<Item = Element<Msg>>,
{
    for kind in Kind::ALL.into_iter().filter(|kind| kind.is_container()) {
        let sdk = kind.build(Api::Sdk, "", given());
        let upstream = kind.build(Api::Upstream, "", expected.to_vec());
        assert_eq!(upstream.children(), expected);
        let [sdk, upstream] = [sdk, upstream].map(|tree| placed(Element::column, tree));
        assert_same(&format!("{kind:?} of {form}"), &screens(), &sdk, &upstream);
    }
}

#[test]
fn children_in_any_form_match_upstream() {
    let expected = children();
    assert_children("an array", children, &expected);
    assert_children("a vector", || children().to_vec(), &expected);
    assert_children("an iterator", || children().into_iter(), &expected);
    // The size hint of these two is not the number of children.
    assert_children(
        "a filtered iterator",
        || {
            let hidden = Element::label("hidden");
            let all = iter::once(hidden.clone()).chain(children());
            all.filter(move |child| *child != hidden)
        },
        &expected,
    );
    assert_children(
        "a flattened iterator",
        || children().map(Some).into_iter().flatten(),
        &expected,
    );
    // The constructors themselves are functions to map with.
    assert_children(
        "a mapped iterator",
        || ["one", "the second"].into_iter().map(label),
        &[Element::label("one"), Element::label("the second")],
    );
}

#[test]
fn one_child_in_any_form_matches_upstream() {
    let expected = [Element::label("only")];
    assert_children("an array", || [label("only")], &expected);
    assert_children("a vector", || vec![label("only")], &expected);
    assert_children("an iterator", || iter::once(label("only")), &expected);
    assert_children("an option", || Some(label("only")), &expected);
}

/// The message type comes from the context here; the list itself says nothing about it.
#[test]
fn no_children_in_any_form_match_upstream() {
    assert_children("an array", || [], &[]);
    assert_children("a vector", Vec::new, &[]);
    assert_children("an iterator", iter::empty, &[]);
    assert_children("an option", || None, &[]);
}

/// The syntax that the fluent API was designed for: nested arrays, and no type named anywhere in the tree.
#[test]
fn nested_arrays_match_upstream() {
    let count = -1;
    let sdk = column([
        label("Counter").title(),
        label(count.to_string()).headline(),
        row([
            button("-", Msg::Press),
            button("+", Msg::Text(String::new())).primary(),
        ])
        .gap(8.0),
    ])
    .fill()
    .align_center()
    .justify_center()
    .gap(16.0);
    let upstream = Element::column(vec![
        Element::label("Counter").text_role(TextRole::Title),
        Element::label("-1").text_role(TextRole::Headline),
        Element::row(vec![
            Element::button("-", Msg::Press),
            Element::button("+", Msg::Text(String::new())).tone(Tone::Primary),
        ])
        .gap(8.0),
    ])
    .width(Length::Fill(1.0))
    .height(Length::Fill(1.0))
    .align(Align::Center)
    .justify(Justify::Center)
    .gap(16.0);
    assert_same("nested arrays", &screens(), &sdk, &upstream);
}

#[test]
fn text_in_any_form_matches_upstream() {
    let owned = String::from("7");
    let number = 7;
    let same = |what: &str, forms: Vec<Element<Msg>>, upstream: Element<Msg>| {
        let upstream = placed(Element::column, upstream);
        for (i, sdk) in forms.into_iter().enumerate() {
            let what = format!("{what}, form {i}");
            assert_same(&what, &screens(), &placed(Element::column, sdk), &upstream);
        }
    };
    same(
        "label",
        vec![
            label("7"),
            label(&owned),
            label(owned.clone()),
            label(number.to_string()),
            label(format!("{number}")),
            label('7'),
            label(Cow::from("7")),
        ],
        Element::label("7"),
    );
    same(
        "button",
        vec![
            button("7", Msg::Press),
            button(&owned, Msg::Press),
            button(number.to_string(), Msg::Press),
        ],
        Element::button("7", Msg::Press),
    );
    same(
        "input",
        vec![
            input("7", Msg::Text),
            input(&owned, Msg::Text),
            input(number.to_string(), |text| Msg::Text(text + "!")),
        ],
        Element::text_input(TextInput::new("7", Msg::Text)),
    );
    same(
        "textarea",
        vec![
            textarea("7", Msg::Notes),
            textarea(&owned, Msg::Notes),
            textarea(number.to_string(), |text| Msg::Notes(text + "!")),
        ],
        Element::text_area(TextArea::new("7", Msg::Notes)),
    );
}
