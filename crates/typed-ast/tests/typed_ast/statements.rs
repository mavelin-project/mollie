use mollie_typing::TypeError;

use crate::{assert_no_errors, check, single_error};

#[test]
fn mutable_binding() {
    let errors = check(
        "let mut counter = 1;
counter = 2;
counter += 3;",
    );

    assert_no_errors(errors);
}

#[test]
fn immutable_binding() {
    let error = single_error(check(
        "let counter = 1;
counter = 2;",
    ));

    assert!(matches!(error, TypeError::AssignToImmutable { ref name } if name == "counter"));
}

#[test]
fn immutable_compound_assignment() {
    let error = single_error(check(
        "let counter = 1;
counter += 2;",
    ));

    assert!(matches!(error, TypeError::AssignToImmutable { .. }));
}

#[test]
fn field_assignment() {
    let errors = check(
        "struct Point { x: i32 }
let point = Point { x: 1 };
point.x = 2;",
    );

    assert_no_errors(errors);
}

#[test]
fn mutable_shadow() {
    let errors = check(
        "let value = 1;
let mut value = 2;
value = 3;",
    );

    assert_no_errors(errors);
}

#[test]
fn literal_assignment() {
    let error = single_error(check("1 = 2;"));

    assert!(matches!(error, TypeError::NotAssignable));
}

#[test]
fn local_struct_declaration() {
    let error = single_error(check("func outer() { struct Inner {} }"));

    assert!(matches!(error, TypeError::LocalDeclaration));
}

#[test]
fn non_iterable() {
    let error = single_error(check("for item in 5 {}"));

    assert!(matches!(error, TypeError::NotIterable { .. }));
}

#[test]
fn parse_error() {
    let error = single_error(check("const = ;"));

    assert!(matches!(error, TypeError::Parse { .. }));
}

#[test]
fn non_boolean_condition() {
    let errors = check("if 1 {}");

    assert!(!errors.0.is_empty());
    assert!(errors.0.iter().all(|error| matches!(error, TypeError::Unexpected { .. })), "{errors:#?}");
}
