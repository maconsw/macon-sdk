"""Mutation kit: break the SDK on purpose and check that the tests notice.

    python3 tools/mutations/run.py > mutations.log; rc=$?; cat mutations.log; exit $rc
    python3 tools/mutations/run.py --report mutations.log     # the tables of docs/MUTATIONS.md

Run it from the root of a COPY of the repository: mutants are written into the source files. The originals are put
back in `finally` and compared, but a killed interpreter cannot do that, so the kit refuses a directory with `.git`.
It deletes nothing. POSIX only, because a timeout kills the whole process group (cargo and the test binary).

1. Base: every oracle (a test that some mutant names) passes on the unchanged tree.
2. Each mutant: every patch has to match exactly once, in memory, before any file is written. Then each predicted
   oracle runs alone.
3. Each run gets one verdict (`classify`):
   - KILLED: exactly that test ran and failed, at an assert macro in one of `TEST_FILES`;
   - SURVIVED (a mutant) or PASS (the base): exactly that test ran and passed;
   - BUILD_ERROR: the mutant does not compile, so it says nothing about the tests;
   - TIMEOUT: the run took longer than `TIMEOUT`;
   - INFRA_ERROR: anything else, for example a panic that is not an assertion of a test. A mutant with a patch that does
     not match gets this verdict for each of its predicted oracles, without running them.

The exit code is 0 only when the base is all PASS and every predicted run is KILLED. The predictions are the `oracles`
of each mutant. `test_run.py` checks the classifier, and that patches and oracles match the real sources, without cargo:

    python3 -B -m unittest discover -s tools/mutations
"""

import os
import re
import signal
import subprocess
import sys

SRC = "crates/macon/src"
TESTS = "crates/macon/tests"
CONSTRUCTORS = f"{SRC}/constructors.rs"
FLUENT = f"{SRC}/fluent.rs"
PRELUDE = f"{SRC}/prelude.rs"
APPLICATION = f"{SRC}/app/application.rs"
APP_TESTS = f"{SRC}/app/tests.rs"
COUNTER = "crates/macon/examples/counter.rs"
FORM = "crates/macon/examples/form.rs"
SCREENS = "crates/macon/examples/screens.rs"

# A failure counts only when it comes from an assertion in one of these files.
TEST_FILES = {
    APP_TESTS,
    f"{TESTS}/equivalence/arguments.rs",
    f"{TESTS}/equivalence/builders.rs",
    f"{TESTS}/equivalence/constructors.rs",
    f"{TESTS}/equivalence/random.rs",
    f"{TESTS}/equivalence/support.rs",
    f"{TESTS}/examples.rs",
    f"{TESTS}/prelude.rs",
    f"{TESTS}/screen.rs",
}

TIMEOUT = 900  # seconds per oracle run, including the rebuild
DRAIN_TIMEOUT = 5  # seconds to read the rest of the output after a timeout

LIB = "lib"  # the unit tests of the library, which are not in a test binary of their own

