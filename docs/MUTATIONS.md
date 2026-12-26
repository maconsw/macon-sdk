# Mutations

Deliberate mistakes in the SDK, and the tests that catch them. A test that stays green while the SDK is wrong proves
nothing, so each mistake names the tests that must fail, before the run. Some tests start a process of their own; the
mutants T1 to T5 are mistakes in the helper that watches it.

The kit is [`tools/mutations/run.py`](../tools/mutations/run.py); its documentation defines the verdicts. KILLED means
that the named test failed at one of its own assertions. A mutant that does not compile, or a panic anywhere else, does
not count. When a patch does not match the source any more, every run that the mutant predicts counts as failed. The kit
runs on Linux, in a copy of the repository without `.git`:

```sh
python3 tools/mutations/run.py > mutations.log; rc=$?; cat mutations.log; exit $rc
```

CI runs only the tests of the kit, not the mutants. Run it again after a change of the constructors, of `ElementExt`, of `src/app/`, of the examples or
of their tests, and replace the table with the output of `python3 tools/mutations/run.py --report mutations.log`.

## Results

123 mutants, 230 of 230 predicted runs KILLED, against macon-ui `9d0f699`. The last column is the assertion that failed,
under `crates/macon/tests/` unless the path starts with `crates/`. A test that starts with `lib::` is a unit test of the
library.

**The table is out of date.** The pin of macon-ui, `src/app/` and its tests changed since that run, so the verdicts are not
confirmed for the current sources, and the line numbers may be wrong. Run the kit again before 0.1.0-beta.1.

