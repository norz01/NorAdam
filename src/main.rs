use axum::serve;
use noradam::build_app;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() {
    let app = build_app();

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("valid socket address");
    info!("NorAdam server listening on http://{}", addr);

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind address");
    serve(listener, app).await.expect("server error");
}
