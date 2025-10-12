variable "cluster_name" {
  description = "Name of the cluster"
  type        = string
}

variable "ecr_repository_arn" {
  description = "ARN of the ECR repository"
  type        = string
}

variable "aws_region" {
  description = "AWS region"
  type        = string
}
