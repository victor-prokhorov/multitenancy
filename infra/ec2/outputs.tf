output "k8s_control_plane_public_ip" {
  description = "Public IP of Kubernetes control plane"
  value       = aws_instance.k8s_control_plane.public_ip
}

output "k8s_control_plane_private_ip" {
  description = "Private IP of Kubernetes control plane"
  value       = aws_instance.k8s_control_plane.private_ip
}

output "k8s_worker_public_ips" {
  description = "Public IPs of Kubernetes workers"
  value       = aws_instance.k8s_workers[*].public_ip
}

output "k8s_worker_private_ips" {
  description = "Private IPs of Kubernetes workers"
  value       = aws_instance.k8s_workers[*].private_ip
}

output "cicd_public_ip" {
  description = "Public IP of CI/CD server"
  value       = aws_instance.cicd.public_ip
}

output "cicd_private_ip" {
  description = "Private IP of CI/CD server"
  value       = aws_instance.cicd.private_ip
}

output "monitoring_public_ip" {
  description = "Public IP of monitoring server"
  value       = aws_instance.monitoring.public_ip
}

output "monitoring_private_ip" {
  description = "Private IP of monitoring server"
  value       = aws_instance.monitoring.private_ip
}

output "k8s_nodes_security_group_id" {
  description = "Security group ID for Kubernetes nodes"
  value       = aws_security_group.k8s_nodes.id
}

output "cicd_security_group_id" {
  description = "Security group ID for CI/CD server"
  value       = aws_security_group.cicd.id
}

output "monitoring_security_group_id" {
  description = "Security group ID for monitoring server"
  value       = aws_security_group.monitoring.id
}
