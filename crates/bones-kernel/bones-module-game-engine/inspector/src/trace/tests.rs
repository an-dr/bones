use serde_json::Value;

use super::{Trace, KEPT};

#[test]
fn the_oldest_events_make_room() {
    let mut trace = Trace::default();
    for n in 0..=KEPT {
        trace.record(1 + (n % 2) as u32, "tick", Value::Null);
    }
    assert_eq!(trace.of(0).as_array().unwrap().len(), KEPT);
    assert_eq!(trace.of(1).as_array().unwrap().len(), KEPT / 2);
}
