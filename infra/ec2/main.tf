# Get latest Ubuntu 22.04 LTS AMI for ARM64
data "aws_ami" "ubuntu_arm64" {
  most_recent = true
  owners      = ["099720109477"] # Canonical

  filter {
    name   = "name"
    values = ["ubuntu/images/hvm-ssd/ubuntu-jammy-22.04-arm64-server-*"]
  }

  filter {
    name   = "virtualization-type"
    values = ["hvm"]
  }
}

# Security group for Kubernetes nodes
resource "aws_security_group" "k8s_nodes" {
  name_prefix = "${var.cluster_name}-k8s-nodes-"
  description = "Security group for Kubernetes nodes"
  vpc_id      = var.vpc_id

  # SSH access
  ingress {
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "SSH access"
  }

  # Kubernetes API server
  ingress {
    from_port   = 6443
    to_port     = 6443
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Kubernetes API server"
  }

  # etcd
  ingress {
    from_port = 2379
    to_port   = 2380
    protocol  = "tcp"
    self      = true
    description = "etcd"
  }

  # Kubelet API
  ingress {
    from_port = 10250
    to_port   = 10250
    protocol  = "tcp"
    self      = true
    description = "Kubelet API"
  }

  # HTTP for Ingress Controller
  ingress {
    from_port   = 80
    to_port     = 80
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "HTTP for Ingress"
  }

  # HTTPS for Ingress Controller
  ingress {
    from_port   = 443
    to_port     = 443
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "HTTPS for Ingress"
  }

  # NodePort Services
  ingress {
    from_port   = 30000
    to_port     = 32767
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "NodePort Services"
  }

  # Allow all traffic within the cluster
  ingress {
    from_port = 0
    to_port   = 0
    protocol  = "-1"
    self      = true
    description = "Allow all internal cluster traffic"
  }

  # Allow all outbound traffic
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Allow all outbound traffic"
  }

  tags = {
    Name = "${var.cluster_name}-k8s-nodes-sg"
  }
}

# Security group for CI/CD server
resource "aws_security_group" "cicd" {
  name_prefix = "${var.cluster_name}-cicd-"
  description = "Security group for CI/CD server"
  vpc_id      = var.vpc_id

  # SSH access
  ingress {
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "SSH access"
  }

  # HTTP for Jenkins/GitLab UI
  ingress {
    from_port   = 8080
    to_port     = 8080
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "CI/CD UI"
  }

  # HTTPS
  ingress {
    from_port   = 443
    to_port     = 443
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "HTTPS"
  }

  # Allow all outbound traffic
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Allow all outbound traffic"
  }

  tags = {
    Name = "${var.cluster_name}-cicd-sg"
  }
}

# Security group for monitoring server
resource "aws_security_group" "monitoring" {
  name_prefix = "${var.cluster_name}-monitoring-"
  description = "Security group for monitoring server"
  vpc_id      = var.vpc_id

  # SSH access
  ingress {
    from_port   = 22
    to_port     = 22
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "SSH access"
  }

  # Prometheus
  ingress {
    from_port   = 9090
    to_port     = 9090
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Prometheus"
  }

  # Grafana
  ingress {
    from_port   = 3000
    to_port     = 3000
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Grafana"
  }

  # AlertManager
  ingress {
    from_port   = 9093
    to_port     = 9093
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "AlertManager"
  }

  # Jaeger UI
  ingress {
    from_port   = 16686
    to_port     = 16686
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Jaeger UI"
  }

  # Jaeger OTLP gRPC receiver
  ingress {
    from_port   = 4317
    to_port     = 4317
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Jaeger OTLP gRPC"
  }

  # Jaeger OTLP HTTP receiver
  ingress {
    from_port   = 4318
    to_port     = 4318
    protocol    = "tcp"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Jaeger OTLP HTTP"
  }

  # Allow all outbound traffic
  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Allow all outbound traffic"
  }

  tags = {
    Name = "${var.cluster_name}-monitoring-sg"
  }
}

# SSH key pair
resource "aws_key_pair" "main" {
  key_name   = "${var.cluster_name}-key"
  public_key = var.ssh_public_key
}

# Kubernetes control plane node
resource "aws_instance" "k8s_control_plane" {
  ami           = data.aws_ami.ubuntu_arm64.id
  instance_type = var.k8s_instance_type
  key_name      = aws_key_pair.main.key_name
  subnet_id     = var.subnet_ids[0]

  vpc_security_group_ids = [aws_security_group.k8s_nodes.id]

  root_block_device {
    volume_size = 15
    volume_type = "gp3"
  }

  tags = {
    Name = "${var.cluster_name}-k8s-control-plane"
    Role = "control-plane"
  }

  user_data = <<-EOF
              #!/bin/bash
              hostnamectl set-hostname k8s-control-plane
              EOF

  # Prevent recreation when newer AMIs are released
  lifecycle {
    ignore_changes = [ami]
  }
}

# Kubernetes worker nodes
resource "aws_instance" "k8s_workers" {
  count         = 2
  ami           = data.aws_ami.ubuntu_arm64.id
  instance_type = var.k8s_instance_type
  key_name      = aws_key_pair.main.key_name
  subnet_id     = var.subnet_ids[count.index % length(var.subnet_ids)]

  vpc_security_group_ids = [aws_security_group.k8s_nodes.id]

  root_block_device {
    volume_size = 15
    volume_type = "gp3"
  }

  tags = {
    Name = "${var.cluster_name}-k8s-worker-${count.index + 1}"
    Role = "worker"
  }

  user_data = <<-EOF
              #!/bin/bash
              hostnamectl set-hostname k8s-worker-${count.index + 1}
              EOF

  # Prevent recreation when newer AMIs are released
  lifecycle {
    ignore_changes = [ami]
  }
}

# CI/CD server
resource "aws_instance" "cicd" {
  ami           = data.aws_ami.ubuntu_arm64.id
  instance_type = var.cicd_instance_type
  key_name      = aws_key_pair.main.key_name
  subnet_id     = var.subnet_ids[0]

  vpc_security_group_ids = [aws_security_group.cicd.id]

  root_block_device {
    volume_size = 20
    volume_type = "gp3"
  }

  tags = {
    Name = "${var.cluster_name}-cicd"
    Role = "cicd"
  }

  user_data = <<-EOF
              #!/bin/bash
              hostnamectl set-hostname cicd
              EOF

  # Prevent recreation when newer AMIs are released
  lifecycle {
    ignore_changes = [ami]
  }
}

# Monitoring server
resource "aws_instance" "monitoring" {
  ami           = data.aws_ami.ubuntu_arm64.id
  instance_type = var.monitoring_instance_type
  key_name      = aws_key_pair.main.key_name
  subnet_id     = var.subnet_ids[1]

  vpc_security_group_ids = [aws_security_group.monitoring.id]

  root_block_device {
    volume_size = 15
    volume_type = "gp3"
  }

  tags = {
    Name = "${var.cluster_name}-monitoring"
    Role = "monitoring"
  }

  user_data = <<-EOF
              #!/bin/bash
              hostnamectl set-hostname monitoring
              EOF

  # Prevent recreation when newer AMIs are released
  lifecycle {
    ignore_changes = [ami]
  }
}