# Oracles: (test binary, test name).
CHILDREN = ("equivalence", "arguments::children_in_any_form_match_upstream")
ONE_CHILD = ("equivalence", "arguments::one_child_in_any_form_matches_upstream")
NO_CHILDREN = ("equivalence", "arguments::no_children_in_any_form_match_upstream")
NESTED = ("equivalence", "arguments::nested_arrays_match_upstream")
TEXT = ("equivalence", "arguments::text_in_any_form_matches_upstream")
BUILDERS = ("equivalence", "builders::methods_match_upstream")
SHOWS = ("equivalence", "builders::methods_show_exactly_where_the_documentation_says")
LAST_WINS = ("equivalence", "builders::the_last_call_for_a_property_wins")
COMMUTE = ("equivalence", "builders::methods_for_different_properties_commute")
ZERO_PADDING = ("equivalence", "builders::zero_padding_xy_replaces_the_default_padding")
METHOD_CASES = ("equivalence", "builders::every_method_has_a_case")
CONSTRUCT = ("equivalence", "constructors::constructors_match_upstream")
EMPTY = ("equivalence", "constructors::empty_constructors_match_upstream")
MESSAGES = ("equivalence", "constructors::interactive_constructors_deliver_the_same_messages")
CONSTRUCTOR_CASES = ("equivalence", "constructors::every_constructor_has_a_case")
SCREEN_TREE = ("equivalence", "constructors::screen_matches_upstream")
RANDOM = ("equivalence", "random::random_trees_match_upstream")
SCREEN_APART = ("screen", "screen_keeps_the_focus_and_the_scroll_position_apart")
SCREEN_PATH = ("screen", "the_path_to_a_widget_goes_through_the_key_of_its_screen")
SCREEN_SIZE = ("screen", "the_content_has_the_rectangles_that_it_has_without_screen")
SCREEN_CARET = ("screen", "screen_keeps_the_caret_apart")
SCREEN_LIMITS = ("screen", "the_limits_of_the_content_still_count")
COUNTS = ("examples", "the_counter_counts")
FORM_SAVES = ("examples", "the_form_takes_text_and_saves")
FORM_ASKS = ("examples", "the_form_asks_before_it_drops_changes")
SCREENS_APART = ("examples", "the_screens_are_reached_and_keep_their_focus_apart")
SCREENS_THEME = ("examples", "the_screens_change_their_theme")
NAMES = ("prelude", "every_prelude_name_is_the_item_it_stands_for")
REASONS = ("prelude", "every_group_of_the_prelude_states_its_reason")
WINDOW_SIZE = (LIB, "app::tests::size_sets_the_size_of_the_window")
FORWARDS = (LIB, "app::tests::every_method_of_ui_is_forwarded")
SAME_AS_UI = (LIB, "app::tests::a_plain_application_behaves_like_the_ui_alone")
TITLE_FOLLOWS = (LIB, "app::tests::the_title_follows_the_state")
TITLE_UNCHANGED = (LIB, "app::tests::an_unchanged_title_is_not_set_again")
TITLE_COMPUTED = (LIB, "app::tests::the_title_is_computed_once_per_rebuild")
REPORT_ONCE = (LIB, "app::tests::a_rejected_view_is_reported_once")
REPORT_AGAIN = (LIB, "app::tests::a_failure_after_a_good_frame_is_reported_again")
REPORT_OTHER = (LIB, "app::tests::a_different_failure_is_reported_without_a_good_frame_between")
REPORT_NAN = (LIB, "app::tests::an_invalid_window_size_is_reported_once")
REPORT_LOOP = (LIB, "app::tests::a_focus_loop_is_reported_once")
REPORT_GPU = (LIB, "app::tests::a_gpu_error_is_reported_once_and_the_application_keeps_running")
REPORT_GPU_OUTCOMES = (LIB, "app::tests::only_a_good_frame_ends_a_gpu_error")
REPORT_SURFACE = (LIB, "app::tests::an_unusable_surface_is_reported_once")
REPORT_EXHAUSTED = (LIB, "app::tests::a_frame_with_exhausted_resources_is_reported_once")
REPORT_GAVE_UP = (LIB, "app::tests::giving_up_on_the_gpu_is_reported_apart_from_the_loss")
SAME_UNPRESSED = (LIB, "app::tests::shortcuts_that_are_not_pressed_change_nothing")
CHORD = (LIB, "app::tests::a_shortcut_sends_its_message_for_its_chord_alone")
CHORD_SCRIPT = (LIB, "app::tests::a_shortcut_with_a_letter_of_another_script_works")
CHORD_FIELD = (LIB, "app::tests::a_shortcut_works_in_a_text_field_and_types_nothing")
CHORD_ALT_GR = (LIB, "app::tests::a_character_typed_with_alt_gr_is_no_shortcut_unless_it_is_bound")
CHORD_HELD = (LIB, "app::tests::a_held_shortcut_fires_once")
CHORD_ORDER = (LIB, "app::tests::the_application_sees_a_key_before_the_shortcuts")
CHORD_MODAL = (LIB, "app::tests::shortcuts_fire_while_a_modal_is_open_and_can_take_its_escape")
CHORD_CONTEXT = (LIB, "app::tests::the_message_of_a_shortcut_can_use_the_context")
CHORD_UNREAD = (LIB, "app::tests::a_chord_that_cannot_be_read_is_an_error")
CHORD_TWICE = (LIB, "app::tests::a_chord_that_is_bound_twice_is_an_error")
CHORD_PLAIN = (LIB, "app::tests::a_shortcut_of_one_plain_character_is_an_error")
CHORD_FIRST = (LIB, "app::tests::run_returns_the_first_mistake_in_a_shortcut")
START_ONCE = (LIB, "app::tests::the_start_message_is_sent_once_and_before_the_first_view")
START_FOCUS = (LIB, "app::tests::the_start_message_can_give_the_focus")
START_HANDLED = (LIB, "app::tests::the_start_message_is_sent_when_the_application_handles_the_event")
START_ORDER = (LIB, "app::tests::the_application_sees_the_first_size_before_the_start_message")
START_EXIT = (LIB, "app::tests::the_start_message_can_end_the_application")
CLOSE = (LIB, "app::tests::the_close_message_is_sent_instead_of_closing_the_window")
CLOSE_EXIT = (LIB, "app::tests::the_close_message_can_end_the_application")
CLOSE_HANDLED = (LIB, "app::tests::a_close_request_that_the_application_handled_sends_no_message")
COPIES = (LIB, "app::tests::a_message_is_copied_only_when_it_is_sent_and_can_come_again")
STDERR = (LIB, "app::tests::failures_go_to_standard_error_by_default")
STDERR_LINE = (LIB, "app::tests::a_default_report_is_one_line")
STDERR_FULL = (LIB, "app::tests::a_standard_error_that_cannot_be_written_is_ignored")
FORM_FACADE = (LIB, "app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes")
SCREENS_FACADE = (LIB, "app::tests::the_screens_example_has_a_shortcut_for_each_screen_and_for_the_theme")
EXAMPLES_ENGINE = (LIB, "app::tests::the_examples_run_on_the_event_loop_of_the_engine")
CLIP_FORM = (LIB, "app::tests::the_form_example_copies_cuts_and_pastes_through_the_facade")
CLIP_CUT = (LIB, "app::tests::a_cut_in_the_form_example_deletes_only_what_the_clipboard_took")
CLIP_TYPED = (LIB, "app::tests::text_pasted_into_the_form_example_is_what_typing_it_gives")
CLIP_APP = (LIB, "app::tests::application_code_uses_the_clipboard_through_the_context")
CLIP_ENGINE = (LIB, "app::tests::the_form_example_copies_cuts_and_pastes_on_the_event_loop_of_the_engine")
CHILD = (LIB, "app::tests::a_child_that_does_not_finish_its_work_is_an_error")
CHILD_ENDED = (LIB, "app::tests::a_child_that_ended_is_in_time_however_late_it_is_seen")
CHILD_OUTPUT = (LIB, "app::tests::a_child_that_fills_its_pipes_finishes")


def children(container, wrong):
    """A patch that replaces the body of the constructor `container`."""
    return (CONSTRUCTORS, f"    Element::{container}(children.into_iter().collect())", f"    {wrong}")


def role(name, wrong):
    """A patch that makes the text role method `name` set the role `wrong`."""
    return (FLUENT, f"self.text_role(TextRole::{name})", f"self.text_role(TextRole::{wrong})")


def tone(name, wrong):
    """A patch that makes the tone method `name` set the tone `wrong`."""
    return (FLUENT, f"self.tone(Tone::{name})", f"self.tone(Tone::{wrong})")


def forget(signature, body):
    """A patch that removes a method of the shell, so that the default body of `Ui` runs instead."""
    return (APPLICATION, f"    fn {signature} {{\n        {body}\n    }}\n", "")


