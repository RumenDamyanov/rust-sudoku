//! sudoku-server — REST API for sudoku generation and solving.

use std::net::SocketAddr;

use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let port = parse_port(std::env::var("PORT").ok().as_deref());

    let app = rumenx_sudoku::server::create_router();

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn parse_port(value: Option<&str>) -> u16 {
    value.and_then(|v| v.parse().ok()).unwrap_or(8080)
}

#[cfg(test)]
mod tests {
    use super::parse_port;

    #[test]
    fn port_falls_back_when_unset_or_invalid() {
        assert_eq!(parse_port(None), 8080);
        assert_eq!(parse_port(Some("not-a-port")), 8080);
        assert_eq!(parse_port(Some("3000")), 3000);
    }
}
