use axum::Router;
use tower_http::services::ServeDir;

mod domains;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .merge(domains::dashboard::routes())
        .merge(domains::auth::routes::routes())
        .merge(domains::settings::routes::routes())
        .nest_service("/static", ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("TradeLogs running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