SCREEN_BODY = "Element::stack(vec![content.fill().with_key(key)]).fill()"
ON_KEY = "        let flow = self.state.on_key(key, cx);\n"
ON_EVENT = "        let flow = self.state.on_platform_event(event, cx);\n"
SHORTCUT_SENT = "        self.state.on_message(msg, cx);\n        EventFlow::Handled\n"
START_SENT = ("                if let Some(msg) = self.start.take() {\n"
              "                    self.state.on_message(msg, cx);\n                }\n")
CLOSE_SENT = "                cx.request_redraw();\n                EventFlow::Handled\n"
GOOD_FRAME = "self.frame_failed = *outcome != FrameOutcome::Success { presented: true }"

# (id, what is wrong, patches as (file, old, new), predicted oracles)
MUTANTS = [
    ("C1", "`column` builds a row", [children("column", "Element::row(children.into_iter().collect())")],
     [CONSTRUCT, EMPTY, NO_CHILDREN, RANDOM]),
    ("C2", "`column` adds a gap", [children("column", "Element::column(children.into_iter().collect()).gap(1.0)")],
     [CONSTRUCT, RANDOM]),
    ("C3", "`row` reverses its children",
     [children("row", "let children: Vec<_> = children.into_iter().collect();\n"
                      "    Element::row(children.into_iter().rev().collect())")],
     [CONSTRUCT, CHILDREN, NESTED, RANDOM]),
    ("C4", "`stack` builds a panel", [children("stack", "Element::panel(children.into_iter().collect())")],
     [CONSTRUCT, RANDOM]),
    ("C5", "`panel` loses its default padding",
     [children("panel", "Element::panel(children.into_iter().collect()).padding(crate::layout::Insets::ZERO)")],
     [CONSTRUCT, RANDOM]),
    ("C6", "`label` sets a text role",
     [(CONSTRUCTORS, "    Element::label(text)", "    Element::label(text).text_role(crate::theme::TextRole::Caption)")],
     [CONSTRUCT, TEXT, RANDOM]),
    ("C7", "`button` is disabled",
     [(CONSTRUCTORS, "    Element::button(text, on_press)", "    Element::button(text, on_press).disabled(true)")],
     [CONSTRUCT, RANDOM]),
    ("C8", "`input` changes the value",
     [(CONSTRUCTORS, "TextInput::new(value, on_change)",
       "TextInput::new(Into::<String>::into(value).to_uppercase(), on_change)")], [CONSTRUCT, MESSAGES]),
    ("C9", "`input` changes the text of its message",
     [(CONSTRUCTORS, "TextInput::new(value, on_change)",
       "TextInput::new(value, move |text: String| on_change(text.to_uppercase()))")], [MESSAGES]),
    ("C10", "`textarea` is one row lower",
     [(CONSTRUCTORS, "TextArea::new(value, on_change)", "TextArea::new(value, on_change).rows(2, 8)")],
     [CONSTRUCT, EMPTY]),
    ("C11", "a constructor without an equivalence case",
     [(CONSTRUCTORS, "/// A piece of text.\n",
       "/// Nothing.\npub fn spacer<Msg>() -> Element<Msg> {\n    Element::label(\"\")\n}\n\n/// A piece of text.\n")],
     [CONSTRUCTOR_CASES]),
    ("C12", "`column` exchanges its first two children",
     [children("column", "let mut children: Vec<_> = children.into_iter().collect();\n"
                         "    if children.len() > 1 {\n        children.swap(0, 1);\n    }\n"
                         "    Element::column(children)")], [CONSTRUCT, CHILDREN, NESTED, RANDOM]),
    ("C13", "`stack` reverses its children",
     [children("stack", "let mut children: Vec<_> = children.into_iter().collect();\n"
                        "    children.reverse();\n    Element::stack(children)")], [CONSTRUCT, CHILDREN, RANDOM]),
    ("C14", "`row` drops its first child", [children("row", "Element::row(children.into_iter().skip(1).collect())")],
     [CONSTRUCT, CHILDREN, ONE_CHILD, NESTED, RANDOM]),
    ("C15", "`panel` drops its last child",
     [children("panel", "let mut children: Vec<_> = children.into_iter().collect();\n"
                        "    children.pop();\n    Element::panel(children)")],
     [CONSTRUCT, CHILDREN, ONE_CHILD, RANDOM]),
    ("C16", "`column` takes the lower size hint of an iterator for its length",
     [children("column", "let children = children.into_iter();\n    let length = children.size_hint().0;\n"
                         "    Element::column(children.take(length).collect())")], [CHILDREN]),
    ("S1", "`screen` puts the key on the outer element",
     [(CONSTRUCTORS, SCREEN_BODY, "Element::stack(vec![content.fill()]).fill().with_key(key)")],
     [SCREEN_APART, SCREEN_CARET, SCREEN_PATH, SCREEN_TREE]),
    ("S2", "`screen` does not fill the content",
     [(CONSTRUCTORS, SCREEN_BODY, "Element::stack(vec![content.with_key(key)]).fill()")],
     [SCREEN_SIZE, SCREEN_LIMITS, SCREEN_TREE]),
    ("S3", "`screen` does not fill its container",
     [(CONSTRUCTORS, SCREEN_BODY, "Element::stack(vec![content.fill().with_key(key)])")],
     [SCREEN_SIZE, SCREEN_LIMITS, SCREEN_TREE]),
    ("S4", "`screen` ignores the key",
     [(CONSTRUCTORS, SCREEN_BODY, "let _: Key = key.into();\n    Element::stack(vec![content.fill()]).fill()")],
     [SCREEN_APART, SCREEN_CARET, SCREEN_PATH, SCREEN_TREE]),
    ("S5", "`screen` puts the key on the content and adds no element",
     [(CONSTRUCTORS, SCREEN_BODY, "content.fill().with_key(key)")],
     [SCREEN_APART, SCREEN_CARET, SCREEN_PATH, SCREEN_SIZE, SCREEN_TREE]),
    ("S6", "`screen` keeps the own key of the content",
     [(CONSTRUCTORS, SCREEN_BODY,
       "let key = content.key().cloned().unwrap_or_else(|| key.into());\n    " + SCREEN_BODY)], [SCREEN_TREE]),
    ("F1", "`size` exchanges width and height",
     [(FLUENT, "self.width(Length::Fixed(width))", "self.width(Length::Fixed(height))"),
      (FLUENT, ".height(Length::Fixed(height))", ".height(Length::Fixed(width))")], [BUILDERS, RANDOM]),
    ("F2", "`size` sets a minimum instead of the height",
     [(FLUENT, ".height(Length::Fixed(height))", ".min_size(crate::layout::Size::new(0.0, height))")],
     [BUILDERS, COMMUTE, RANDOM]),
    ("F3", "`fill_width` sets the height", [(FLUENT, "self.width(Length::Fill(1.0))", "self.height(Length::Fill(1.0))")],
     [BUILDERS, RANDOM]),
    ("F4", "`fill_height` has another weight",
     [(FLUENT, "self.height(Length::Fill(1.0))", "self.height(Length::Fill(2.0))")], [BUILDERS, RANDOM]),
    ("F5", "`padding_xy` exchanges x and y",
     [(FLUENT, "Insets::symmetric(x, y)", "Insets::symmetric(y, x)")], [BUILDERS, COMMUTE, RANDOM]),
    ("F6", "`padding_xy(0, 0)` keeps the default padding",
     [(FLUENT, "        self.padding(Insets::symmetric(x, y))",
       "        if x == 0.0 && y == 0.0 {\n            return self;\n        }\n"
       "        self.padding(Insets::symmetric(x, y))")], [ZERO_PADDING]),
    ("F7", "`align_center` aligns to the end", [(FLUENT, "self.align(Align::Center)", "self.align(Align::End)")],
     [BUILDERS, RANDOM]),
    ("F8", "`align_center` works on the other axis",
     [(FLUENT, "self.align(Align::Center)", "self.justify(Justify::Center)")], [BUILDERS, COMMUTE]),
    ("F9", "`justify_center` also aligns",
     [(FLUENT, "self.justify(Justify::Center)", "self.justify(Justify::Center).align(Align::Center)")],
     [BUILDERS, RANDOM]),
    ("F10", "`justify_between` centres",
     [(FLUENT, "self.justify(Justify::SpaceBetween)", "self.justify(Justify::Center)")], [BUILDERS, RANDOM]),
    ("F11", "`headline` sets the title role", [role("Headline", "Title")], [BUILDERS, RANDOM]),
    ("F12", "`title` sets the headline role", [role("Title", "Headline")], [BUILDERS, COMMUTE]),
    ("F13", "`body` does nothing", [(FLUENT, "self.text_role(TextRole::Body)", "self")],
     [BUILDERS, SHOWS, LAST_WINS, RANDOM]),
    ("F14", "`caption` sets the body role", [role("Caption", "Body")], [BUILDERS, SHOWS]),
    ("F15", "`mono` sets the caption role", [role("Mono", "Caption")], [BUILDERS, RANDOM]),
    ("F16", "`primary` sets the danger tone", [tone("Primary", "Danger")], [BUILDERS, RANDOM]),
    ("F17", "`secondary` does nothing", [(FLUENT, "self.tone(Tone::Secondary)", "self")],
     [BUILDERS, SHOWS, LAST_WINS]),
    ("F18", "`danger` sets the primary tone", [tone("Danger", "Primary")], [BUILDERS, COMMUTE]),
    ("F19", "`ghost` sets the secondary tone", [tone("Ghost", "Secondary")], [BUILDERS, SHOWS]),
    ("F20", "a method without an equivalence case",
     [(FLUENT, "    /// The largest text", "    /// Nothing.\n    fn nothing(self) -> Self {\n        self\n    }\n\n"
       "    /// The largest text")], [METHOD_CASES]),
    ("P1", "the prelude exports a name nobody reviewed",
     [(PRELUDE, "pub use crate::widgets::Element;", "pub use crate::widgets::Element;\npub use crate::widgets::TextInput;")],
     [NAMES]),
    ("P2", "a group of the prelude has no reason",
     [(PRELUDE, "// The constructors that `Ui::view` builds the tree with.\n", "")], [REASONS]),
    ("E1", "the increment button of the counter counts down",
     [(COUNTER, "button(\"+\", Msg::Increment)", "button(\"+\", Msg::Decrement)")], [COUNTS]),
    ("E2", "the form does not notice a changed name",
     [(FORM, "(self.name, self.unsaved) = (name, true)", "self.name = name")],
     [FORM_SAVES, FORM_ASKS, FORM_FACADE, EXAMPLES_ENGINE]),
    ("E3", "the form closes although it has changes",
     [(FORM, "Msg::Close if self.unsaved =>", "Msg::Close if false =>")],
     [FORM_ASKS, FORM_FACADE, EXAMPLES_ENGINE]),
    ("E4", "the form does not close when its changes are discarded",
     [(FORM, "Msg::Close | Msg::Discard => cx.exit()", "Msg::Close => cx.exit()")], [FORM_ASKS]),
    ("E5", "saving leaves the question of the form open",
     [(FORM, "(self.unsaved, self.asking) = (false, false)", "self.unsaved = false")],
     [FORM_ASKS, FORM_FACADE, EXAMPLES_ENGINE]),
    ("E6", "the form has no Ctrl+S", [(FORM, "        .shortcut(\"Ctrl+S\", Msg::Save)\n", "")],
     [FORM_FACADE, EXAMPLES_ENGINE]),
    ("E7", "the form gets no message when the window closes",
     [(FORM, "        .on_close(Msg::Close)", "")], [FORM_FACADE, EXAMPLES_ENGINE]),
    ("E8", "the title of the form shows no changes",
     [(FORM, "if self.unsaved { \" *\" } else { \"\" }", "\"\"")], [FORM_FACADE]),
    ("E9", "the screens example does without `screen`",
     [(SCREENS, "screen(\"home\", self.home())", "self.home().fill()"),
      (SCREENS, "screen(\"settings\", self.settings())", "self.settings().fill()")], [SCREENS_APART]),
    ("E10", "the shortcut of the settings shows the home screen",
     [(SCREENS, ".shortcut(\"Ctrl+2\", Msg::Go(Screen::Settings))", ".shortcut(\"Ctrl+2\", Msg::Go(Screen::Home))")],
     [SCREENS_FACADE, EXAMPLES_ENGINE]),
    ("E11", "the screens example ignores its theme",
     [(SCREENS, "        if self.dark {\n            Theme::dark()", "        if false {\n            Theme::dark()")],
     [SCREENS_THEME, EXAMPLES_ENGINE]),
    ("E12", "the form does not notice a change of a name that it has saved",
     [(FORM, "(self.name, self.unsaved) = (name, true)", "(self.unsaved, self.name) = (self.name.is_empty(), name)")],
     [FORM_ASKS, FORM_FACADE]),
    ("E13", "the form ignores the text of the name", [(FORM, "(self.name, self.unsaved) = (name, true)", "drop(name)")],
     [FORM_SAVES, FORM_ASKS, FORM_FACADE, EXAMPLES_ENGINE]),
    ("E14", "the screens example has no shortcuts",
     [(SCREENS, "        .shortcut(\"Ctrl+1\", Msg::Go(Screen::Home))\n"
                "        .shortcut(\"Ctrl+2\", Msg::Go(Screen::Settings))\n"
                "        .shortcut(\"F2\", Msg::ToggleTheme)\n", "")],
     [SCREENS_FACADE, EXAMPLES_ENGINE]),
    ("A1", "the shell does not forward `theme`", [forget("theme(&self) -> Theme", "self.state.theme()")], [FORWARDS]),
    ("A2", "the shell does not forward `on_key`",
     [(APPLICATION, ON_KEY, "        let flow = EventFlow::Continue;\n")], [FORWARDS, CHORD_ORDER]),
    ("A3", "the shell does not forward `on_message`",
     [forget("on_message(&mut self, msg: A::Msg, cx: &mut UiCx<'_>)", "self.state.on_message(msg, cx);")], [FORWARDS]),
    ("A4", "the shell does not forward `on_platform_event`",
     [(APPLICATION, ON_EVENT, "        let flow = EventFlow::Continue;\n")], [FORWARDS, CLOSE_HANDLED]),
    ("A5", "the shell puts the view into another element",
     [(APPLICATION, "        self.state.view()", "        Element::stack(vec![self.state.view()])")], [SAME_AS_UI]),
    ("A6", "the runner asks for a rebuild after every event",
     [(APPLICATION, "        self.update_title(window);",
       "        self.ui.app_mut();\n        self.update_title(window);")],
     [SAME_AS_UI, TITLE_COMPUTED]),
    ("A7", "a view error is reported at every event",
     [(APPLICATION, "        (Some(Error::View(current)), Some(now)) if is_same_view_error(current, now) => false,\n",
       "")],
     [REPORT_ONCE, REPORT_NAN, REPORT_LOOP, STDERR]),
    ("A8", "a view error is never reported",
     [(APPLICATION, "(frame_failed, &self.frame_error)", "(false, &self.frame_error)")],
     [REPORT_ONCE, REPORT_AGAIN, REPORT_OTHER, REPORT_NAN, STDERR]),
    ("A9", "a view error after a good frame is not reported again",
     [(APPLICATION, "        (None, None) => false,", "        (_, None) => false,")], [REPORT_AGAIN, STDERR]),
    ("A10", "only the first view error is reported until a good frame",
     [(APPLICATION, "if is_same_view_error(current, now) => false",
       "if current == now || now != current => false")],
     [REPORT_OTHER]),
    ("A11", "view errors are compared with `==` alone",
     [(APPLICATION, "    a == b || (invalid_size(a) && invalid_size(b))", "    a == b")], [REPORT_NAN]),
    ("A12", "a focus loop is not reported",
     [(APPLICATION, "(settle_failed, &self.settle_error)", "(false, &self.settle_error)")], [REPORT_LOOP]),
    ("A13", "a GPU error is reported at every frame",
     [(APPLICATION, "                    && is_same_gpu_error(current, error)\n",
       "                    && is_same_gpu_error(current, error)\n                    && false\n")], [REPORT_GPU]),
    ("A14", "a GPU error after a good frame is not reported again",
     [(APPLICATION, "if !self.frame_failed {", "if false {")], [REPORT_GPU]),
    ("A15", "a GPU error ends the application",
     [(APPLICATION, "        let (gpu_failed, exhausted) = self.keep_gpu_error(&event);\n",
       "        let (gpu_failed, exhausted) = self.keep_gpu_error(&event);\n"
       "        if gpu_failed {\n            window.host().exit();\n        }\n")], [REPORT_GPU]),
    ("A16", "`on_error` does not replace the default report",
     [(APPLICATION, "        self.report = Box::new(report);", "        let _ = report;")],
     [REPORT_ONCE, REPORT_GPU]),
    ("A17", "the default report panics when standard error cannot be written",
     [(APPLICATION, 'let _ = writeln!(io::stderr(), "macon: {error}");', 'eprintln!("macon: {error}");')],
     [STDERR_FULL]),
    ("A18", "the title is set when it did not change",
     [(APPLICATION, "if title != self.shown_title {", "if true {")], [TITLE_UNCHANGED]),
    ("A19", "the title is set only once",
     [(APPLICATION, "if views == self.titled_views && events == self.titled_events {",
       "if self.titled_views > 0 {")],
     [TITLE_FOLLOWS, TITLE_COMPUTED]),
    ("A20", "the title is computed at every event",
     [(APPLICATION, "if views == self.titled_views && events == self.titled_events {", "if false {")], [TITLE_COMPUTED]),
    ("A21", "`size` exchanges width and height",
     [(APPLICATION, "self.window.size = Size::new(width, height);", "self.window.size = Size::new(height, width);")],
     [WINDOW_SIZE]),
    ("A22", "a frame that has to be drawn again ends a GPU error",
     [(APPLICATION, GOOD_FRAME, f"{GOOD_FRAME} && !matches!(outcome, FrameOutcome::NeedsRetry(_))")],
     [REPORT_GPU_OUTCOMES]),
    ("A23", "a hidden frame ends a GPU error",
     [(APPLICATION, GOOD_FRAME, f"{GOOD_FRAME} && !matches!(outcome, FrameOutcome::Success {{ .. }})")],
     [REPORT_GPU_OUTCOMES]),
    ("A24", "a frame with parts missing ends a GPU error",
     [(APPLICATION, GOOD_FRAME, f"{GOOD_FRAME} && *outcome != FrameOutcome::ResourceExhausted")],
     [REPORT_GPU_OUTCOMES]),
    ("A25", "surface errors are compared with `==` alone",
     [(APPLICATION, "    a == b || matches!((a, b), (Surface(_), Surface(_)))",
       "    a == b || matches!((a, b), (Surface(_), Surface(_)) if false)")], [REPORT_SURFACE]),
    ("A26", "only the first GPU error is reported until a good frame",
     [(APPLICATION, "    a == b || matches!((a, b), (Surface(_), Surface(_)))",
       "    a == b || matches!((a, b), (Surface(_), _))")], [REPORT_SURFACE]),
    ("A27", "the shell calls `theme` and answers with a theme of macon-ui",
     [(APPLICATION, "        self.state.theme()", "        let _ = self.state.theme();\n        Theme::dark()")],
     [FORWARDS]),
    ("A28", "the default report does not escape a line feed",
     [(APPLICATION, r""".replace('\n', "\\n")""", "")], [STDERR_LINE]),
    ("A29", "the default report does not escape a carriage return",
     [(APPLICATION, r""".replace('\r', "\\r")""", "")], [STDERR_LINE]),
    ("A30", "the shortcuts are asked before the `on_key` of the application",
     [(APPLICATION, ON_KEY,
       "        if !key.repeat && let Some(msg) = message_of(&self.shortcuts, key) {\n"
       "            self.state.on_message(msg, cx);\n            return EventFlow::Handled;\n        }\n" + ON_KEY)],
     [CHORD_ORDER]),
    ("A31", "a shortcut that is held down repeats",
     [(APPLICATION, "if flow != EventFlow::Continue || key.repeat {", "if flow != EventFlow::Continue {")],
     [CHORD_HELD]),
    ("A32", "a shortcut of one plain character is accepted",
     [(APPLICATION, ".is_ok_and(|chord| is_plain(&chord))", ".is_ok_and(|chord| is_plain(&chord) && false)")],
     [CHORD_PLAIN, CHORD_FIRST]),
    ("A33", "a shortcut of Shift and a character is accepted",
     [(APPLICATION, "!(chord.ctrl() || chord.alt()", "!(chord.ctrl() || chord.shift() || chord.alt()")],
     [CHORD_PLAIN]),
    ("A34", "a function key alone is rejected like a character",
     [(APPLICATION, "matches!(chord.key(), ChordKey::Char(_)) && ", "")], [CHORD_PLAIN]),
    ("A35", "a chord that is bound already is ignored",
     [(APPLICATION, "    shortcuts\n        .bind(&chord, msg)\n",
       "    let is_bound = |new: KeyChord| shortcuts.iter().any(|(bound, _)| *bound == new);\n"
       "    if KeyChord::parse(&chord).is_ok_and(is_bound) {\n        return Ok(shortcuts);\n    }\n"
       "    shortcuts\n        .bind(&chord, msg)\n")], [CHORD_TWICE]),
    ("A36", "a mistake in a shortcut is dropped with all the shortcuts",
     [(APPLICATION, "shortcuts: self.shortcuts?,", "shortcuts: self.shortcuts.unwrap_or_default(),")],
     [CHORD_UNREAD, CHORD_TWICE, CHORD_PLAIN]),
    ("A37", "`run` returns the last mistake in a shortcut",
     [(APPLICATION,
       "self\n            .shortcuts\n            .and_then(|shortcuts| bind(shortcuts, chord.into(), msg));",
       "match self.shortcuts {\n            Ok(shortcuts) => bind(shortcuts, chord.into(), msg),\n"
       "            Err(first) => bind(Shortcuts::new(), chord.into(), msg).and(Err(first)),\n        };")],
     [CHORD_FIRST]),
    ("A38", "the key of a shortcut also goes to the widget with the focus",
     [(APPLICATION, SHORTCUT_SENT, "        self.state.on_message(msg, cx);\n        flow\n")],
     [CHORD_FIELD, CHORD_ALT_GR, CHORD_MODAL]),
    ("A39", "the message of a shortcut goes to `update` alone",
     [(APPLICATION, SHORTCUT_SENT, "        self.state.update(msg);\n        EventFlow::Handled\n")], [CHORD_CONTEXT]),
    ("A40", "a shortcut depends on upper and lower case",
     [(APPLICATION, "!bound.eq_ignore_ascii_case(pressed)", "bound != pressed")], [CHORD]),
    ("A41", "upper and lower case are the same only in ASCII",
     [(APPLICATION, "bound.is_ascii() && pressed.is_ascii() && ", "")], [CHORD_SCRIPT]),
    ("A42", "a key that is no shortcut asks for a frame",
     [(APPLICATION, "        let Some(msg) = message_of(&self.shortcuts, key) else {\n",
       "        let Some(msg) = message_of(&self.shortcuts, key) else {\n            cx.request_redraw();\n")],
     [SAME_AS_UI, SAME_UNPRESSED]),
    ("A43", "the start message is sent at each resize",
     [(APPLICATION, "self.start.take()", "self.start.clone()")], [START_ONCE]),
    ("A44", "the start message is sent after the first view",
     [(APPLICATION, START_SENT, ""),
      (APPLICATION, "        self.ui.handle(event, window.host());\n",
       "        let scope = self.ui.handle(event, window.host());\n"
       "        if self.ui.view_count() == 1 && let Some(msg) = self.ui.app_mut().start.take() {\n"
       "            self.ui.post(scope, [msg], window.host());\n        }\n")], [START_ONCE, START_EXIT]),
    ("A45", "the start message is not sent when the application handles the event",
     [(APPLICATION, "if let Some(msg) = self.start.take() {",
       "if flow == EventFlow::Continue && let Some(msg) = self.start.take() {")], [START_HANDLED]),
    ("A46", "the start message goes to `update` alone",
     [(APPLICATION, START_SENT, START_SENT.replace("on_message(msg, cx)", "update(msg)"))], [START_FOCUS, START_EXIT]),
    ("A47", "the window closes although the close message was sent",
     [(APPLICATION, CLOSE_SENT, "                cx.request_redraw();\n                flow\n")], [CLOSE]),
    ("A48", "the close message is sent although the application handled the event",
     [(APPLICATION, "PlatformEvent::CloseRequested if flow == EventFlow::Continue => {",
       "PlatformEvent::CloseRequested => {")], [CLOSE_HANDLED]),
    ("A49", "the close message asks for no frame",
     [(APPLICATION, CLOSE_SENT, "                EventFlow::Handled\n")], [CLOSE]),
    ("A50", "the close message is sent once, and then the window closes",
     [(APPLICATION, "self.close.clone()", "self.close.take()")], [CLOSE]),
    ("A51", "the window stays open, but no close message is sent",
     [(APPLICATION, "let Some(msg) = self.close.clone() else {\n                    return flow;\n                };\n"
                    "                self.state.on_message(msg, cx);\n",
       "if self.close.is_none() {\n                    return flow;\n                }\n")], [CLOSE, CLOSE_EXIT]),
    ("A52", "the start message is sent before the application sees the event",
     [(APPLICATION, START_SENT, ""),
      (APPLICATION, ON_EVENT,
       "        if matches!(event, PlatformEvent::Resized { .. })\n"
       "            && let Some(msg) = self.start.take()\n        {\n"
       "            self.state.on_message(msg, cx);\n        }\n" + ON_EVENT)], [START_ORDER]),
    ("A53", "the close message is copied at every event",
     [(APPLICATION, ON_EVENT, ON_EVENT + "        let close = self.close.clone();\n"),
      (APPLICATION, "let Some(msg) = self.close.clone() else {", "let Some(msg) = close else {")], [COPIES]),
    ("A54", "the runner drops the answers of the clipboard",
     [(APPLICATION, "        self.ui.handle(event, window.host());\n",
       "        if !matches!(event, PlatformEvent::ClipboardText(_)) {\n"
       "            self.ui.handle(event, window.host());\n        }\n")],
     [CLIP_FORM, CLIP_CUT, CLIP_TYPED, CLIP_APP, CLIP_ENGINE]),
    ("A55", "the shell takes every key with Ctrl, so text fields get no copy, cut or paste",
     [(APPLICATION, "        let Some(msg) = message_of(&self.shortcuts, key) else {\n            return flow;\n",
       "        let Some(msg) = message_of(&self.shortcuts, key) else {\n"
       "            return if key.modifiers.ctrl { EventFlow::Handled } else { flow };\n")],
     [CLIP_FORM, CLIP_TYPED, CLIP_ENGINE]),
    ("A56", "exhausted resources are not reported", [(APPLICATION, "(false, starts)", "(false, starts && false)")],
     [REPORT_EXHAUSTED]),
    ("A57", "exhausted resources are reported at every frame",
     [(APPLICATION, " && self.exhausted_error.is_none();", ";")], [REPORT_EXHAUSTED]),
    ("A58", "exhausted resources after a good frame are not reported again",
     [(APPLICATION, "                    self.exhausted_error = None;\n", "")], [REPORT_EXHAUSTED]),
    ("A59", "giving up on the GPU is not reported",
     [(APPLICATION, "            (self.report)(&error);\n", "            let _ = error;\n")], [REPORT_GAVE_UP]),
    ("A60", "giving up on the GPU is reported like any other GPU error",
     [(APPLICATION, "Some(Error::GpuUnavailable(error.clone()))", "Some(Error::Platform(error.clone()))")],
     [REPORT_GAVE_UP]),
    ("T1", "a child process that ran no test counts as a success",
     [(APP_TESTS, "status.success() && one_test_worked", "status.success()")],
     [CHILD]),
    ("T2", "a child process may run for ever",
     [(APP_TESTS, "let late = Instant::now() >= deadline;", "let late = Instant::now() >= deadline && false;")],
     [CHILD]),
    ("T3", "a child process that is late is reported, but not stopped",
     [(APP_TESTS, '                self.child.kill().expect("the child can be stopped");\n', "")], [CHILD]),
    ("T4", "a child process that ended is late when it is seen after the limit",
     [(APP_TESTS, "if state.is_some() {", "if state.is_some() && !late {")], [CHILD_ENDED]),
    ("T5", "the output of a child process is not read while it runs",
     [(APP_TESTS, "        let mut bytes = Vec::new();",
       "        thread::sleep(CHILD_LIMIT * 2);\n        let mut bytes = Vec::new();")], [CHILD_OUTPUT]),
]

