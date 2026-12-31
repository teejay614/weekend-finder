use std::net::{Ipv4Addr, SocketAddr};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port_var = std::env::var("PORT").ok();
    let port = api::listen_port(port_var.as_deref())
        .map_err(|e| format!("PORT must be a port number from 0 to 65535: {e}"))?;
    let addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("api listening on http://{addr}");
    axum::serve(listener, api::app()).await?;
    Ok(())
}
