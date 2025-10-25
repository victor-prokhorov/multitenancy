mod app_metrics;
mod db;
mod handlers;
mod idempotency;
mod migrations;
mod models;
mod telemetry;
mod tenant;
mod tenant_middleware;

use app_metrics::Timer;
use axum::{
    extract::Path,
    middleware,
    routing::{get, post},
    Router,
};
use axum_server::tls_rustls::RustlsConfig;
use rustls::server::WebPkiClientVerifier;
use sqlx::postgres::PgPoolOptions;
use tokio::time;
use std::{env, error::Error, fs::File, io::BufReader, sync::Arc, time::Duration};

#[derive(Debug, thiserror::Error)]
enum InitializationError {
    #[error("Database connection error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Migration error: {0}")]
    Migration(#[from] migrations::MigrationError),
    #[error("Server error: {0}")]
    Server(Box<dyn Error>),
    #[error("TLS configuration error: {0}")]
    Tls(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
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

#[tracing::instrument()]
async fn health_check() -> &'static str {
    tracing::info!("health check ok");
    // Increment a test counter for demonstration
    metrics::counter!("health_check_total").increment(1);
    "OK"
}

#[tracing::instrument()]
async fn echo_handler(Path(msg): Path<String>) -> Result<String, String> {
    let timer = Timer::new();
    tracing::info!("message received in echo handler {msg}");
    another_fn_to_call().await;
    tracing::info!("elapsed secs {}", timer.elapsed_secs());
    app_metrics::record_http_duration(&msg, timer.elapsed_secs());
    Ok(msg)
}

#[tracing::instrument()]
async fn another_fn_to_call() {
    tracing::info!("will sleep now inside another span");
    time::sleep(Duration::from_secs(1)).await;
    let result = cpu_mini_task();
    tracing::info!("now little cpu task was completed {}", result);
}

#[tracing::instrument()]
fn cpu_mini_task() -> u64 {
    let mut i = 0;
    for _ in 0..100000000 {
        i += 1;
    }
    i
}

async fn metrics_handler(
    handle: axum::extract::State<metrics_exporter_prometheus::PrometheusHandle>,
) -> String {
    handle.render()
}

#[tracing::instrument(name = "app_run", fields(service.mode))]
async fn run() -> Result<(), InitializationError> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| InitializationError::Tls("Failed to install crypto provider".to_string()))?;
    dotenvy::dotenv().ok();

    // Determine service mode first (before telemetry initialization)
    // For backward compatibility, check SIMPLE_MODE first, then SERVICE_MODE
    let service_mode = if let Ok(simple_mode) = env::var("SIMPLE_MODE") {
        if simple_mode == "true" || simple_mode == "1" {
            "simple"
        } else {
            "full"
        }
    } else {
        &env::var("SERVICE_MODE").unwrap_or_else(|_| "simple".to_string())
    };

    let service_mode = service_mode.to_lowercase();

    // Initialize telemetry with service mode
    telemetry::init_telemetry("purchase-service", Some(&service_mode))
        .map_err(|err| InitializationError::Server(err))?;

    // Record service mode in the current span
    tracing::Span::current().record("service.mode", &service_mode);

    // Set up Prometheus metrics exporter
    let builder = metrics_exporter_prometheus::PrometheusBuilder::new();
    let handle = builder
        .install_recorder()
        .map_err(|err| InitializationError::Server(Box::new(err)))?;

    // Set up metrics descriptions
    app_metrics::setup_metrics_descriptions();

    tracing::info!("Telemetry and metrics initialized");
    tracing::info!("Running in mode: {}", service_mode);

    match service_mode.as_str() {
        "simple" => {
            tracing::info!("SIMPLE mode - no database or TLS");
            let app = Router::new()
                .route("/health", get(health_check))
                .route("/", get(health_check))
                .route("/metrics", get(metrics_handler))
                .route("/echo/{msg}", get(echo_handler))
                .with_state(handle);

            let host = env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
            let port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
            let addr = format!("{host}:{port}");

            tracing::info!("Starting simple HTTP server on http://{}", addr);
            let listener = tokio::net::TcpListener::bind(&addr).await?;
            axum::serve(listener, app)
                .await
                .map_err(|err| InitializationError::Server(Box::new(err)))?;

            // Shutdown telemetry before exiting
            telemetry::shutdown_telemetry().await;
            return Ok(());
        }
        "migration" => {
            tracing::info!("MIGRATION mode - run migrations only");
            let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
            let pool = PgPoolOptions::new()
                .max_connections(5)
                .connect(&database_url)
                .await?;
            tracing::info!("Connected to database");

            migrations::run_all(&pool).await?;
            tracing::info!("Migrations completed successfully");

            // Shutdown telemetry and flush all spans
            telemetry::shutdown_telemetry().await;
            return Ok(());
        }
        "full" => {
            tracing::info!("FULL mode - running with database and TLS");
        }
        _ => {
            return Err(InitializationError::Server(
                format!("Invalid SERVICE_MODE: {}. Must be 'simple', 'full', or 'migration'", service_mode).into()
            ));
        }
    }