VERDICTS = ["PASS", "KILLED", "SURVIVED", "BUILD_ERROR", "TIMEOUT", "INFRA_ERROR"]
ASSERT_RE = re.compile(r"\bassert(?:_eq|_ne)?!\s*\(")


def oracles():
    """Every oracle that some mutant names, in order of appearance."""
    return list(dict.fromkeys(oracle for _, _, _, names in MUTANTS for oracle in names))


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return f.read()


def write(path, text):
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def patched(patches):
    """{path: (original, mutated)}, or ValueError when a patch does not match exactly once. Writes nothing."""
    files = {}
    for path, old, new in patches:
        original, text = files.get(path) or (read(path),) * 2
        if "\r\n" in original:
            old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
        if text.count(old) != 1:
            raise ValueError(f"{text.count(old)} matches in {path} for {old!r}")
        files[path] = (original, text.replace(old, new))
    return files


def panic_site(out, name):
    """(path, line) of the first panic of the test `name`, or None."""
    m = re.search(rf"^thread '{re.escape(name)}' (?:\(\d+\) )?panicked at (.+?):(\d+):\d+:", out, re.M)
    return (m[1].replace("\\", "/"), int(m[2])) if m else None


def classify(out, code, timed_out, name, mutated):
    """(verdict, reason) of one oracle run; the rules are in the module documentation."""
    if timed_out:
        return "TIMEOUT", "the process group was killed"
    ran_one = re.search(r"^running 1 test$", out, re.M) is not None
    if not ran_one and re.search(r"^error(\[E\d+\])?: ", out, re.M):
        return "BUILD_ERROR", "the compiler reported an error"
    result = re.search(rf"^test {re.escape(name)} \.\.\. (\w+)$", out, re.M)
    if not ran_one or result is None:
        return "INFRA_ERROR", f"exit {code}, but the test did not run"
    if code == 0 and result[1] == "ok":
        return ("SURVIVED" if mutated else "PASS"), "the test passed"
    if code != 101 or result[1] != "FAILED":
        return "INFRA_ERROR", f"exit {code} with the result {result[1]}"
    site = panic_site(out, name)
    if site is None:
        return "INFRA_ERROR", "the test failed without a panic of its own"
    path, number = site
    if path not in TEST_FILES:
        return "INFRA_ERROR", f"panic outside the tests, at {path}:{number}"
    lines = read(path).splitlines()
    line = lines[number - 1] if number <= len(lines) else ""
    if not ASSERT_RE.search(line.split("//")[0]):
        return "INFRA_ERROR", f"panic at {path}:{number} is not an assertion"
    return "KILLED", f"assertion at {path}:{number}"


