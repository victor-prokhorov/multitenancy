output "jenkins_user_name" {
  description = "IAM username for Jenkins"
  value       = aws_iam_user.jenkins.name
}

output "jenkins_user_arn" {
  description = "ARN of Jenkins IAM user"
  value       = aws_iam_user.jenkins.arn
}

output "jenkins_access_key_id" {
  description = "Access key ID for Jenkins"
  value       = aws_iam_access_key.jenkins.id
  sensitive   = true
}

output "jenkins_secret_access_key" {
  description = "Secret access key for Jenkins"
  value       = aws_iam_access_key.jenkins.secret
  sensitive   = true
}

output "jenkins_credentials_secret_arn" {
  description = "ARN of Secrets Manager secret containing Jenkins credentials"
  value       = aws_secretsmanager_secret.jenkins_credentials.arn
}
