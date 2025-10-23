use metrics::{counter, histogram, describe_counter, describe_histogram};
use std::time::Instant;

// Metric names
pub const HTTP_REQUESTS_TOTAL: &str = "http_requests_total";
pub const HTTP_REQUEST_DURATION_SECONDS: &str = "http_request_duration_seconds";
pub const HTTP_REQUESTS_ERRORS_TOTAL: &str = "http_requests_errors_total";
pub const DB_QUERY_DURATION_SECONDS: &str = "db_query_duration_seconds";
pub const PURCHASE_TRANSACTIONS_TOTAL: &str = "purchase_transactions_total";
pub const IDEMPOTENCY_CACHE_HITS_TOTAL: &str = "idempotency_cache_hits_total";

pub fn setup_metrics_descriptions() {
    describe_counter!(
        HTTP_REQUESTS_TOTAL,
        "Total number of HTTP requests received"
    );
    describe_histogram!(
        HTTP_REQUEST_DURATION_SECONDS,
        "HTTP request duration in seconds"
    );
    describe_counter!(
        HTTP_REQUESTS_ERRORS_TOTAL,
        "Total number of HTTP request errors"
    );
    describe_histogram!(
        DB_QUERY_DURATION_SECONDS,
        "Database query duration in seconds"
    );
    describe_counter!(
        PURCHASE_TRANSACTIONS_TOTAL,
        "Total number of purchase transactions"
    );
    describe_counter!(
        IDEMPOTENCY_CACHE_HITS_TOTAL,
        "Total number of idempotency cache hits"
    );
}

pub fn record_http_request(method: &str, path: &str, status: u16) {
    counter!(HTTP_REQUESTS_TOTAL, "method" => method.to_string(), "path" => path.to_string(), "status" => status.to_string()).increment(1);
}

pub fn record_http_duration(method: &str, path: &str, duration_secs: f64) {
    histogram!(HTTP_REQUEST_DURATION_SECONDS, "method" => method.to_string(), "path" => path.to_string()).record(duration_secs);
}

pub fn record_http_error(method: &str, path: &str, error_type: &str) {
    counter!(HTTP_REQUESTS_ERRORS_TOTAL, "method" => method.to_string(), "path" => path.to_string(), "error_type" => error_type.to_string()).increment(1);
}

pub fn record_db_query(operation: &str, duration_secs: f64) {
    histogram!(DB_QUERY_DURATION_SECONDS, "operation" => operation.to_string()).record(duration_secs);
}

pub fn record_purchase_transaction(tenant_id: &str, status: &str) {
    counter!(PURCHASE_TRANSACTIONS_TOTAL, "tenant_id" => tenant_id.to_string(), "status" => status.to_string()).increment(1);
}

pub fn record_idempotency_hit(tenant_id: &str) {
    counter!(IDEMPOTENCY_CACHE_HITS_TOTAL, "tenant_id" => tenant_id.to_string()).increment(1);
}

/// Helper to measure the duration of an operation
pub struct Timer {
    start: Instant,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    pub fn elapsed_secs(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}