def run_command(cmd, timeout):
    """(output, exit code, timed out). A timeout kills the whole process group of `cmd`."""
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        out, _ = proc.communicate(timeout=timeout)
        return out.decode("utf-8", "replace"), proc.returncode, False
    except subprocess.TimeoutExpired:
        pass
    except BaseException:
        kill_group(proc)
        raise
    kill_group(proc)
    try:
        out, _ = proc.communicate(timeout=DRAIN_TIMEOUT)
    except subprocess.TimeoutExpired as e:
        out = e.output or b""
        proc.stdout.close()
    return out.decode("utf-8", "replace"), proc.returncode, True


def kill_group(proc):
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass


def run(label, oracle, mutated):
    binary, name = oracle
    target = ["--lib"] if binary == LIB else ["--test", binary]
    cmd = ["cargo", "test", "-p", "macon-sdk", "--locked", *target, "--", "--exact", name, "--nocapture"]
    out, code, timed_out = run_command(cmd, TIMEOUT)
    verdict, reason = classify(out, code, timed_out, name, mutated)
    print(f"RUN {label} | {binary}::{name} | {verdict} | {reason}", flush=True)
    if verdict not in ("PASS", "KILLED"):
        print("\n".join(f"    {line[:300]}" for line in out.splitlines()[-40:]), flush=True)
    return verdict


