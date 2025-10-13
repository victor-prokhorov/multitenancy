# IAM user for Jenkins CI/CD
resource "aws_iam_user" "jenkins" {
  name = "${var.cluster_name}-jenkins"
  path = "/service-accounts/"

  tags = {
    Name        = "${var.cluster_name}-jenkins"
    Environment = "ci-cd"
    ManagedBy   = "terraform"
  }
}

# Policy for Public ECR access
resource "aws_iam_policy" "jenkins_ecr" {
  name        = "${var.cluster_name}-jenkins-ecr-policy"
  description = "Allow Jenkins to push images to Public ECR"

  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect = "Allow"
        Action = [
          "ecr-public:GetAuthorizationToken",
          "sts:GetServiceBearerToken"
        ]
        Resource = "*"
      },
      {
        Effect = "Allow"
        Action = [
          "ecr-public:BatchCheckLayerAvailability",
          "ecr-public:GetRepositoryPolicy",
          "ecr-public:DescribeRepositories",
          "ecr-public:DescribeImages",
          "ecr-public:InitiateLayerUpload",
          "ecr-public:UploadLayerPart",
          "ecr-public:CompleteLayerUpload",
          "ecr-public:PutImage"
        ]
        Resource = var.ecr_repository_arn
      }
    ]
  })
}

# Attach ECR policy to Jenkins user
resource "aws_iam_user_policy_attachment" "jenkins_ecr" {
  user       = aws_iam_user.jenkins.name
  policy_arn = aws_iam_policy.jenkins_ecr.arn
}

# Create access key for Jenkins
resource "aws_iam_access_key" "jenkins" {
  user = aws_iam_user.jenkins.name
}

# Store access key in AWS Secrets Manager for security
resource "aws_secretsmanager_secret" "jenkins_credentials" {
  name                    = "${var.cluster_name}-jenkins-aws-credentials"
  description             = "AWS credentials for Jenkins CI/CD"
  recovery_window_in_days = 7

  tags = {
    Name        = "${var.cluster_name}-jenkins-credentials"
    Environment = "ci-cd"
    ManagedBy   = "terraform"
  }
}

resource "aws_secretsmanager_secret_version" "jenkins_credentials" {
  secret_id = aws_secretsmanager_secret.jenkins_credentials.id
  secret_string = jsonencode({
    access_key_id     = aws_iam_access_key.jenkins.id
    secret_access_key = aws_iam_access_key.jenkins.secret
    region            = var.aws_region
  })
}
