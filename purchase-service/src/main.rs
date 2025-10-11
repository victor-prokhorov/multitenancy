mod db;
mod handlers;
mod idempotency;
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

#[derive(Debug, thiserror::Error)]
enum InitializationError {
    #[error("Database connection error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Migration error: {0}")]
    Migration(#[from] migrations::MigrationError),
    #[error("Server error: {0}")]
    Server(Box<dyn Error>),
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
    let subscriber = tracing_subscriber::fmt()
        .compact()
        .with_file(true)
        .with_line_number(true)
        .with_target(true)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .map_err(|err| InitializationError::Server(Box::new(err)))?;
    let database_url = env::var("DATABASE_URL").expect("DATABAS_URL must be set");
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
        .route("/items/{id}", get(handlers::get_item))
        .route(
            "/users",
            get(handlers::get_users).post(handlers::create_user),
        )
        .route("/users/{id}", get(handlers::get_user))
        .route("/purchases", post(handlers::create_purchase))
        .route("/purchases/{user_id}", get(handlers::get_purchases))
        .route_layer(middleware::from_fn_with_state(
            pool.clone(),
            tenant_middleware::tenant_middleware,
        ))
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
        .map_err(|err| InitializationError::Server(Box::new(err)))?;
    axum::serve(listener, app)
        .await
        .map_err(|err| InitializationError::Server(Box::new(err)))?;
    Ok(())
}
