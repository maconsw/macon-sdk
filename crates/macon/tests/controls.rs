//! Applications that name only SDK items use the controls of a form, a select box and a popup. Each test sends the
//! events of a user and looks at the state of the application. CPU only (the macon-ui test harness).

use macon::app::{NamedKey, WidgetId};
use macon::prelude::*;
use macon::testing::{Harness, dump_display_list};

/// An application whose message is its next state.
struct App<S> {
    state: S,
    view: fn(&S) -> Element<S>,
}

impl<S: Clone + 'static> Ui for App<S> {
    type Msg = S;

    fn update(&mut self, next: S) {
        self.state = next;
    }

    fn view(&self) -> Element<S> {
        (self.view)(&self.state)
    }
}

fn start<S: Clone + 'static>(state: S, view: fn(&S) -> Element<S>) -> Harness<App<S>> {
    Harness::new(App { state, view }, Size::new(400.0, 300.0))
}

fn id(key: &'static str) -> WidgetId {
    WidgetId::from_keys([key])
}

#[test]
fn a_switch_flips_by_a_click_and_by_space() {
    use macon::widgets::Switch;

    let mut ui = start(false, |on| {
        column([Element::switch(Switch::new("Wi-Fi", *on, !*on)).with_key("wifi")])
    });
    ui.click(&id("wifi"));
    assert!(ui.app().state, "the click did not turn it on");
    ui.key(NamedKey::Space);
    assert!(!ui.app().state, "Space did not turn it off");
}

#[test]
fn a_slider_moves_by_its_step_and_stays_in_its_range() {
    use macon::widgets::Slider;

    let mut ui = start(40.0, |volume| {
        let slider = Slider::new(*volume, |volume| volume)
            .range(0.0, 100.0)
            .step(5.0);
        column([Element::slider(slider).with_key("volume")])
    });
    ui.key(NamedKey::Tab).key(NamedKey::ArrowRight);
    assert_eq!(ui.app().state, 45.0);
    ui.key(NamedKey::End).key(NamedKey::ArrowRight);
    assert_eq!(ui.app().state, 100.0);
}

#[test]
fn a_radio_group_selects_one_option_by_its_index() {
    use macon::widgets::RadioGroup;

    let mut ui = start(None, |size| {
        let sizes = RadioGroup::new(["Small", "Medium", "Large"], *size, Some);
        column([Element::radio_group(sizes).with_key("size")])
    });
    ui.key(NamedKey::Tab);
    assert_eq!(ui.app().state, None, "the focus alone selects nothing");
    ui.key(NamedKey::Space);
    assert_eq!(ui.app().state, Some(0));
    ui.key(NamedKey::ArrowDown);
    assert_eq!(ui.app().state, Some(1));
}

#[test]
fn a_progress_bar_shows_its_value_and_takes_no_focus() {
    use macon::widgets::ProgressBar;

    let mut ui = start(0.25, |done| {
        column([Element::progress_bar(ProgressBar::new(*done))])
    });
    let quarter = dump_display_list(ui.render());
    ui.post([0.75]);
    assert_ne!(quarter, dump_display_list(ui.render()));
    ui.key(NamedKey::Tab);
    assert_eq!(ui.focused(), None);
}

#[test]
fn a_select_box_shows_the_option_that_the_user_picks() {
    use macon::widgets::{MenuItem, Select};

    /// The colour that is picked, and whether the menu is open.
    type State = (Option<usize>, bool);

    fn view(&(picked, open): &State) -> Element<State> {
        let mut select =
            Select::new("colour", (picked, true), (picked, false)).placeholder("Pick a colour");
        for (i, name) in ["Red", "Green"].into_iter().enumerate() {
            let option = MenuItem::new(name, name, (Some(i), false));
            select = select.option(option.selected(picked == Some(i)));
        }
        let mut layers = vec![column([select.button()])];
        if open {
            layers.push(select.menu());
        }
        stack(layers)
    }

    let mut ui = start((None, false), view);
    assert!(dump_display_list(ui.render()).contains("Pick a colour"));

    ui.key(NamedKey::Tab).key(NamedKey::Enter);
    assert_eq!(ui.app().state, (None, true), "Enter did not open the menu");
    ui.key(NamedKey::ArrowDown).key(NamedKey::Enter);
    assert_eq!(ui.app().state, (Some(1), false));

    let painted = dump_display_list(ui.render());
    assert!(painted.contains("Green"), "not in:\n{painted}");
    assert!(!painted.contains("Pick a colour"), "still in:\n{painted}");
}

#[test]
fn a_popup_takes_the_focus_and_escape_dismisses_it() {
    use macon::widgets::{Anchor, Popup, WidgetKey};

    let mut ui = start(false, |open| {
        let mut layers = vec![column([button("Filter", true).with_key("filter")])];
        if *open {
            let anchor = Anchor::Widget(WidgetKey::from("filter"));
            let content = column([button("Apply", true).with_key("apply")]);
            layers.push(Element::popup(
                Popup::new(anchor, content).on_dismiss(false),
            ));
        }
        stack(layers)
    });
    ui.key(NamedKey::Tab);
    let opener = ui.focused().expect("the button has the focus");
    ui.key(NamedKey::Enter);
    assert!(ui.app().state, "the popup did not open");
    assert!(dump_display_list(ui.render()).contains("Apply"));
    assert_ne!(ui.focused(), Some(opener.clone()));

    ui.key(NamedKey::Escape);
    assert!(!ui.app().state, "Escape did not dismiss the popup");
    assert_eq!(ui.focused(), Some(opener));
}
