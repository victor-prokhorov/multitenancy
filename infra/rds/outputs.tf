output "db_endpoint" {
  description = "RDS endpoint"
  value       = aws_db_instance.main.endpoint
}

output "db_name" {
  description = "Database name"
  value       = aws_db_instance.main.db_name
}

output "password_secret_arn" {
  description = "ARN of database password in Secrets Manager"
  value       = aws_secretsmanager_secret.db_password.arn
}
