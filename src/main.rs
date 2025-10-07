mod db;
mod handlers;
mod migrations;
mod models;
mod tenant;
mod tenant_middleware;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::{env, error::Error};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, thiserror::Error)]
enum InitializationError {
    #[error("Database connection error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Migration error: {0}")]
    Migration(#[from] migrations::MigrationError),
    #[error("Server binding error: {0}")]
    ServerBind(std::io::Error),
    #[error("Server error: {0}")]
    Server(std::io::Error),
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("Error: {err}");
        let mut source = Error::source(&err);
        while let Some(err) = source {
            eprintln!("Caused by: {err}");
            source = Error::source(err);
        }
        std::process::exit(1);
    }
}

async fn run() -> Result<(), InitializationError> {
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
        .route_layer(middleware::from_fn_with_state(
            pool.clone(),
            tenant_middleware::tenant_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(pool);
    let host = env::var("SERVER_HOST").unwrap_or_else(|err| {
        tracing::debug!("using default SERVER_HOST: {err}");
        "127.0.0.1".to_string()
    });
    let port = env::var("SERVER_PORT").unwrap_or_else(|err| {
        tracing::debug!("using default SERVER_PORT: {err}");
        "3000".to_string()
    });
    let addr = format!("{host}:{port}");
    tracing::info!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(InitializationError::ServerBind)?;
    axum::serve(listener, app)
        .await
        .map_err(InitializationError::Server)?;
    Ok(())
}
