use super::*;

#[test]
fn indent_centers_narrower_content() {
    assert_eq!(centering_indent(500.0, 200.0), 150.0);
}

#[test]
fn indent_is_zero_when_content_fills_or_overflows() {
    assert_eq!(centering_indent(200.0, 200.0), 0.0);
    assert_eq!(centering_indent(200.0, 300.0), 0.0);
}
