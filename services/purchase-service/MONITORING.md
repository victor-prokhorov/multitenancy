# Monitoring and Tracing Setup

This service is instrumented with comprehensive monitoring and distributed tracing capabilities.

## Components

### 1. **OpenTelemetry** (Distributed Tracing)
- Exports traces to Jaeger via OTLP
- Automatic span creation for all HTTP handlers
- Context propagation across service boundaries
- Service name: `purchase-service`

### 2. **Prometheus** (Metrics)
- HTTP endpoint: `/metrics`
- Custom business metrics:
  - `http_requests_total` - Total HTTP requests by method, path, and status
  - `http_request_duration_seconds` - HTTP request latency histogram
  - `http_requests_errors_total` - Total HTTP errors by type
  - `purchase_transactions_total` - Purchase transactions by tenant and status
  - `idempotency_cache_hits_total` - Idempotency cache hits by tenant
  - `db_query_duration_seconds` - Database query latency

### 3. **Jaeger** (Trace Visualization)
- Web UI for viewing distributed traces
- Supports trace search by service, operation, tags, and duration
- Shows service dependencies and performance bottlenecks

### 4. **Grafana** (Dashboards)
- Pre-configured with Prometheus, Jaeger, and Loki data sources
- Create custom dashboards for metrics visualization
- Pre-built dashboards available for system and application metrics

### 5. **Loki** (Log Aggregation)
- Collects and indexes logs from multiple sources
- Query logs using LogQL (similar to PromQL)
- Integrates with Grafana for unified observability

### 6. **Promtail** (Log Shipper)
- Collects logs from system files and journals
- Adds labels and metadata to log streams
- Pushes logs to Loki for storage and querying

### 7. **Node Exporter** (System Metrics)
- Exposes system-level metrics (CPU, RAM, disk, network)
- Essential for infrastructure monitoring
- Provides 800+ metrics about system health
- Pre-built Grafana dashboard available

## Local Development

### Starting the Monitoring Stack

```bash
# Start all monitoring services (Jaeger, Prometheus, Grafana, Postgres)
./start-monitoring.sh

# Stop all monitoring services
./stop-monitoring.sh
```

### Access the UIs

- **Jaeger UI**: http://localhost:16686
  - View distributed traces
  - Search traces by service, operation, tags
  - Analyze service dependencies

- **Prometheus**: http://localhost:9090
  - Query raw metrics
  - View targets and scrape status
  - Test PromQL queries

- **Loki**: http://localhost:3100
  - Direct API access for log queries
  - View via Grafana Explore for better UX

- **Node Exporter**: http://localhost:9100/metrics
  - System metrics endpoint
  - CPU, RAM, disk, network metrics

- **Grafana**: http://localhost:3001
  - Default credentials: `admin` / `admin`
  - Create dashboards
  - Set up alerts
  - Query logs with Loki
  - Import pre-built dashboards

- **Application Metrics**: http://localhost:3000/metrics
  - Prometheus-formatted metrics endpoint

### Running the Application

```bash
# Run in simple mode (no database, no TLS, with monitoring)
SIMPLE_MODE=true RUST_LOG=info,purchase_api=debug cargo run

# Run in full mode (with database and mTLS)
SIMPLE_MODE=false cargo run
```

### Environment Variables

```bash
# OpenTelemetry Configuration
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317  # Jaeger OTLP endpoint

# Logging
RUST_LOG=info,purchase_api=debug

# Application Mode
SIMPLE_MODE=true  # true = no DB/TLS, false = full mode
```

## Testing the Setup

### 1. Generate Traffic

```bash
# Make some requests to generate metrics and traces
curl http://localhost:3000/health
curl http://localhost:3000/metrics
```

### 2. View Metrics in Prometheus

1. Open http://localhost:9090
2. Go to Status → Targets
3. Verify `purchase-service` target is UP
4. Run queries like:
   ```promql
   purchase_transactions_total
   rate(http_requests_total[5m])
   histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))
   ```

### 3. View Traces in Jaeger

1. Open http://localhost:16686
2. Select service: `purchase-service`
3. Click "Find Traces"
4. Click on a trace to see the span timeline
5. Examine span tags, logs, and context

### 4. Create Grafana Dashboards

1. Open http://localhost:3001 (admin/admin)
2. Create a new dashboard
3. Add panels with Prometheus queries
4. Example queries:
   - Request rate: `rate(http_requests_total[5m])`
   - Error rate: `rate(http_requests_errors_total[5m])`
   - P95 latency: `histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))`

