//! The weekend finder's HTTP API.

use axum::Router;
use axum::routing::get;

pub mod routes;

/// The port the API listens on when `PORT` isn't set.
pub const DEFAULT_PORT: u16 = 8080;

/// The API's router. Every later API test builds on this.
pub fn app() -> Router {
    Router::new().route("/health", get(routes::health::health))
}

/// The port to listen on, from the value of the `PORT` env var if it is set.
pub fn listen_port(value: Option<&str>) -> Result<u16, std::num::ParseIntError> {
    match value {
        None => Ok(DEFAULT_PORT),
        Some(value) => value.trim().parse(),
    }
}
