use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use std::net::SocketAddr;
use std::sync::Arc;

mod auth;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://shelly:shelly_password@localhost:5432/shelly_sync".to_string());
    let pool = PgPool::connect(&db_url).await.expect("Failed to connect to Postgres");

    let state = AppState { db: pool };

    let app = Router::new()
        .route("/", get(|| async { "Shelly Sync API v1" }))
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
