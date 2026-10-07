use crate::run_bool;

#[test]
fn string_escapes() {
    assert!(run_bool(r#""a\"b".len() == 3 && "tab\there".len() == 8 && "\${x}" == "$" + "{x}""#));
}

#[test]
fn interpolation() {
    assert!(run_bool(
        r#"let name = "ann";
let age = 30;
"${name} is ${age}" == "ann is 30""#
    ));
}

#[test]
fn nested_string_interpolation() {
    assert!(run_bool(
        r#"func greet(name: string) -> string { "hi, ${name}" }

"<${greet("bob")}>" == "<hi, bob>""#
    ));
}
