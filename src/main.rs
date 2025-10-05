mod db;
mod handlers;
mod migrations;
mod models;

use axum::{
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::env;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "purchase_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    tracing::info!("Connected to database");
    migrations::run_all(&pool).await?;
    let app = Router::new()
        .route(
            "/items",
            get(handlers::get_items).post(handlers::create_item),
        )
        .route("/items/:id", get(handlers::get_item))
        .route(
            "/users",
            get(handlers::get_users).post(handlers::create_user),
        )
        .route("/users/:id", get(handlers::get_user))
        .route("/purchases", post(handlers::create_purchase))
        .route("/purchases/:user_id", get(handlers::get_purchases))
        .layer(TraceLayer::new_for_http())
        .with_state(pool);
    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{host}:{port}");
    tracing::info!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
