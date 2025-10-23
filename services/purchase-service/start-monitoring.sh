#!/bin/bash

# Stop and remove existing containers
podman stop purchase-postgres purchase-jaeger purchase-prometheus purchase-grafana purchase-loki purchase-promtail purchase-node-exporter 2>/dev/null
podman rm purchase-postgres purchase-jaeger purchase-prometheus purchase-grafana purchase-loki purchase-promtail purchase-node-exporter 2>/dev/null

# Start Postgres
podman run -d --name purchase-postgres \
  -p 5432:5432 \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=purchase \
  -v purchase-data:/var/lib/postgresql/data \
  postgres:16-alpine

# Start Jaeger
podman run -d --name purchase-jaeger \
  -p 16686:16686 \
  -p 4317:4317 \
  -p 4318:4318 \
  -p 14250:14250 \
  -e COLLECTOR_OTLP_ENABLED=true \
  jaegertracing/all-in-one:1.52

# Start Prometheus with host network so it can reach localhost:3000
podman run -d --name purchase-prometheus \
  --network=host \
  -v $(pwd)/monitoring/prometheus.yml:/etc/prometheus/prometheus.yml:z \
  prom/prometheus:v2.48.0 \
  --config.file=/etc/prometheus/prometheus.yml \
  --storage.tsdb.path=/prometheus

# Start Loki
podman run -d --name purchase-loki \
  -p 3100:3100 \
  -v $(pwd)/monitoring/loki-config.yml:/etc/loki/local-config.yaml:z \
  grafana/loki:2.9.3 \
  -config.file=/etc/loki/local-config.yaml

# Start Promtail
podman run -d --name purchase-promtail \
  -v $(pwd)/monitoring/promtail-config.yml:/etc/promtail/config.yml:z \
  -v /var/log:/var/log:ro \
  grafana/promtail:2.9.3 \
  -config.file=/etc/promtail/config.yml

# Start Node Exporter
podman run -d --name purchase-node-exporter \
  -p 9100:9100 \
  -v /proc:/host/proc:ro \
  -v /sys:/host/sys:ro \
  -v /:/host:ro \
  prom/node-exporter:v1.7.0 \
  --path.procfs=/host/proc \
  --path.sysfs=/host/sys \
  --path.rootfs=/host \
  --collector.filesystem.mount-points-exclude='^/(sys|proc|dev|host|etc)($$|/)'

# Start Grafana
podman run -d --name purchase-grafana \
  -p 3001:3000 \
  -e GF_SECURITY_ADMIN_USER=admin \
  -e GF_SECURITY_ADMIN_PASSWORD=admin \
  -e GF_USERS_ALLOW_SIGN_UP=false \
  -v $(pwd)/monitoring/grafana/provisioning:/etc/grafana/provisioning:z \
  grafana/grafana:10.2.2

echo ""
echo "Monitoring stack started!"
echo "=========================="
echo "Jaeger UI:      http://localhost:16686"
echo "Prometheus:     http://localhost:9090"
echo "Loki:           http://localhost:3100"
echo "Node Exporter:  http://localhost:9100/metrics"
echo "Grafana:        http://localhost:3001 (admin/admin)"
echo ""
echo "Check container status with: podman ps"
