use axum::{middleware, Router};
use sqlx::postgres::PgPoolOptions;
use tower_http::services::ServeDir;

mod domains;
mod state;
mod email;
mod csrf;

use state::AppState;

// main function
#[tokio::main]
async fn main() {
    // 1. read the settings from .env
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // 2. connect to the database
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("failed to connect to the database");

    let app_url = std::env::var("APP_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3030".to_string());

        let google_client_id =
        std::env::var("GOOGLE_CLIENT_ID").expect("GOOGLE_CLIENT_ID must be set");

    let google_client_secret =
        std::env::var("GOOGLE_CLIENT_SECRET").expect("GOOGLE_CLIENT_SECRET must be set");

    let state = AppState {
        db,
        app_url,
        google_client_id,
        google_client_secret,
    };


    // 4. private pages: the guard stands in front of these
    let private_routes = Router::new()
        .merge(domains::dashboard::routes())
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
        .merge(domains::auth::routes::profile_routes(state.clone()))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            domains::auth::guard::require_sign_in,
        ));

    // 5. the whole app: private + public + static files
    let app = Router::new()
        .merge(private_routes)
        .merge(domains::auth::routes::routes(state.clone()))
        .nest_service("/static", ServeDir::new("static"))
        .layer(middleware::from_fn_with_state(state, csrf::check_origin));

            // 6. open the door on port 3030 and start serving
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3030")
        .await
        .unwrap();

    println!("TradeLogs running at http://127.0.0.1:3030");

    axum::serve(listener, app).await.unwrap();
}
