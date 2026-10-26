use mollie_shared::Operator;
use mollie_typing::TypeError;

use crate::{assert_no_errors, check, only_errors, single_error};

#[test]
fn concatenation() {
    assert_no_errors(check(r#"let greeting: string = "hi, " + "ann";"#));
}

#[test]
fn compound_concatenation() {
    assert_no_errors(check(
        r#"let mut text = "a";
text += "b";"#,
    ));
}

#[test]
fn numeric_concatenation() {
    only_errors(check(r#"let text = "a" + 1;"#), |error| matches!(error, TypeError::Unexpected { .. }));
}

#[test]
fn string_subtraction() {
    let error = single_error(check(r#"let text = "a" - "b";"#));

    assert!(matches!(error, TypeError::InvalidOperator { operator: Operator::Sub, .. }), "{error:?}");
}

#[test]
fn template_type() {
    assert_no_errors(check(
        r#"let name = "ann";
let count = 3;
let text: string = "${name} has ${count} items, ${count > 1}";"#,
    ));
}

#[test]
fn expression_only_template() {
    assert_no_errors(check(r#"let text: string = "${1.5}";"#));
}

#[test]
fn struct_interpolation() {
    let error = single_error(check(
        r#"struct Point { x: i32 }
let point = Point { x: 1 };
let text = "${point}";"#,
    ));

    assert!(matches!(error, TypeError::NotFormattable { .. }), "{error:?}");
}

#[test]
fn malformed_interpolation() {
    let errors = check(r#"let text = "${1 +}";"#);

    assert!(!errors.0.is_empty());
}
