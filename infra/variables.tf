variable "aws_region" {
  description = "AWS region"
  type        = string
  default     = "eu-west-3"
}

variable "cluster_name" {
  description = "Cluster name for resource naming"
  type        = string
  default     = "main"
}

variable "vpc_cidr" {
  description = "VPC CIDR block"
  type        = string
  default     = "10.0.0.0/16"
}

variable "ssh_public_key" {
  description = "SSH public key for EC2 instances"
  type        = string
}

variable "k8s_instance_type" {
  description = "Instance type for Kubernetes nodes"
  type        = string
  default     = "t4g.medium"
}

variable "cicd_instance_type" {
  description = "Instance type for CI/CD server"
  type        = string
  default     = "t4g.small"
}

variable "monitoring_instance_type" {
  description = "Instance type for monitoring server"
  type        = string
  default     = "t4g.small"
}

variable "db_name" {
  description = "RDS database name"
  type        = string
  default     = "purchase"
}

variable "db_username" {
  description = "RDS master username"
  type        = string
  default     = "postgres"
}

variable "db_instance_class" {
  description = "RDS instance type"
  type        = string
  default     = "db.t3.micro"
}

variable "ecr_repository_name" {
  description = "ECR repository name"
  type        = string
  default     = "purchase-api"
}
