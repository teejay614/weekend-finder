//! Plan 1, Task 1 (Issue #2): the health route. PRD-001 FR-1.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn get(path: &str) -> axum::response::Response {
    api::app()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

// AC-1
#[tokio::test]
async fn health_returns_ok() {
    let res = get("/health").await;

    assert_eq!(res.status(), StatusCode::OK);
    let content_type = res.headers().get(header::CONTENT_TYPE).unwrap();
    assert_eq!(content_type, "application/json");
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], br#"{"status":"ok"}"#);
}

// AC-3
#[tokio::test]
async fn unknown_route_is_not_found() {
    let res = get("/nothing-here").await;

    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
