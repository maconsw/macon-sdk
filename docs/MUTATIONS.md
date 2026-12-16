# Mutations

Deliberate mistakes in the SDK, and the tests that catch them. A test that stays green while the SDK is wrong proves
nothing, so each mistake names the tests that must fail, before the run.

The kit is [`tools/mutations/run.py`](../tools/mutations/run.py); its documentation defines the verdicts. KILLED means
that the named test failed at one of its own assertions. A mutant that does not compile, or a panic anywhere else, does
not count. The kit runs on Linux, in a copy of the repository without `.git`:

```sh
python3 tools/mutations/run.py > mutations.log; rc=$?; cat mutations.log; exit $rc
```

CI does not run it. Run it again after a change of the constructors, of `ElementExt` or of `tests/equivalence/`, and
replace the table with the output of `python3 tools/mutations/run.py --report mutations.log`.

## Results

39 mutants, 88 of 88 predicted runs KILLED, against macon-ui `1124a11`. The last column is the assertion that failed,
under `crates/macon/tests/`.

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
| C9 | `input` changes the text of its message | `equivalence::constructors::interactive_constructors_deliver_the_same_messages` | KILLED | equivalence/constructors.rs:191 |
| C10 | `textarea` is one row lower | `equivalence::constructors::constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C10 | `textarea` is one row lower | `equivalence::constructors::empty_constructors_match_upstream` | KILLED | equivalence/support.rs:155 |
| C11 | a constructor without an equivalence case | `equivalence::constructors::every_constructor_has_a_case` | KILLED | equivalence/constructors.rs:104 |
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
| P1 | the prelude exports a name nobody reviewed | `prelude::every_prelude_name_is_the_item_it_stands_for` | KILLED | prelude.rs:122 |
| P2 | a group of the prelude has no reason | `prelude::every_group_of_the_prelude_states_its_reason` | KILLED | prelude.rs:44 |
| E1 | the increment button of the counter counts down | `examples::the_counter_counts` | KILLED | examples.rs:27 |

## What the first run found

C10 survived `empty_constructors_match_upstream` at first. The test showed the element as the root of the window, and
the root always fills the window, so the height of an empty text area was invisible. The test now puts the element in a
column.