### 5. Import Pre-built Dashboards

**System Metrics Dashboard (Node Exporter):**
1. Go to Dashboards → Import
2. Upload `monitoring/node-exporter-dashboard.json`
3. Shows: CPU usage, memory, disk I/O, network traffic, load average

**Application Metrics Dashboard:**
1. Go to Dashboards → Import
2. Upload `monitoring/working-dashboard.json`
3. Shows: HTTP request rates, active requests, health check metrics

### 6. Query Logs with Loki

1. Click "Explore" (compass icon) in Grafana
2. Select "Loki" as data source
3. Try these queries:
   ```logql
   {job="systemd-journal"}
   {job="varlogs"}
   {filename="/var/log/syslog"} |= "error"
   ```

### 7. View System Metrics

**Check CPU usage:**
```promql
100 - (avg(irate(node_cpu_seconds_total{mode="idle"}[5m])) * 100)
```

**Check memory usage:**
```promql
(1 - (node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes)) * 100
```

**Check disk space:**
```promql
(1 - (node_filesystem_avail_bytes{mountpoint="/"} / node_filesystem_size_bytes{mountpoint="/"})) * 100
```

## Kubernetes Deployment

The monitoring stack can be deployed to Kubernetes using the manifests in `../../infra/kubernetes/`.

### Prerequisites

- Jaeger Operator or Jaeger Helm chart
- Prometheus Operator or Prometheus Helm chart
- Grafana Helm chart

### Configuration

Update the application deployment to set:

```yaml
env:
  - name: OTEL_EXPORTER_OTLP_ENDPOINT
    value: "http://jaeger-collector:4317"
  - name: RUST_LOG
    value: "info,purchase_api=debug"
```

### Service Monitor (Prometheus)

Create a ServiceMonitor CR to scrape metrics:

```yaml
apiVersion: monitoring.coreos.com/v1
kind: ServiceMonitor
metadata:
  name: purchase-service
spec:
  selector:
    matchLabels:
      app: purchase-service
  endpoints:
    - port: http
      path: /metrics
      interval: 15s
```

## Instrumentation Details

### Automatic Instrumentation

All HTTP handlers are automatically instrumented with:
- Tracing spans with tenant_id and request_id
- Request/response logging
- Error tracking

### Manual Instrumentation

To add custom spans or metrics in your code:

```rust
// Add a custom span
#[tracing::instrument(skip_all, fields(user_id))]
async fn my_function(user_id: Uuid) {
    tracing::Span::current().record("user_id", user_id.to_string());
    // ... your code ...
}

// Record a custom metric
use crate::metrics;
metrics::record_purchase_transaction(&tenant_id, "success");
```

## Troubleshooting

### Metrics not showing up

- Check that `/metrics` endpoint returns data: `curl http://localhost:3000/metrics`
- Verify Prometheus is scraping: http://localhost:9090/targets
- Check application logs for metric export errors

### Traces not appearing in Jaeger

- Verify Jaeger collector is running: `podman ps | grep jaeger`
- Check OTLP endpoint is reachable: `curl http://localhost:4317`
- Ensure `OTEL_EXPORTER_OTLP_ENDPOINT` environment variable is set
- Check application logs for trace export errors

### High cardinality warnings

If you see warnings about high cardinality metrics:
- Review metric labels (tenant_id, user_id, etc.)
- Consider using fewer labels or aggregating values
- Adjust Prometheus retention settings

## Best Practices

1. **Use structured logging** with tracing crate for better trace correlation
2. **Add meaningful span attributes** (tenant_id, user_id, item_id, etc.)
3. **Keep metric cardinality low** - avoid labels with unbounded values
4. **Use histogram metrics** for latency measurements
5. **Set up alerts** in Grafana for critical metrics
6. **Use trace sampling** in production to reduce overhead

## Next Steps

- [x] Set up log aggregation (Loki) for complete observability
- [x] Add system metrics monitoring (Node Exporter)
- [ ] Create Grafana dashboards for key business metrics
- [ ] Set up alerting rules in Prometheus/Grafana
- [ ] Configure trace sampling for production
- [ ] Add custom metrics for business KPIs
- [ ] Deploy monitoring stack to Kubernetes cluster
- [ ] Configure application logs to be shipped to Loki
- [ ] Set up log-based alerts