def restore(files):
    """Puts the originals back, all of them even when one write fails. True when every file is as before."""
    for path, (original, _) in files.items():
        try:
            write(path, original)
        except OSError as e:
            print(f"cannot restore {path}: {e}")
    return all(read(path) == original for path, (original, _) in files.items())


def main():
    if os.name != "posix":
        print(f"INFRA_ERROR: the kit needs POSIX process groups; this is {sys.platform}")
        return 1
    if os.path.exists(".git"):
        print("INFRA_ERROR: this is a checkout; run the kit from a copy without .git")
        return 1
    if any([run("base", oracle, mutated=False) != "PASS" for oracle in oracles()]):
        print("INFRA_ERROR: the base is not green")
        return 1
    return run_mutants()


def run_mutants():
    """Runs the predicted oracles of every mutant and prints the result. The exit code of the kit."""
    counts = dict.fromkeys(VERDICTS, 0)
    for mutant, _, patches, names in MUTANTS:
        try:
            files = patched(patches)
        except ValueError as e:
            for binary, name in names:
                print(f"RUN {mutant} | {binary}::{name} | INFRA_ERROR | {e}")
            counts["INFRA_ERROR"] += len(names)
            continue
        restored = False
        try:
            for path, (_, text) in files.items():
                write(path, text)
            for oracle in names:
                counts[run(mutant, oracle, mutated=True)] += 1
        finally:
            restored = restore(files)
        if not restored:
            print("INFRA_ERROR: a source file could not be restored")
            return 1
    killed = counts["KILLED"]
    total = sum(counts.values())
    print(f"RESULT {len(MUTANTS)} mutants, {killed} of {total} predicted runs KILLED: {counts}")
    return 0 if killed == total else 1


def report(log):
    """The Markdown tables of docs/MUTATIONS.md from the output of a run."""
    rows = {}
    for line in read(log).splitlines():
        if line.startswith("RUN "):
            label, oracle, verdict, reason = line[4:].split(" | ", 3)
            rows.setdefault(label, []).append((oracle, verdict, reason))
    print("| Mutant | What is wrong | Test | Verdict | Where |\n|---|---|---|---|---|")
    for mutant, what, _, _ in MUTANTS:
        for oracle, verdict, reason in rows.get(mutant, [("-", "NOT RUN", "-")]):
            where = reason.removeprefix("assertion at ").removeprefix(f"{TESTS}/")
            print(f"| {mutant} | {what} | `{oracle}` | {verdict} | {where} |")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--report"]:
        report(sys.argv[2])
    else:
        sys.exit(main())
