//! The counter example works: its buttons change the number on the screen.

use macon::prelude::Size;
use macon_ui::id::{Key, WidgetId};
use macon_ui::testing::{Harness, dump_display_list};

// A test cannot open the window that `main` opens, so `main` is unused here.
#[allow(dead_code)]
#[path = "../examples/counter.rs"]
mod counter;

#[test]
fn the_counter_counts() {
    let window = Size::new(480.0, 320.0);
    let mut ui = Harness::new(counter::Counter::default(), window);
    // The buttons are in a row without a key, after two labels.
    let buttons = WidgetId::root().positional_child(2);
    let steps = [
        ("increment", 1),
        ("increment", 2),
        ("decrement", 1),
        ("reset", 0),
        ("decrement", -1),
    ];
    for (button, count) in steps {
        ui.click(&buttons.keyed_child(Key::new(button)));
        assert_eq!(ui.app().count, count, "after {button}");
        let painted = dump_display_list(ui.render());
        let shown = format!("\"{count}\"");
        assert!(painted.contains(&shown), "{shown} is not in:\n{painted}");
    }
}
