# Kubernetes Nodes
output "k8s_control_plane_public_ip" {
  description = "Public IP of Kubernetes control plane"
  value       = module.ec2.k8s_control_plane_public_ip
}

output "k8s_worker_public_ips" {
  description = "Public IPs of Kubernetes workers"
  value       = module.ec2.k8s_worker_public_ips
}

# CI/CD Server
output "cicd_public_ip" {
  description = "Public IP of CI/CD server"
  value       = module.ec2.cicd_public_ip
}

# Monitoring Server
output "monitoring_public_ip" {
  description = "Public IP of monitoring server"
  value       = module.ec2.monitoring_public_ip
}

# ECR
output "ecr_repository_url" {
  description = "ECR repository URL"
  value       = module.ecr.repository_url
}

# RDS
output "rds_endpoint" {
  description = "RDS endpoint"
  value       = module.rds.db_endpoint
}

output "rds_password_secret_arn" {
  description = "ARN of RDS password in Secrets Manager"
  value       = module.rds.password_secret_arn
}

# Jenkins IAM
output "jenkins_user_name" {
  description = "IAM username for Jenkins"
  value       = module.iam.jenkins_user_name
}

output "jenkins_credentials_secret_arn" {
  description = "ARN of Secrets Manager secret containing Jenkins AWS credentials"
  value       = module.iam.jenkins_credentials_secret_arn
}

# SSH Connection Commands
output "ssh_commands" {
  description = "SSH commands to connect to instances"
  value = {
    k8s_control_plane = "ssh ubuntu@${module.ec2.k8s_control_plane_public_ip}"
    k8s_worker_1      = "ssh ubuntu@${module.ec2.k8s_worker_public_ips[0]}"
    k8s_worker_2      = "ssh ubuntu@${module.ec2.k8s_worker_public_ips[1]}"
    cicd              = "ssh ubuntu@${module.ec2.cicd_public_ip}"
    monitoring        = "ssh ubuntu@${module.ec2.monitoring_public_ip}"
  }
}
