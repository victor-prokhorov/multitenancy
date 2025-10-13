output "repository_url" {
  description = "Public ECR repository URL"
  value       = aws_ecrpublic_repository.main.repository_uri
}

output "repository_arn" {
  description = "Public ECR repository ARN"
  value       = aws_ecrpublic_repository.main.arn
}
