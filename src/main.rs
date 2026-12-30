#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    use std::net::SocketAddr;

    use axum::serve;
    use noradam::build_app;
    use tokio::net::TcpListener;
    use tracing::info;

    let app = build_app();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("NorAdam server listening on http://{addr}");

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind address");
    serve(listener, app).await.expect("server error");
}

#[cfg(target_arch = "wasm32")]
fn main() {}
