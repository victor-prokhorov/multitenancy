# SSH public key for EC2 instances
ssh_public_key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAII7Q/YqD5Yalj92Jrq1LTh3TLliVTFfGk37zlfhOmH1r victorprokhorov@raspberrypi"

# Instance types (using ARM64-based instances)
k8s_instance_type        = "t4g.large"   # Using large for K8s (2 vCPU, 8GB RAM) to eliminate resource constraints
cicd_instance_type       = "t4g.small"
monitoring_instance_type = "t4g.small"

# AWS region
aws_region = "eu-west-3"
