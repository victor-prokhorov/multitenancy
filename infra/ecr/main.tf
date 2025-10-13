resource "aws_ecrpublic_repository" "main" {
  repository_name = var.repository_name

  catalog_data {
    description = "Public ECR repository for ${var.repository_name}"
  }
}
