use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::services::ServeDir;

mod domains;
mod state;
mod email;

use state::AppState;

// main function
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("failed to connect to the database");

    let app_url = std::env::var("APP_URL")
    .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());

    let state = AppState { db, app_url };

    let app = Router::new()
        .merge(domains::dashboard::routes())
        .merge(domains::auth::routes::routes(state))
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
