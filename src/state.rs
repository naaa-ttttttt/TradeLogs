use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub app_url: String,
    pub google_client_id: String,
    pub google_client_secret: String,
}
