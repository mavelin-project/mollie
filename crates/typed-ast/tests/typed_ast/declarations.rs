use mollie_typing::{TypeError, TypeErrorValue};

use crate::{assert_no_errors, check, single_error};

#[test]
fn struct_construction_and_field_access() {
    let errors = check(
        "struct Point { x: f32, y: f32 }
let p = Point { x: 1.0, y: 2.0 };
let x: f32 = p.x;",
    );

    assert_no_errors(errors);
}

#[test]
fn struct_type_mismatch() {
    let error = single_error(check(
        "struct Point { x: f32, y: f32 }
struct Vector { x: f32, y: f32 }
let p: Point = Vector { x: 1.0, y: 2.0 };",
    ));

    assert!(matches!(error, TypeError::Unexpected { .. }));
}

#[test]
fn missing_field() {
    let error = single_error(check(
        "struct Point { x: f32, y: f32 }
let p = Point { x: 1.0 };",
    ));

    assert!(matches!(error, TypeError::MissingField { ref name, .. } if name == "y"));
}

#[test]
fn unknown_field() {
    let error = single_error(check(
        "struct Point { x: f32 }
let p = Point { x: 1.0, z: 2.0 };",
    ));

    assert!(matches!(error, TypeError::NoField { ref name, .. } if name == "z"));
}

#[test]
fn omitted_default_field() {
    let errors = check(
        "struct Config { size: f32 = 10.0, name: string }
let config = Config { name: \"main\" };",
    );

    assert_no_errors(errors);
}

#[test]
fn single_default_type_error() {
    let error = single_error(check("struct Config { size: f32 = 1 }"));

    assert!(matches!(error, TypeError::Unexpected { .. }));
}

#[test]
fn generic_forward_default() {
    let errors = check(
        "struct Slot<T> { item: Option<T> = Option::None }
enum Option<T> { Some { value: T }, None }
let slot: Slot<i32> = Slot {};",
    );

    assert_no_errors(errors);
}

#[test]
fn variant_construction() {
    let errors = check(
        "enum Shape { Circle { radius: f32 }, Empty }
let circle = Shape::Circle { radius: 1.0 };
let empty = Shape::Empty;",
    );

    assert_no_errors(errors);
}

#[test]
fn missing_variant_field() {
    let error = single_error(check(
        "enum Shape { Circle { radius: f32 }, Empty }
let circle = Shape::Circle;",
    ));

    assert!(matches!(error, TypeError::MissingField { ref name, .. } if name == "radius"));
}

#[test]
fn duplicate_declaration() {
    let error = single_error(check(
        "struct Point {}
struct Point {}",
    ));

    assert!(matches!(error, TypeError::AlreadyExists { ref name, .. } if name == "Point"));
}

#[test]
fn forward_type_reference() {
    let errors = check(
        "struct Line { start: Point, end: Point }
struct Point { x: f32, y: f32 }
let line = Line { start: Point { x: 0.0, y: 0.0 }, end: Point { x: 1.0, y: 1.0 } };",
    );

    assert_no_errors(errors);
}

#[test]
fn recursive_struct() {
    let errors = check(
        "struct Node { next: Node }
func visit(node: Node) {}",
    );

    assert_no_errors(errors);
}

#[test]
fn type_as_value() {
    let error = single_error(check(
        "struct Point {}
let p = Point;",
    ));

    assert!(matches!(error, TypeError::Unexpected {
        expected: TypeErrorValue::Value,
        found: TypeErrorValue::Adt(..)
    }));
}

#[test]
fn field_method_name_collision() {
    // `value.name` is the field, `value.name()` calls the method.
    assert_no_errors(check(
        "struct Counter { count: i32 }
impl Counter {
    func count(self) -> bool { self.count > 0 }
}
let counter = Counter { count: 1 };
let field: i32 = counter.count;
let method: bool = counter.count();",
    ));
}

#[test]
fn function_field_call() {
    assert_no_errors(check(
        "struct Button { on_click: func(i32) -> i32 }
let button = Button { on_click: |x| { x * 2 } };
let result: i32 = button.on_click(2);",
    ));
}

#[test]
fn non_callable_field() {
    let errors = check(
        "struct Point { x: i32 }
let point = Point { x: 1 };
point.x();",
    );

    assert!(!errors.0.is_empty());
}

#[test]
fn property_accessors() {
    assert_no_errors(check(
        "struct Box { width: f32 }
impl Box {
    get func area(self) -> f32 { self.width * self.width }
    get func size(self) -> f32 { self.width }
    set func size(self, value: f32) { self.width = value; }
}

let b = Box { width: 2.0 };

b.size = b.area;

let area: f32 = b.area;",
    ));

    let error = single_error(check(
        "struct Box { width: f32 }
impl Box { get func area(self) -> f32 { self.width } }

let b = Box { width: 2.0 };

b.area = 4.0;",
    ));

    assert!(matches!(&error, TypeError::InvalidProperty { message } if message.contains("no setter")), "{error:?}");

    // A getter takes only `self`, a setter `self` and the value.
    let error = single_error(check(
        "struct Box { width: f32 }
impl Box { get func area(self, scale: f32) -> f32 { self.width * scale } }",
    ));

    assert!(matches!(error, TypeError::InvalidProperty { .. }), "{error:?}");

    let error = single_error(check(
        "struct Box { width: f32 }
impl Box { set func area(self) {} }",
    ));

    assert!(matches!(error, TypeError::InvalidProperty { .. }), "{error:?}");

    // `+=` on a property needs a variable (it's read and written).
    let error = single_error(check(
        "struct Box { width: f32 }
impl Box {
    get func size(self) -> f32 { self.width }
    set func size(self, value: f32) { self.width = value; }
}

func make() -> Box { Box { width: 1.0 } }

make().size += 1.0;",
    ));

    assert!(matches!(error, TypeError::InvalidProperty { .. }), "{error:?}");
}

#[test]
fn properties_and_fields() {
    // A property named like a field could never be used (`value.name` is the
    // field).
    let error = single_error(check(
        "struct Box { width: f32 }
impl Box { get func width(self) -> f32 { 1.0 } }",
    ));

    assert!(matches!(&error, TypeError::InvalidProperty { message } if message.contains("field")), "{error:?}");

    // A setter of a value type changes its receiver, which must be mutable.
    let error = single_error(check(
        "value struct Size { w: f32 }
impl Size {
    get func width(self) -> f32 { self.w }
    set func width(mut self, value: f32) { self.w = value; }
}

let size = Size { w: 1.0 };

size.width = 2.0;",
    ));

    assert!(matches!(error, TypeError::AssignToImmutable { .. }), "{error:?}");
}
