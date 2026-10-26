use mollie_typing::TypeError;

use crate::{assert_no_errors, check, only_errors};

const COUNTER: &str = "struct Counter { current: i32, end: i32 }

impl Iterator<i32> for Counter {
    func next(self) -> Option<i32> {
        if self.current == self.end {
            Option::None
        } else {
            self.current += 1;

            Option::Some { value: self.current }
        }
    }
}

struct Range { start: i32, end: i32 }

impl Iterable<Counter> for Range {
    func iter(self) -> Counter {
        Counter { current: self.start, end: self.end }
    }
}
";

#[test]
fn for_loop_over_iterable() {
    assert_no_errors(check(&format!(
        "{COUNTER}
let mut total = 0;
let range = Range {{ start: 0, end: 3 }};

for item in range {{
    total += item;
}}"
    )));
}

#[test]
fn item_type() {
    assert_no_errors(check(&format!(
        "{COUNTER}
let range = Range {{ start: 0, end: 3 }};

for item in range {{
    let copy: i32 = item;
}}"
    )));
}

#[test]
fn item_type_mismatch() {
    only_errors(
        check(&format!(
            "{COUNTER}
let range = Range {{ start: 0, end: 3 }};

for item in range {{
    let copy: bool = item;
}}"
        )),
        |err| matches!(err, TypeError::Unexpected { .. }),
    );
}
