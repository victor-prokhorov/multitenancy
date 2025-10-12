variable "cluster_name" {
  description = "Cluster name for resource naming"
  type        = string
}

variable "vpc_id" {
  description = "VPC ID"
  type        = string
}

variable "subnet_ids" {
  description = "List of subnet IDs"
  type        = list(string)
}

variable "ssh_public_key" {
  description = "SSH public key for EC2 instances"
  type        = string
}

variable "k8s_instance_type" {
  description = "Instance type for Kubernetes nodes"
  type        = string
  default     = "t4g.small"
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
