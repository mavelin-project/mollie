use std::collections::HashMap;

use mollie_typed_ast::TypedASTContext;
use mollie_typing::{TyCtxt, TypeError, TypeRef};

use crate::{MemoryLoader, assert_no_errors, check, only_errors, single_error};

fn check_with_stub(stub: &str, source: &str) -> (Vec<TypeError>, TyCtxt) {
    let mut context = TypedASTContext::default();
    let void = context.tcx.types.core_types.void;

    context.load_host_stub(stub, &[]);
    context.process(MemoryLoader(HashMap::new()), source, Vec::<(String, TypeRef)>::new(), void);

    (
        context.diagnostics.errors.into_values().map(|diagnostic| *diagnostic.error).collect(),
        context.tcx,
    )
}

fn used_before_assigned(error: &TypeError) -> bool {
    matches!(error, TypeError::UsedBeforeAssigned { name } if name == "x")
}

#[test]
fn deferred_assignment() {
    assert_no_errors(check(
        "let x: i32;
x = 1;
let y = x + 1;",
    ));
}

#[test]
fn assignment_in_all_branches() {
    assert_no_errors(check(
        "func pick(first: bool) -> i32 {
    let x: i32;

    if first { x = 1; } else { x = 2; }

    x
}",
    ));
}

#[test]
fn diverging_branch() {
    assert_no_errors(check(
        "func pick(first: bool) -> i32 {
    let x: i32;

    if first { x = 1; } else { return 0; }

    x
}",
    ));
}

#[test]
fn read_before_assignment() {
    assert!(used_before_assigned(&single_error(check(
        "let x: i32;
let y = x + 1;
x = 1;",
    ))));
}

#[test]
fn partial_branch_assignment() {
    assert!(used_before_assigned(&single_error(check(
        "func pick(first: bool) -> i32 {
    let x: i32;

    if first { x = 1; }

    x
}",
    ))));
}

#[test]
fn compound_assignment_before_init() {
    assert!(used_before_assigned(&single_error(check(
        "let mut x: i32;
x += 1;",
    ))));
}

#[test]
fn possibly_empty_while() {
    assert!(used_before_assigned(&single_error(check(
        "let mut x: i32;
let mut i = 0;

while i < 3 {
    x = i;
    i += 1;
}

let y = x;",
    ))));
}

#[test]
fn loops_give_assignments_before_break() {
    assert_no_errors(check(
        "let mut x: i32;

loop {
    x = 1;
    break;
}

let y = x;",
    ));
}

#[test]
fn assignment_before_capture() {
    assert!(used_before_assigned(&single_error(check(
        "let x: i32;
let f = || { x + 1 };
x = 1;",
    ))));
    assert_no_errors(check(
        "let x: i32;
x = 1;
let f = || { x + 1 };",
    ));
}

#[test]
fn repeated_immutable_assignment() {
    let error = single_error(check(
        "let x: i32;
x = 1;
x = 2;",
    ));

    assert!(matches!(error, TypeError::AssignToImmutable { ref name } if name == "x"));

    let error = single_error(check(
        "let x: i32;
let mut i = 0;

while i < 3 {
    x = i;
    i += 1;
}",
    ));

    assert!(matches!(error, TypeError::AssignToImmutable { .. }));
}

#[test]
fn missing_type_and_value() {
    let error = single_error(check("let x;"));

    assert!(matches!(error, TypeError::MissingValue { ref name } if name == "x"));
}

#[test]
fn extern_in_program() {
    only_errors(check("extern let x: i32;"), |error| matches!(error, TypeError::ExternVariableOutsideStub));
}

#[test]
fn stubs_declare_variables_of_the_host() {
    assert_no_errors(check_with_stub(
        "extern struct Data { count: i32 }
extern let data: Data;
extern let mut total: i32;",
        "total = total + data.count;",
    ));
}

#[test]
fn immutable_host_variable() {
    let error = single_error(check_with_stub("extern let limit: i32;", "limit = 2;"));

    assert!(matches!(error, TypeError::AssignToImmutable { ref name } if name == "limit"));
}

#[test]
fn untyped_host_variable() {
    let error = single_error(check_with_stub("extern let data;", ""));

    assert!(matches!(error, TypeError::TypeExpected { ref name } if name == "data"));
}

#[test]
fn host_variable_initializer() {
    let error = single_error(check_with_stub("extern let data: i32 = 1;", ""));

    assert!(matches!(error, TypeError::ExternVariableValue));
}
