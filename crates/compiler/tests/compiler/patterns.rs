use crate::run_i32;

const SHAPE: &str = "enum Shape {
    Circle { radius: i32 },
    Rect { width: i32, height: i32 },
    Empty,
}
";

#[test]
fn match_on_enum_variants() {
    assert_eq!(
        run_i32(&format!(
            "{SHAPE}
func area(shape: Shape) -> i32 {{
    match shape {{
        Circle {{ radius }} => radius * radius * 3,
        Shape::Rect {{ width, height }} => width * height,
        Empty => 0,
    }}
}}

area(Shape::Circle {{ radius: 2 }}) * 10000 + area(Shape::Rect {{ width: 3, height: 4 }}) * 10 + area(Shape::Empty)"
        )),
        12 * 10000 + 12 * 10
    );
}

#[test]
fn literals_and_wildcards() {
    assert_eq!(
        run_i32(
            "func name(n: i32) -> i32 {
    match n {
        1 => 10,
        3 => 30,
        _ => 0,
    }
}

name(1) + name(3) + name(5)"
        ),
        40
    );
}
