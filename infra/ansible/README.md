# Kubernetes Cluster Setup & Configuration

Ansible playbooks to bootstrap and configure a production-like Kubernetes cluster.

## Playbooks

### Core Setup
- `cluster-setup.yaml` - Complete cluster setup (control plane + workers)
- `jenkins-setup.yaml` - Jenkins CI/CD server configuration
- `reset-cluster.yaml` - Clean cluster reset

### Networking & Load Balancing
- `nginx-ingress-setup.yaml` - NGINX Ingress Controller (Layer 7 HTTP/HTTPS routing)
- `metallb-setup.yaml` - MetalLB Load Balancer (Layer 4 TCP/UDP - optional)

### Configuration
- `inventory.ini` - Node inventory with IPs and SSH keys

## Quick Start

### 1. Setup Cluster
```bash
# Reset (if needed)
ansible-playbook -i inventory.ini reset-cluster.yaml

# Setup cluster
ansible-playbook -i inventory.ini cluster-setup.yaml
```

### 2. Setup NGINX Ingress (Production-like routing)
```bash
# First, apply Terraform changes to open ports 80/443
cd ..
tofu apply

# Then install NGINX Ingress
cd ansible
ansible-playbook -i inventory.ini nginx-ingress-setup.yaml
```

### 3. Deploy Application with Ingress
```bash
# Deploy your app (if not already deployed)
kubectl apply -f ../kubernetes/purchase-service/

# Create Ingress resource
kubectl apply -f ../kubernetes/purchase-service/ingress.yaml

# Test access
curl http://<CONTROL_PLANE_IP>/
```

## Architecture

### Production-like Setup (Recommended)
```
Internet → Control Plane Public IP:80/443 (51.44.216.65)
         ↓
    NGINX Ingress Controller (pinned to control plane, hostNetwork)
         ↓
    Services (ClusterIP)
         ↓
    Pods (load balanced across all worker nodes)
```

**Benefits:**
- Single entry point for all services
- NGINX pinned to control plane = predictable IP
- Host-based routing (api.example.com → service-a)
- Path-based routing (/api/users → service-b)
- SSL termination
- Production-like traffic flow

**Important:** NGINX Ingress is pinned to the control plane node, so you **always use the control plane IP** (51.44.216.65)

### Alternative: MetalLB + Ingress
```bash
# Install MetalLB (Layer 4 load balancer)
ansible-playbook -i inventory.ini metallb-setup.yaml

# Then install NGINX Ingress
ansible-playbook -i inventory.ini nginx-ingress-setup.yaml
```

**Note:** MetalLB provides internal VPC IPs (10.0.0.200-210). Useful for:
- Internal service-to-service communication
- Simulating cloud provider load balancers
- Non-HTTP services (databases, game servers)

## What Each Playbook Does

### cluster-setup.yaml
1. Installs containerd + Kubernetes packages (v1.28)
2. Configures kernel modules and sysctl
3. Installs CNI plugins (auto-detects arm64/amd64)
4. Initializes control plane with kubeadm
5. Installs Flannel CNI (pod networking: 10.244.0.0/16)
6. Joins worker nodes
7. Verifies cluster health

### nginx-ingress-setup.yaml
1. Installs NGINX Ingress Controller v1.11.1
2. Configures hostNetwork mode (binds to ports 80/443 on nodes)
3. Creates ingress-nginx namespace
4. Verifies controller is running
5. Shows access URLs

### metallb-setup.yaml
1. Installs MetalLB v0.14.8
2. Creates IP address pool (10.0.0.200-210 from VPC)
3. Configures L2 advertisement
4. Verifies installation

## Network Configuration

**VPC CIDR:** 10.0.0.0/16
- Subnet 1: 10.0.0.0/24 (eu-west-3a)
- Subnet 2: 10.0.1.0/24 (eu-west-3b)

**Current IPs:**
- Control plane: 10.0.0.19 (public: 51.44.216.65)
- Worker 1: 10.0.0.132 (public: 35.180.255.229)
- Worker 2: 10.0.1.172 (public: 35.180.251.118)

**MetalLB Pool:** 10.0.0.200-210 (reserved for LoadBalancer services)

## Security Groups (Terraform)

Kubernetes nodes security group allows:
- Port 22: SSH
- Port 80: HTTP (Ingress)
- Port 443: HTTPS (Ingress)
- Port 6443: Kubernetes API
- Port 30000-32767: NodePort services

## Notes

- All playbooks are idempotent (safe to re-run)
- Cluster setup takes ~2-3 minutes
- NGINX Ingress installation takes ~1-2 minutes
- Uses Flannel for pod networking
- Automatically detects ARM64/AMD64 architecture
