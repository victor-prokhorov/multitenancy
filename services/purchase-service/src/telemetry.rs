use opentelemetry::{global, trace::TracerProvider as _, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    runtime,
    trace::{BatchConfigBuilder, RandomIdGenerator, Sampler},
    Resource,
};
use opentelemetry_semantic_conventions::resource::{SERVICE_NAME, SERVICE_VERSION};
use std::{env, time::Duration};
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

    // Configure batch processor with short delays for migration jobs
    // Default scheduled_delay is 5 seconds, but migration jobs complete in < 1 second
    let batch_config = BatchConfigBuilder::default()
        .with_scheduled_delay(Duration::from_millis(100))  // Export every 100ms instead of 5s
        .with_max_export_batch_size(512)  // Export even small batches quickly
        .with_max_queue_size(2048)
        .build();

    eprintln!("   Batch config: scheduled_delay=100ms, max_batch_size=512");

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
        .with_batch_config(batch_config)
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

    // Give enough time for spans to be exported
    // With 100ms batch delay, wait at least 1 second to ensure multiple export cycles complete
    eprintln!("   Waiting for spans to flush (3 seconds)...");
    tracing::info!("Waiting for spans to flush (3 seconds)...");
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

    eprintln!("   ✅ Telemetry shutdown complete");
    tracing::info!("Telemetry shutdown complete");
}
