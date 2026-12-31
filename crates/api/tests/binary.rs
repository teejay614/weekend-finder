//! Plan 1, Task 1 (Issue #2): the api binary itself, started the way the customer runs it.
//! Covers how main.rs uses listen_port (AC-7, PRD-001 FR-1). Gaps 1 and 2 from QA's review of #5.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn get_health(port: u16) -> Option<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).ok()?;
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .ok()?;
    let mut response = String::new();
    stream.read_to_string(&mut response).ok()?;
    Some(response)
}

// QA gap 1: the binary answers /health on the port PORT names
#[test]
fn binary_serves_health_on_port_from_env() {
    let port = free_port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_api"))
        .env_clear()
        .env("PORT", port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    let response = loop {
        if let Some(response) = get_health(port) {
            break response;
        }
        assert!(
            Instant::now() < deadline,
            "api never answered on port {port}"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    child.kill().unwrap();
    child.wait().unwrap();

    assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
    assert!(response.ends_with(r#"{"status":"ok"}"#), "{response}");
}

// QA gap 2: a PORT that isn't a port number stops the binary with a message naming PORT
#[test]
fn binary_exits_with_error_on_bad_port() {
    let output = Command::new(env!("CARGO_BIN_EXE_api"))
        .env_clear()
        .env("PORT", "eighty")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("PORT"), "stderr: {stderr}");
}