| Mutant | What is wrong | Test | Verdict | Where |
|---|---|---|---|---|
| C1 | `column` builds a row | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C1 | `column` builds a row | `equivalence::constructors::empty_constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C1 | `column` builds a row | `equivalence::arguments::no_children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C1 | `column` builds a row | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C2 | `column` adds a gap | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C2 | `column` adds a gap | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C3 | `row` reverses its children | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C3 | `row` reverses its children | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C3 | `row` reverses its children | `equivalence::arguments::nested_arrays_match_upstream` | KILLED | equivalence/support.rs:159 |
| C3 | `row` reverses its children | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C4 | `stack` builds a panel | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C4 | `stack` builds a panel | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C5 | `panel` loses its default padding | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C5 | `panel` loses its default padding | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C6 | `label` sets a text role | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C6 | `label` sets a text role | `equivalence::arguments::text_in_any_form_matches_upstream` | KILLED | equivalence/support.rs:155 |
| C6 | `label` sets a text role | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C7 | `button` is disabled | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:159 |
| C7 | `button` is disabled | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:159 |
| C8 | `input` changes the value | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:159 |
| C8 | `input` changes the value | `equivalence::constructors::interactive_constructors_deliver_the_same_messages` | KILLED | equivalence/support.rs:159 |
| C9 | `input` changes the text of its message | `equivalence::constructors::interactive_constructors_deliver_the_same_messages` | KILLED | equivalence/constructors.rs:211 |
| C10 | `textarea` is one row lower | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C10 | `textarea` is one row lower | `equivalence::constructors::empty_constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C11 | a constructor without an equivalence case | `equivalence::constructors::every_constructor_has_a_case` | KILLED | equivalence/constructors.rs:106 |
| C12 | `column` exchanges its first two children | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C12 | `column` exchanges its first two children | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C12 | `column` exchanges its first two children | `equivalence::arguments::nested_arrays_match_upstream` | KILLED | equivalence/support.rs:155 |
| C12 | `column` exchanges its first two children | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C13 | `stack` reverses its children | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C13 | `stack` reverses its children | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C13 | `stack` reverses its children | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C14 | `row` drops its first child | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C14 | `row` drops its first child | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C14 | `row` drops its first child | `equivalence::arguments::one_child_in_any_form_matches_upstream` | KILLED | equivalence/support.rs:155 |
| C14 | `row` drops its first child | `equivalence::arguments::nested_arrays_match_upstream` | KILLED | equivalence/support.rs:155 |
| C14 | `row` drops its first child | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C15 | `panel` drops its last child | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C15 | `panel` drops its last child | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| C15 | `panel` drops its last child | `equivalence::arguments::one_child_in_any_form_matches_upstream` | KILLED | equivalence/support.rs:155 |
| C15 | `panel` drops its last child | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| C16 | `column` takes the lower size hint of an iterator for its length | `equivalence::arguments::children_in_any_form_match_upstream` | KILLED | equivalence/support.rs:155 |
| S1 | `screen` puts the key on the outer element | `screen::screen_keeps_the_focus_and_the_scroll_position_apart` | KILLED | screen.rs:122 |
| S1 | `screen` puts the key on the outer element | `screen::screen_keeps_the_caret_apart` | KILLED | screen.rs:165 |
| S1 | `screen` puts the key on the outer element | `screen::the_path_to_a_widget_goes_through_the_key_of_its_screen` | KILLED | screen.rs:187 |
| S1 | `screen` puts the key on the outer element | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:155 |
| S2 | `screen` does not fill the content | `screen::the_content_has_the_rectangles_that_it_has_without_screen` | KILLED | screen.rs:258 |
| S2 | `screen` does not fill the content | `screen::the_limits_of_the_content_still_count` | KILLED | screen.rs:280 |
| S2 | `screen` does not fill the content | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:155 |
| S3 | `screen` does not fill its container | `screen::the_content_has_the_rectangles_that_it_has_without_screen` | KILLED | screen.rs:265 |
| S3 | `screen` does not fill its container | `screen::the_limits_of_the_content_still_count` | KILLED | screen.rs:283 |
| S3 | `screen` does not fill its container | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:178 |
| S4 | `screen` ignores the key | `screen::screen_keeps_the_focus_and_the_scroll_position_apart` | KILLED | screen.rs:122 |
| S4 | `screen` ignores the key | `screen::screen_keeps_the_caret_apart` | KILLED | screen.rs:165 |
| S4 | `screen` ignores the key | `screen::the_path_to_a_widget_goes_through_the_key_of_its_screen` | KILLED | screen.rs:187 |
| S4 | `screen` ignores the key | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:155 |
| S5 | `screen` puts the key on the content and adds no element | `screen::screen_keeps_the_focus_and_the_scroll_position_apart` | KILLED | screen.rs:122 |
| S5 | `screen` puts the key on the content and adds no element | `screen::screen_keeps_the_caret_apart` | KILLED | screen.rs:165 |
| S5 | `screen` puts the key on the content and adds no element | `screen::the_path_to_a_widget_goes_through_the_key_of_its_screen` | KILLED | screen.rs:187 |
| S5 | `screen` puts the key on the content and adds no element | `screen::the_content_has_the_rectangles_that_it_has_without_screen` | KILLED | screen.rs:258 |
| S5 | `screen` puts the key on the content and adds no element | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:155 |
| S6 | `screen` keeps the own key of the content | `equivalence::constructors::screen_matches_upstream` | KILLED | equivalence/support.rs:155 |
| F1 | `size` exchanges width and height | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F1 | `size` exchanges width and height | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F2 | `size` sets a minimum instead of the height | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F2 | `size` sets a minimum instead of the height | `equivalence::builders::methods_for_different_properties_commute` | KILLED | equivalence/support.rs:155 |
| F2 | `size` sets a minimum instead of the height | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F3 | `fill_width` sets the height | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F3 | `fill_width` sets the height | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F4 | `fill_height` has another weight | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F4 | `fill_height` has another weight | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:178 |
| F5 | `padding_xy` exchanges x and y | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F5 | `padding_xy` exchanges x and y | `equivalence::builders::methods_for_different_properties_commute` | KILLED | equivalence/support.rs:155 |
| F5 | `padding_xy` exchanges x and y | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F6 | `padding_xy(0, 0)` keeps the default padding | `equivalence::builders::zero_padding_xy_replaces_the_default_padding` | KILLED | equivalence/support.rs:155 |
| F7 | `align_center` aligns to the end | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F7 | `align_center` aligns to the end | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F8 | `align_center` works on the other axis | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F8 | `align_center` works on the other axis | `equivalence::builders::methods_for_different_properties_commute` | KILLED | equivalence/support.rs:155 |
| F9 | `justify_center` also aligns | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F9 | `justify_center` also aligns | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F10 | `justify_between` centres | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:155 |
| F10 | `justify_between` centres | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F11 | `headline` sets the title role | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F11 | `headline` sets the title role | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F12 | `title` sets the headline role | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F12 | `title` sets the headline role | `equivalence::builders::methods_for_different_properties_commute` | KILLED | equivalence/support.rs:178 |
| F13 | `body` does nothing | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F13 | `body` does nothing | `equivalence::builders::methods_show_exactly_where_the_documentation_says` | KILLED | equivalence/builders.rs:230 |
| F13 | `body` does nothing | `equivalence::builders::the_last_call_for_a_property_wins` | KILLED | equivalence/support.rs:178 |
| F13 | `body` does nothing | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F14 | `caption` sets the body role | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F14 | `caption` sets the body role | `equivalence::builders::methods_show_exactly_where_the_documentation_says` | KILLED | equivalence/builders.rs:230 |
| F15 | `mono` sets the caption role | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F15 | `mono` sets the caption role | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:155 |
| F16 | `primary` sets the danger tone | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F16 | `primary` sets the danger tone | `equivalence::random::random_trees_match_upstream` | KILLED | equivalence/support.rs:159 |
| F17 | `secondary` does nothing | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F17 | `secondary` does nothing | `equivalence::builders::methods_show_exactly_where_the_documentation_says` | KILLED | equivalence/builders.rs:230 |
| F17 | `secondary` does nothing | `equivalence::builders::the_last_call_for_a_property_wins` | KILLED | equivalence/support.rs:178 |
| F18 | `danger` sets the primary tone | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F18 | `danger` sets the primary tone | `equivalence::builders::methods_for_different_properties_commute` | KILLED | equivalence/support.rs:178 |
| F19 | `ghost` sets the secondary tone | `equivalence::builders::methods_match_upstream` | KILLED | equivalence/support.rs:178 |
| F19 | `ghost` sets the secondary tone | `equivalence::builders::methods_show_exactly_where_the_documentation_says` | KILLED | equivalence/builders.rs:230 |
| F20 | a method without an equivalence case | `equivalence::builders::every_method_has_a_case` | KILLED | equivalence/builders.rs:199 |
| P1 | the prelude exports a name nobody reviewed | `prelude::every_prelude_name_is_the_item_it_stands_for` | KILLED | prelude.rs:134 |
| P2 | a group of the prelude has no reason | `prelude::every_group_of_the_prelude_states_its_reason` | KILLED | prelude.rs:45 |
| E1 | the increment button of the counter counts down | `examples::the_counter_counts` | KILLED | examples.rs:57 |
| E2 | the form does not notice a changed name | `examples::the_form_takes_text_and_saves` | KILLED | examples.rs:74 |
| E2 | the form does not notice a changed name | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:102 |
| E2 | the form does not notice a changed name | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1674 |
| E2 | the form does not notice a changed name | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E3 | the form closes although it has changes | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:106 |
| E3 | the form closes although it has changes | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1681 |
| E3 | the form closes although it has changes | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E4 | the form does not close when its changes are discarded | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:130 |
| E5 | saving leaves the question of the form open | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:121 |
| E5 | saving leaves the question of the form open | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1684 |
| E5 | saving leaves the question of the form open | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E6 | the form has no Ctrl+S | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1676 |
| E6 | the form has no Ctrl+S | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E7 | the form gets no message when the window closes | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1681 |
| E7 | the form gets no message when the window closes | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E8 | the title of the form shows no changes | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1674 |
| E9 | the screens example does without `screen` | `examples::the_screens_are_reached_and_keep_their_focus_apart` | KILLED | examples.rs:147 |
| E10 | the shortcut of the settings shows the home screen | `lib::app::tests::the_screens_example_has_a_shortcut_for_each_screen_and_for_the_theme` | KILLED | crates/macon/src/app/tests.rs:1696 |
| E10 | the shortcut of the settings shows the home screen | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2132 |
| E11 | the screens example ignores its theme | `examples::the_screens_change_their_theme` | KILLED | examples.rs:188 |
| E11 | the screens example ignores its theme | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2132 |
| E12 | the form does not notice a change of a name that it has saved | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:125 |
| E12 | the form does not notice a change of a name that it has saved | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1681 |
| E13 | the form ignores the text of the name | `examples::the_form_takes_text_and_saves` | KILLED | examples.rs:73 |
| E13 | the form ignores the text of the name | `examples::the_form_asks_before_it_drops_changes` | KILLED | examples.rs:102 |
| E13 | the form ignores the text of the name | `lib::app::tests::the_form_example_saves_with_ctrl_s_and_asks_when_the_window_closes` | KILLED | crates/macon/src/app/tests.rs:1674 |
| E13 | the form ignores the text of the name | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2122 |
| E14 | the screens example has no shortcuts | `lib::app::tests::the_screens_example_has_a_shortcut_for_each_screen_and_for_the_theme` | KILLED | crates/macon/src/app/tests.rs:1696 |
| E14 | the screens example has no shortcuts | `lib::app::tests::the_examples_run_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2132 |
| A1 | the shell does not forward `theme` | `lib::app::tests::every_method_of_ui_is_forwarded` | KILLED | crates/macon/src/app/tests.rs:377 |
| A2 | the shell does not forward `on_key` | `lib::app::tests::every_method_of_ui_is_forwarded` | KILLED | crates/macon/src/app/tests.rs:387 |
| A2 | the shell does not forward `on_key` | `lib::app::tests::the_application_sees_a_key_before_the_shortcuts` | KILLED | crates/macon/src/app/tests.rs:844 |
| A3 | the shell does not forward `on_message` | `lib::app::tests::every_method_of_ui_is_forwarded` | KILLED | crates/macon/src/app/tests.rs:398 |
| A4 | the shell does not forward `on_platform_event` | `lib::app::tests::every_method_of_ui_is_forwarded` | KILLED | crates/macon/src/app/tests.rs:375 |
| A4 | the shell does not forward `on_platform_event` | `lib::app::tests::a_close_request_that_the_application_handled_sends_no_message` | KILLED | crates/macon/src/app/tests.rs:1063 |
| A5 | the shell puts the view into another element | `lib::app::tests::a_plain_application_behaves_like_the_ui_alone` | KILLED | crates/macon/src/app/tests.rs:521 |
| A6 | the runner asks for a rebuild after every event | `lib::app::tests::a_plain_application_behaves_like_the_ui_alone` | KILLED | crates/macon/src/app/tests.rs:521 |
| A6 | the runner asks for a rebuild after every event | `lib::app::tests::the_title_is_computed_once_per_rebuild` | KILLED | crates/macon/src/app/tests.rs:616 |
| A7 | a view error is reported at every event | `lib::app::tests::a_rejected_view_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1147 |
| A7 | a view error is reported at every event | `lib::app::tests::an_invalid_window_size_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1180 |
| A7 | a view error is reported at every event | `lib::app::tests::a_focus_loop_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1273 |
| A7 | a view error is reported at every event | `lib::app::tests::failures_go_to_standard_error_by_default` | KILLED | crates/macon/src/app/tests.rs:1623 |
| A8 | a view error is never reported | `lib::app::tests::a_rejected_view_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1135 |
| A8 | a view error is never reported | `lib::app::tests::a_failure_after_a_good_frame_is_reported_again` | KILLED | crates/macon/src/app/tests.rs:1159 |
| A8 | a view error is never reported | `lib::app::tests::a_different_failure_is_reported_without_a_good_frame_between` | KILLED | crates/macon/src/app/tests.rs:1171 |
| A8 | a view error is never reported | `lib::app::tests::an_invalid_window_size_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1180 |
| A8 | a view error is never reported | `lib::app::tests::failures_go_to_standard_error_by_default` | KILLED | crates/macon/src/app/tests.rs:1623 |
| A9 | a view error after a good frame is not reported again | `lib::app::tests::a_failure_after_a_good_frame_is_reported_again` | KILLED | crates/macon/src/app/tests.rs:1159 |
| A9 | a view error after a good frame is not reported again | `lib::app::tests::failures_go_to_standard_error_by_default` | KILLED | crates/macon/src/app/tests.rs:1623 |
| A10 | only the first view error is reported until a good frame | `lib::app::tests::a_different_failure_is_reported_without_a_good_frame_between` | KILLED | crates/macon/src/app/tests.rs:1171 |
| A11 | view errors are compared with `==` alone | `lib::app::tests::an_invalid_window_size_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1180 |
| A12 | a focus loop is not reported | `lib::app::tests::a_focus_loop_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1273 |
| A13 | a GPU error is reported at every frame | `lib::app::tests::a_gpu_error_is_reported_once_and_the_application_keeps_running` | KILLED | crates/macon/src/app/tests.rs:1302 |
| A14 | a GPU error after a good frame is not reported again | `lib::app::tests::a_gpu_error_is_reported_once_and_the_application_keeps_running` | KILLED | crates/macon/src/app/tests.rs:1307 |
| A15 | a GPU error ends the application | `lib::app::tests::a_gpu_error_is_reported_once_and_the_application_keeps_running` | KILLED | crates/macon/src/app/tests.rs:1303 |
| A16 | `on_error` does not replace the default report | `lib::app::tests::a_rejected_view_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1135 |
| A16 | `on_error` does not replace the default report | `lib::app::tests::a_gpu_error_is_reported_once_and_the_application_keeps_running` | KILLED | crates/macon/src/app/tests.rs:1299 |
| A17 | the default report panics when standard error cannot be written | `lib::app::tests::a_standard_error_that_cannot_be_written_is_ignored` | KILLED | crates/macon/src/app/tests.rs:1660 |
| A18 | the title is set when it did not change | `lib::app::tests::an_unchanged_title_is_not_set_again` | KILLED | crates/macon/src/app/tests.rs:592 |
| A19 | the title is set only once | `lib::app::tests::the_title_follows_the_state` | KILLED | crates/macon/src/app/tests.rs:579 |
| A19 | the title is set only once | `lib::app::tests::the_title_is_computed_once_per_rebuild` | KILLED | crates/macon/src/app/tests.rs:610 |
| A20 | the title is computed at every event | `lib::app::tests::the_title_is_computed_once_per_rebuild` | KILLED | crates/macon/src/app/tests.rs:610 |
| A21 | `size` exchanges width and height | `lib::app::tests::size_sets_the_size_of_the_window` | KILLED | crates/macon/src/app/tests.rs:304 |
| A22 | a frame that has to be drawn again ends a GPU error | `lib::app::tests::only_a_good_frame_ends_a_gpu_error` | KILLED | crates/macon/src/app/tests.rs:1361 |
| A23 | a hidden frame ends a GPU error | `lib::app::tests::only_a_good_frame_ends_a_gpu_error` | KILLED | crates/macon/src/app/tests.rs:1361 |
| A24 | a frame with parts missing ends a GPU error | `lib::app::tests::only_a_good_frame_ends_a_gpu_error` | KILLED | crates/macon/src/app/tests.rs:1361 |
| A25 | surface errors are compared with `==` alone | `lib::app::tests::an_unusable_surface_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1413 |
| A26 | only the first GPU error is reported until a good frame | `lib::app::tests::an_unusable_surface_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1422 |
| A27 | the shell calls `theme` and answers with a theme of macon-ui | `lib::app::tests::every_method_of_ui_is_forwarded` | KILLED | crates/macon/src/app/tests.rs:401 |
| A28 | the default report does not escape a line feed | `lib::app::tests::a_default_report_is_one_line` | KILLED | crates/macon/src/app/tests.rs:1644 |
| A29 | the default report does not escape a carriage return | `lib::app::tests::a_default_report_is_one_line` | KILLED | crates/macon/src/app/tests.rs:1644 |
| A30 | the shortcuts are asked before the `on_key` of the application | `lib::app::tests::the_application_sees_a_key_before_the_shortcuts` | KILLED | crates/macon/src/app/tests.rs:844 |
| A31 | a shortcut that is held down repeats | `lib::app::tests::a_held_shortcut_fires_once` | KILLED | crates/macon/src/app/tests.rs:829 |
| A32 | a shortcut of one plain character is accepted | `lib::app::tests::a_shortcut_of_one_plain_character_is_an_error` | KILLED | crates/macon/src/app/tests.rs:918 |
| A32 | a shortcut of one plain character is accepted | `lib::app::tests::run_returns_the_first_mistake_in_a_shortcut` | KILLED | crates/macon/src/app/tests.rs:944 |
| A33 | a shortcut of Shift and a character is accepted | `lib::app::tests::a_shortcut_of_one_plain_character_is_an_error` | KILLED | crates/macon/src/app/tests.rs:918 |
| A34 | a function key alone is rejected like a character | `lib::app::tests::a_shortcut_of_one_plain_character_is_an_error` | KILLED | crates/macon/src/app/tests.rs:931 |
| A35 | a chord that is bound already is ignored | `lib::app::tests::a_chord_that_is_bound_twice_is_an_error` | KILLED | crates/macon/src/app/tests.rs:904 |
| A36 | a mistake in a shortcut is dropped with all the shortcuts | `lib::app::tests::a_chord_that_cannot_be_read_is_an_error` | KILLED | crates/macon/src/app/tests.rs:883 |
| A36 | a mistake in a shortcut is dropped with all the shortcuts | `lib::app::tests::a_chord_that_is_bound_twice_is_an_error` | KILLED | crates/macon/src/app/tests.rs:904 |
| A36 | a mistake in a shortcut is dropped with all the shortcuts | `lib::app::tests::a_shortcut_of_one_plain_character_is_an_error` | KILLED | crates/macon/src/app/tests.rs:918 |
| A37 | `run` returns the last mistake in a shortcut | `lib::app::tests::run_returns_the_first_mistake_in_a_shortcut` | KILLED | crates/macon/src/app/tests.rs:944 |
| A38 | the key of a shortcut also goes to the widget with the focus | `lib::app::tests::a_shortcut_works_in_a_text_field_and_types_nothing` | KILLED | crates/macon/src/app/tests.rs:787 |
| A38 | the key of a shortcut also goes to the widget with the focus | `lib::app::tests::a_character_typed_with_alt_gr_is_no_shortcut_unless_it_is_bound` | KILLED | crates/macon/src/app/tests.rs:813 |
| A38 | the key of a shortcut also goes to the widget with the focus | `lib::app::tests::shortcuts_fire_while_a_modal_is_open_and_can_take_its_escape` | KILLED | crates/macon/src/app/tests.rs:861 |
| A39 | the message of a shortcut goes to `update` alone | `lib::app::tests::the_message_of_a_shortcut_can_use_the_context` | KILLED | crates/macon/src/app/tests.rs:869 |
| A40 | a shortcut depends on upper and lower case | `lib::app::tests::a_shortcut_sends_its_message_for_its_chord_alone` | KILLED | crates/macon/src/app/tests.rs:761 |
| A41 | upper and lower case are the same only in ASCII | `lib::app::tests::a_shortcut_with_a_letter_of_another_script_works` | KILLED | crates/macon/src/app/tests.rs:773 |
| A42 | a key that is no shortcut asks for a frame | `lib::app::tests::a_plain_application_behaves_like_the_ui_alone` | KILLED | crates/macon/src/app/tests.rs:521 |
| A42 | a key that is no shortcut asks for a frame | `lib::app::tests::shortcuts_that_are_not_pressed_change_nothing` | KILLED | crates/macon/src/app/tests.rs:521 |
| A43 | the start message is sent at each resize | `lib::app::tests::the_start_message_is_sent_once_and_before_the_first_view` | KILLED | crates/macon/src/app/tests.rs:963 |
| A44 | the start message is sent after the first view | `lib::app::tests::the_start_message_is_sent_once_and_before_the_first_view` | KILLED | crates/macon/src/app/tests.rs:952 |
| A44 | the start message is sent after the first view | `lib::app::tests::the_start_message_can_end_the_application` | KILLED | crates/macon/src/app/tests.rs:1027 |
| A45 | the start message is not sent when the application handles the event | `lib::app::tests::the_start_message_is_sent_when_the_application_handles_the_event` | KILLED | crates/macon/src/app/tests.rs:982 |
| A46 | the start message goes to `update` alone | `lib::app::tests::the_start_message_can_give_the_focus` | KILLED | crates/macon/src/app/tests.rs:971 |
| A46 | the start message goes to `update` alone | `lib::app::tests::the_start_message_can_end_the_application` | KILLED | crates/macon/src/app/tests.rs:1026 |
| A47 | the window closes although the close message was sent | `lib::app::tests::the_close_message_is_sent_instead_of_closing_the_window` | KILLED | crates/macon/src/app/tests.rs:1038 |
| A48 | the close message is sent although the application handled the event | `lib::app::tests::a_close_request_that_the_application_handled_sends_no_message` | KILLED | crates/macon/src/app/tests.rs:1063 |
| A49 | the close message asks for no frame | `lib::app::tests::the_close_message_is_sent_instead_of_closing_the_window` | KILLED | crates/macon/src/app/tests.rs:1039 |
| A50 | the close message is sent once, and then the window closes | `lib::app::tests::the_close_message_is_sent_instead_of_closing_the_window` | KILLED | crates/macon/src/app/tests.rs:1044 |
| A51 | the window stays open, but no close message is sent | `lib::app::tests::the_close_message_is_sent_instead_of_closing_the_window` | KILLED | crates/macon/src/app/tests.rs:1039 |
| A51 | the window stays open, but no close message is sent | `lib::app::tests::the_close_message_can_end_the_application` | KILLED | crates/macon/src/app/tests.rs:1054 |
| A52 | the start message is sent before the application sees the event | `lib::app::tests::the_application_sees_the_first_size_before_the_start_message` | KILLED | crates/macon/src/app/tests.rs:1018 |
| A53 | the close message is copied at every event | `lib::app::tests::a_message_is_copied_only_when_it_is_sent_and_can_come_again` | KILLED | crates/macon/src/app/tests.rs:1111 |
| A54 | the runner drops the answers of the clipboard | `lib::app::tests::the_form_example_copies_cuts_and_pastes_through_the_facade` | KILLED | crates/macon/src/app/tests.rs:1730 |
| A54 | the runner drops the answers of the clipboard | `lib::app::tests::a_cut_in_the_form_example_deletes_only_what_the_clipboard_took` | KILLED | crates/macon/src/app/tests.rs:1773 |
| A54 | the runner drops the answers of the clipboard | `lib::app::tests::text_pasted_into_the_form_example_is_what_typing_it_gives` | KILLED | crates/macon/src/app/tests.rs:1797 |
| A54 | the runner drops the answers of the clipboard | `lib::app::tests::application_code_uses_the_clipboard_through_the_context` | KILLED | crates/macon/src/app/tests.rs:1877 |
| A54 | the runner drops the answers of the clipboard | `lib::app::tests::the_form_example_copies_cuts_and_pastes_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2177 |
| A55 | the shell takes every key with Ctrl, so text fields get no copy, cut or paste | `lib::app::tests::the_form_example_copies_cuts_and_pastes_through_the_facade` | KILLED | crates/macon/src/app/tests.rs:1722 |
| A55 | the shell takes every key with Ctrl, so text fields get no copy, cut or paste | `lib::app::tests::text_pasted_into_the_form_example_is_what_typing_it_gives` | KILLED | crates/macon/src/app/tests.rs:1797 |
| A55 | the shell takes every key with Ctrl, so text fields get no copy, cut or paste | `lib::app::tests::the_form_example_copies_cuts_and_pastes_on_the_event_loop_of_the_engine` | KILLED | crates/macon/src/app/tests.rs:2177 |
| A56 | exhausted resources are not reported | `lib::app::tests::a_frame_with_exhausted_resources_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1321 |
| A57 | exhausted resources are reported at every frame | `lib::app::tests::a_frame_with_exhausted_resources_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1330 |
| A58 | exhausted resources after a good frame are not reported again | `lib::app::tests::a_frame_with_exhausted_resources_is_reported_once` | KILLED | crates/macon/src/app/tests.rs:1335 |
| A59 | giving up on the GPU is not reported | `lib::app::tests::giving_up_on_the_gpu_is_reported_apart_from_the_loss` | KILLED | crates/macon/src/app/tests.rs:1377 |
| A60 | giving up on the GPU is reported like any other GPU error | `lib::app::tests::giving_up_on_the_gpu_is_reported_apart_from_the_loss` | KILLED | crates/macon/src/app/tests.rs:1378 |
| T1 | a child process that ran no test counts as a success | `lib::app::tests::a_child_that_does_not_finish_its_work_is_an_error` | KILLED | crates/macon/src/app/tests.rs:1568 |
| T2 | a child process may run for ever | `lib::app::tests::a_child_that_does_not_finish_its_work_is_an_error` | KILLED | crates/macon/src/app/tests.rs:1561 |
| T3 | a child process that is late is reported, but not stopped | `lib::app::tests::a_child_that_does_not_finish_its_work_is_an_error` | KILLED | crates/macon/src/app/tests.rs:1560 |
| T4 | a child process that ended is late when it is seen after the limit | `lib::app::tests::a_child_that_ended_is_in_time_however_late_it_is_seen` | KILLED | crates/macon/src/app/tests.rs:1584 |
| T5 | the output of a child process is not read while it runs | `lib::app::tests::a_child_that_fills_its_pipes_finishes` | KILLED | crates/macon/src/app/tests.rs:1603 |

## What the first run found

C10 survived `empty_constructors_match_upstream` at first. The test showed the element as the root of the window, and
the root always fills the window, so the height of an empty text area was invisible. The test now puts the element in a
column.
