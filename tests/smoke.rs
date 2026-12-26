#[test]
fn version_line_names_the_program() {
    let line = openscrap::version_line();
    assert!(line.starts_with("openscrap "));
    assert!(line.ends_with(env!("CARGO_PKG_VERSION")));
}

#[test]
fn the_version_option_prints_the_version_line() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_openscrap"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), openscrap::version_line());
}
