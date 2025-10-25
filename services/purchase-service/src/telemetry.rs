use opentelemetry::{global, trace::TracerProvider as _, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    runtime,
    trace::{RandomIdGenerator, Sampler},
    Resource,
};
use opentelemetry_semantic_conventions::resource::{SERVICE_NAME, SERVICE_VERSION};
use std::env;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_telemetry(service_name: &str, service_mode: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    // Get OTLP endpoint from environment or use default
    let otlp_endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4317".to_string());

    eprintln!("🔧 Initializing OpenTelemetry");
    eprintln!("   Service: {}", service_name);
    eprintln!("   Mode: {:?}", service_mode);
    eprintln!("   OTLP Endpoint: {}", otlp_endpoint);

    // Create resource with service information
    let mut resource_attrs = vec![
        KeyValue::new(SERVICE_NAME, service_name.to_string()),
        KeyValue::new(SERVICE_VERSION, env!("CARGO_PKG_VERSION")),
    ];

    // Add service mode if provided
    if let Some(mode) = service_mode {
        resource_attrs.push(KeyValue::new("service.mode", mode.to_string()));
    }

    let resource = Resource::new(resource_attrs);

    // Set up OpenTelemetry tracer
    eprintln!("   Setting up tracer provider...");
    let tracer_provider = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(&otlp_endpoint),
        )
        .with_trace_config(
            opentelemetry_sdk::trace::Config::default()
                .with_sampler(Sampler::AlwaysOn)
                .with_id_generator(RandomIdGenerator::default())
                .with_resource(resource),
        )
        .install_batch(runtime::Tokio)?;

    eprintln!("   ✅ Tracer provider installed");

    // Set the global tracer provider
    global::set_tracer_provider(tracer_provider.clone());

    // Create a tracing layer with the configured tracer
    let service_name_owned = service_name.to_string();
    let telemetry_layer =
        tracing_opentelemetry::layer().with_tracer(tracer_provider.tracer(service_name_owned));

    // Set up tracing subscriber with both console and OpenTelemetry layers
    let fmt_layer = tracing_subscriber::fmt::layer()
        .compact()
        .with_file(true)
        .with_line_number(true)
        .with_target(true);

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,purchase_api=debug".into()),
        )
        .with(fmt_layer)
        .with(telemetry_layer)
        .init();

    Ok(())
}

pub async fn shutdown_telemetry() {
    eprintln!("🔧 Shutting down telemetry...");
    tracing::info!("Shutting down telemetry...");

    // Shutdown the tracer provider (automatically flushes pending spans)
    global::shutdown_tracer_provider();

    // Give enough time for spans to be exported (increase to 2 seconds for safety)
    eprintln!("   Waiting for spans to flush...");
    tracing::info!("Waiting for spans to flush...");
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    eprintln!("   ✅ Telemetry shutdown complete");
    tracing::info!("Telemetry shutdown complete");
}
