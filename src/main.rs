use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::services::ServeDir;

mod domains;
mod state;

use state::AppState;

// main function
#[tokio::main]
async fn main() {
    let app = Router::new()
        .merge(domains::dashboard::routes())
        .merge(domains::auth::routes::routes())
        .merge(domains::settings::routes::routes())
        .merge(domains::modules::routes::routes())
        .merge(domains::access::routes::routes())
        .merge(domains::approvals::routes::routes())
        .merge(domains::audit::routes::routes())
        .merge(domains::customers::routes::routes())
        .merge(domains::staff::routes::routes())
        .merge(domains::products::routes::routes())
        .merge(domains::forms::routes::routes())
        .merge(domains::reports::routes::routes())
        .merge(domains::imports::routes::routes())
        .merge(domains::inventory::routes::routes())

        .merge(domains::sales::routes::routes())
        .merge(domains::finance::routes::routes())
        .merge(domains::payroll::routes::routes())
        .merge(domains::organisations::routes::routes())
        .nest_service("/static", ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("TradeLogs running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
