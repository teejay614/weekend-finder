//! Plan 1, Task 1 (Issue #2): which port the api binary listens on. AC-7, PRD-001 FR-1.
//! AC-7 itself is a manual check; these cover the rule behind it.

// AC-7: no PORT means 8080
#[test]
fn port_defaults_to_8080() {
    assert_eq!(api::listen_port(None), Ok(8080));
}

// AC-7: PORT=9000 moves it to 9000
#[test]
fn port_comes_from_port_env_var() {
    assert_eq!(api::listen_port(Some("9000")), Ok(9000));
}

// AC-7: a PORT that isn't a port number stops startup instead of quietly using 8080
#[test]
fn bad_port_is_an_error() {
    assert!(api::listen_port(Some("eighty")).is_err());
    assert!(api::listen_port(Some("70000")).is_err());
}
