#!/bin/bash
set -e

MONITORING_IP="13.36.240.160"
SSH_KEY="${SSH_KEY:-~/.ssh/id_rsa}"

echo "Deploying monitoring stack to $MONITORING_IP"

# Copy docker-compose file to monitoring VM
echo "Copying docker-compose.yml..."
scp -i "$SSH_KEY" -o StrictHostKeyChecking=no \
    monitoring-docker-compose.yml ubuntu@$MONITORING_IP:~/docker-compose.yml

# SSH to monitoring VM and set up
echo "Setting up monitoring stack on VM..."
ssh -i "$SSH_KEY" -o StrictHostKeyChecking=no ubuntu@$MONITORING_IP << 'EOF'
set -e

# Install Docker if not already installed
if ! command -v docker &> /dev/null; then
    echo "Installing Docker..."
    sudo apt-get update
    sudo apt-get install -y ca-certificates curl gnupg
    sudo install -m 0755 -d /etc/apt/keyrings
    curl -fsSL https://download.docker.com/linux/ubuntu/gpg | sudo gpg --dearmor -o /etc/apt/keyrings/docker.gpg
    sudo chmod a+r /etc/apt/keyrings/docker.gpg

    echo \
      "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.gpg] https://download.docker.com/linux/ubuntu \
      $(. /etc/os-release && echo "$VERSION_CODENAME") stable" | \
      sudo tee /etc/apt/sources.list.d/docker.list > /dev/null

    sudo apt-get update
    sudo apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
    sudo usermod -aG docker ubuntu
fi

# Create monitoring directory structure
mkdir -p ~/monitoring/grafana/provisioning

# Create a basic Prometheus configuration if it doesn't exist
if [ ! -f ~/monitoring/prometheus.yml ]; then
    echo "Creating Prometheus configuration..."
    cat > ~/monitoring/prometheus.yml << 'PROM'
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'prometheus'
    static_configs:
      - targets: ['localhost:9090']

  - job_name: 'jaeger'
    static_configs:
      - targets: ['jaeger:14269']
PROM
fi

# Start the monitoring stack
echo "Starting monitoring stack..."
docker compose down 2>/dev/null || true
docker compose up -d

echo "Waiting for services to be ready..."
sleep 10

# Show status
docker compose ps

echo ""
echo "======================================"
echo "Monitoring Stack Deployed Successfully!"
echo "======================================"
echo "Jaeger UI:      http://13.36.240.160:16686"
echo "Prometheus:     http://13.36.240.160:9090"
echo "Grafana:        http://13.36.240.160:3000"
echo ""
echo "OTLP Endpoints for your services:"
echo "  gRPC: http://13.36.240.160:4317"
echo "  HTTP: http://13.36.240.160:4318"
echo ""
echo "Default Grafana credentials:"
echo "  Username: admin"
echo "  Password: admin"
echo "======================================"

EOF

echo ""
echo "Deployment complete!"
