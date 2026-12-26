use super::Stack;
use crate::modules::game_engine::states::Change::{Entered, Exited};

#[test]
fn states_stack_up_and_pause_while_anywhere_in_it() {
    let mut stack = Stack::default();
    assert_eq!(stack.push("play", 0), [Entered("play".into())]);
    assert_eq!(stack.push("pause", 3), [Entered("pause".into())]);
    assert!(stack.push("pause", 3).is_empty(), "already on top");
    stack.push("settings", 4);
    assert_eq!(stack.pauses(), 7);
    assert!(stack.pop("pause").is_empty(), "not on top");
    assert_eq!(stack.pop(""), [Exited("settings".into())]);
    assert_eq!(stack.pop("pause"), [Exited("pause".into())]);
    assert_eq!(stack.pauses(), 0);
    assert_eq!(stack.top(), Some("play"));
}

#[test]
fn replace_swaps_the_top_and_reset_leaves_everything() {
    let mut stack = Stack::default();
    stack.push("start", 1);
    stack.push("levels", 0);
    assert_eq!(
        stack.replace("settings", 0),
        [Exited("levels".into()), Entered("settings".into())]
    );
    assert_eq!(
        stack.reset("play", 0),
        [
            Exited("settings".into()),
            Exited("start".into()),
            Entered("play".into())
        ]
    );
    assert_eq!(stack.names().collect::<Vec<_>>(), ["play"]);
}
