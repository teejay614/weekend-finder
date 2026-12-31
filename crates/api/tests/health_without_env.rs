//! Plan 1, Task 1 (Issue #2): the health route needs no database, keys or env vars. PRD-001 FR-1.
//! Its own test binary, so clearing env vars here can't touch other tests.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

// AC-2
#[tokio::test]
async fn health_works_without_env_vars() {
    let names: Vec<String> = std::env::vars().map(|(name, _)| name).collect();
    for name in names {
        // SAFETY: this test binary runs this one test, before any other thread reads the environment.
        unsafe { std::env::remove_var(name) };
    }

    let res = api::app()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], br#"{"status":"ok"}"#);
}