    // Full mode: connect to database (migrations run separately via migration job)
    tracing::info!("FULL mode - initializing database connection");
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    tracing::info!("Database URL configured (length: {} chars)", database_url.len());

    tracing::info!("Creating connection pool...");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    tracing::info!("✓ Connected to database successfully");

    // Create metrics router with its own state
    tracing::info!("Setting up metrics router...");
    let metrics_router = Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(handle);

    // Create the main app with tenant-specific routes
    tracing::info!("Setting up application routes...");
    let app = Router::new()
        .route("/health", get(health_check))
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
        .merge(metrics_router)
        .with_state(pool);
    tracing::info!("✓ Application routes configured");

    let host = env::var("SERVER_HOST").unwrap_or_else(|err| {
        tracing::debug!("using default SERVER_HOST: {err}");
        "0.0.0.0".to_string()
    });
    let port = env::var("SERVER_PORT").unwrap_or_else(|err| {
        tracing::debug!("using default SERVER_PORT: {err}");
        "3000".to_string()
    });
    let addr = format!("{host}:{port}");
    tracing::info!("Server will bind to: {}", addr);

    // Check if TLS should be enabled
    let enable_tls = env::var("ENABLE_TLS")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    tracing::info!("TLS enabled: {}", enable_tls);

    if enable_tls {
        tracing::info!("TLS enabled - starting mTLS server");
        let cert_path =
            env::var("TLS_CERT_PATH").unwrap_or_else(|_| "../certs/server-cert.pem".to_string());
        let key_path =
            env::var("TLS_KEY_PATH").unwrap_or_else(|_| "../certs/server-key.pem".to_string());
        let ca_cert_path =
            env::var("TLS_CA_CERT_PATH").unwrap_or_else(|_| "../certs/ca-cert.pem".to_string());
        tracing::info!("Loading TLS certificates");
        tracing::debug!(
            "Cert: {}, Key: {}, CA: {}",
            cert_path,
            key_path,
            ca_cert_path
        );
        let cert_file = File::open(&cert_path)?;
        let key_file = File::open(&key_path)?;
        let ca_cert_file = File::open(&ca_cert_path)?;
        let mut cert_reader = BufReader::new(cert_file);
        let mut key_reader = BufReader::new(key_file);
        let mut ca_cert_reader = BufReader::new(ca_cert_file);
        let certs = rustls_pemfile::certs(&mut cert_reader)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| InitializationError::Tls(format!("Failed to load server cert: {e}")))?;
        let key = rustls_pemfile::private_key(&mut key_reader)
            .map_err(|e| InitializationError::Tls(format!("Failed to load private key: {e}")))?
            .ok_or_else(|| InitializationError::Tls("No private key found".to_string()))?;
        let ca_certs = rustls_pemfile::certs(&mut ca_cert_reader)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| InitializationError::Tls(format!("Failed to load CA cert: {e}")))?;
        let mut root_cert_store = rustls::RootCertStore::empty();
        for cert in ca_certs {
            root_cert_store
                .add(cert)
                .map_err(|e| InitializationError::Tls(format!("Failed to add CA cert: {e}")))?;
        }
        let client_verifier = WebPkiClientVerifier::builder(Arc::new(root_cert_store))
            .build()
            .map_err(|e| InitializationError::Tls(format!("Failed to build client verifier: {e}")))?;
        let rustls_config = rustls::ServerConfig::builder()
            .with_client_cert_verifier(client_verifier)
            .with_single_cert(certs, key)
            .map_err(|e| InitializationError::Tls(format!("Failed to build TLS config: {e}")))?;
        let tls_config = RustlsConfig::from_config(Arc::new(rustls_config));
        tracing::info!("Starting mTLS server on https://{}", addr);
        axum_server::bind_rustls(addr.parse().unwrap(), tls_config)
            .serve(app.into_make_service())
            .await
            .map_err(|err| InitializationError::Server(Box::new(err)))?;
    } else {
        tracing::info!("TLS disabled - starting HTTP server on http://{}", addr);
        tracing::info!("Binding to address...");
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        tracing::info!("✓ Server bound successfully");
        tracing::info!("🚀 HTTP server starting - ready to accept connections!");
        axum::serve(listener, app)
            .await
            .map_err(|err| InitializationError::Server(Box::new(err)))?;
    }

    tracing::info!("Server shutting down...");
    // Shutdown telemetry before exiting
    telemetry::shutdown_telemetry().await;
    tracing::info!("Goodbye!");
    Ok(())
}
