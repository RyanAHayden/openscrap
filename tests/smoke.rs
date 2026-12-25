#[test]
fn version_line_names_the_program() {
    let line = openscrap::version_line();
    assert!(line.starts_with("openscrap "));
    assert!(line.ends_with(env!("CARGO_PKG_VERSION")));
}
