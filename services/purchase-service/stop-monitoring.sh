#!/bin/bash

echo "Stopping monitoring stack..."

podman stop purchase-postgres purchase-jaeger purchase-prometheus purchase-grafana 2>/dev/null
podman rm purchase-postgres purchase-jaeger purchase-prometheus purchase-grafana 2>/dev/null

echo "Monitoring stack stopped!"
