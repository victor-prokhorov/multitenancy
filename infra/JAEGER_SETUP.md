# Jaeger Tracing Setup Guide

This guide shows how to deploy Jaeger on the monitoring VM and configure your purchase service to send traces to it.

## Infrastructure Overview

- **Monitoring VM**: 13.36.240.160
- **Jaeger UI**: http://13.36.240.160:16686
- **OTLP gRPC Endpoint**: http://13.36.240.160:4317
- **OTLP HTTP Endpoint**: http://13.36.240.160:4318

## Step 1: Deploy Monitoring Stack with Jaeger

Run the Ansible playbook to set up the monitoring stack on the monitoring VM:

```bash
cd ansible
ansible-playbook -i inventory.ini monitoring-setup.yaml
```

This playbook will:
- Install Docker and Docker Compose on the monitoring VM
- Create the monitoring directory structure
- Deploy Jaeger, Prometheus, and Grafana using Docker Compose
- Configure Grafana with Jaeger and Prometheus datasources
- Open required ports (4317, 4318, 16686)

## Step 2: Verify Monitoring Stack

After the playbook completes, verify the services are running:

```bash
# SSH into monitoring VM
ssh ubuntu@13.36.240.160

# Check containers
docker compose ps

# You should see:
# - jaeger (ports 16686, 4317, 4318)
# - prometheus (port 9090)
# - grafana (port 3000)
```

Access the UIs:
- **Jaeger UI**: http://13.36.240.160:16686
- **Grafana**: http://13.36.240.160:3000 (admin/admin)
- **Prometheus**: http://13.36.240.160:9090

## Step 3: Deploy Purchase Service to Kubernetes

The purchase service deployment has been updated with the OpenTelemetry configuration to send traces to Jaeger.

Deploy or update the service:

```bash
cd ../kubernetes/purchase-service

# If first time deploying
kubectl apply -f namespace.yaml
kubectl apply -f deployment.yaml
kubectl apply -f service.yaml
kubectl apply -f ingress.yaml

# If updating existing deployment
kubectl rollout restart deployment/purchase-api -n production
```

## Step 4: Verify Trace Collection

1. **Generate some traffic** to your purchase service:
   ```bash
   # Get the control plane IP (where ingress is running)
   CONTROL_PLANE_IP=$(cd ../.. && tofu output -json | jq -r '.k8s_control_plane_public_ip.value')

   # Make some requests
   curl http://$CONTROL_PLANE_IP/
   curl http://$CONTROL_PLANE_IP/health
   ```

2. **Check Jaeger UI**:
   - Open http://13.36.240.160:16686
   - Select "purchase-api" from the Service dropdown
   - Click "Find Traces"
   - You should see traces from your requests

## Configuration Files

### Monitoring Stack Components

**Docker Compose**: `monitoring-docker-compose.yml`
- Jaeger (all-in-one image with OTLP enabled)
- Prometheus (metrics collection)
- Grafana (visualization with Jaeger datasource)

**Ansible Playbook**: `ansible/monitoring-setup.yaml`
- Automated deployment of monitoring stack
- Docker installation and configuration
- Grafana datasource provisioning

### Purchase Service Configuration

**Kubernetes Deployment**: `kubernetes/purchase-service/deployment.yaml`
```yaml
env:
- name: OTEL_EXPORTER_OTLP_ENDPOINT
  value: "http://13.36.240.160:4317"
- name: RUST_LOG
  value: "info,purchase_api=debug"
```

The purchase service OpenTelemetry SDK (configured in `telemetry.rs`) reads the `OTEL_EXPORTER_OTLP_ENDPOINT` environment variable and sends traces to Jaeger.

## Security Considerations

The following ports have been opened in the monitoring security group:
- **16686**: Jaeger UI (HTTP)
- **4317**: OTLP gRPC receiver (for trace ingestion)
- **4318**: OTLP HTTP receiver (alternative for trace ingestion)

**Note**: In production, you should restrict these ports to only allow traffic from:
- Your Kubernetes cluster nodes
- Your VPC CIDR (10.0.0.0/16)
- Your office/VPN IP addresses

To restrict access, update `infra/ec2/main.tf` and change `cidr_blocks = ["0.0.0.0/0"]` to your specific CIDR ranges.

## Troubleshooting

### No traces appearing in Jaeger

1. **Check purchase service logs**:
   ```bash
   kubectl logs -n production -l app=purchase-api --tail=50
   ```
   Look for OpenTelemetry initialization messages or connection errors.

2. **Verify network connectivity**:
   ```bash
   # From a Kubernetes node, test connectivity to Jaeger
   curl http://13.36.240.160:4317
   ```

3. **Check Jaeger container logs**:
   ```bash
   ssh ubuntu@13.36.240.160
   docker logs jaeger
   ```

### Jaeger UI not accessible

1. **Check if Jaeger is running**:
   ```bash
   ssh ubuntu@13.36.240.160
   docker compose ps
   ```

2. **Verify security group rules**:
   ```bash
   cd infra
   tofu show | grep -A 20 "monitoring.*ingress"
   ```

### Purchase service can't connect to Jaeger

1. **Verify environment variable is set**:
   ```bash
   kubectl get deployment purchase-api -n production -o yaml | grep OTEL_EXPORTER
   ```

2. **Check if pods have been restarted** with new config:
   ```bash
   kubectl get pods -n production -l app=purchase-api
   # Check the AGE - pods should be recent if you just applied changes
   ```

## Next Steps

1. **Set up Grafana dashboards** for visualizing Jaeger traces
2. **Configure trace sampling** for production workloads
3. **Add more services** to the tracing setup
4. **Set up alerts** based on trace data (latency, error rates)

## References

- [Jaeger Documentation](https://www.jaegertracing.io/docs/)
- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
- [Grafana Jaeger Datasource](https://grafana.com/docs/grafana/latest/datasources/jaeger/)
