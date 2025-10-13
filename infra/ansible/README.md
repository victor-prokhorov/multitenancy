# Kubernetes Cluster Setup

Simple Ansible playbooks to bootstrap a minimal Kubernetes cluster (1 control plane + 2 workers).

## Files

**Active (used):**
- `cluster-setup.yaml` - Complete cluster setup playbook
- `reset-cluster.yaml` - Clean cluster reset
- `inventory.ini` - Node inventory

**Archived (not used):**
- `k8s-*.yaml` - Initial overcomplicated setup attempts with liveness/startup probe issues
- These were replaced by the simple cluster-setup.yaml approach

## Usage

```bash
# Reset cluster
ansible-playbook -i inventory.ini reset-cluster.yaml

# Setup cluster
ansible-playbook -i inventory.ini cluster-setup.yaml
```

## What it does

1. Installs containerd + Kubernetes packages (v1.28)
2. Configures kernel modules and sysctl for K8s
3. Installs CNI plugins (auto-detects arm64/amd64)
4. Initializes control plane with kubeadm
5. Installs Flannel CNI
6. Joins worker nodes
7. Verifies cluster health

## Notes

- Uses Flannel for pod networking (10.244.0.0/16)
- Automatically detects architecture (arm64/amd64)
- Idempotent - safe to re-run
- Takes ~2-3 minutes for full setup
