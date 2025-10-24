#!/bin/bash
set -e

# This script creates the purchase-db-secret in Kubernetes
# It fetches credentials from Terraform outputs and AWS Secrets Manager

echo "Creating purchase-db-secret in Kubernetes..."

# Navigate to terraform directory
cd "$(dirname "$0")/../../"

# Get database endpoint from Terraform
echo "Fetching RDS endpoint from Terraform..."
DB_ENDPOINT=$(terraform output -raw db_endpoint 2>/dev/null || echo "")
if [ -z "$DB_ENDPOINT" ]; then
    echo "Error: Could not get db_endpoint from Terraform outputs"
    echo "Make sure you've run 'terraform apply' in the infra directory"
    exit 1
fi

# Extract host from endpoint (remove port if present)
DB_HOST="${DB_ENDPOINT%:*}"

# Get database name from Terraform
echo "Fetching database name from Terraform..."
DB_NAME=$(terraform output -raw db_name 2>/dev/null || echo "purchase_db")

# Get secret ARN from Terraform
echo "Fetching secret ARN from Terraform..."
SECRET_ARN=$(terraform output -raw password_secret_arn 2>/dev/null || echo "")
if [ -z "$SECRET_ARN" ]; then
    echo "Error: Could not get password_secret_arn from Terraform outputs"
    exit 1
fi

# Get password from AWS Secrets Manager
echo "Fetching password from AWS Secrets Manager..."
DB_PASSWORD=$(aws secretsmanager get-secret-value \
    --secret-id "$SECRET_ARN" \
    --query SecretString \
    --output text 2>/dev/null || echo "")

if [ -z "$DB_PASSWORD" ]; then
    echo "Error: Could not fetch password from AWS Secrets Manager"
    echo "Make sure you have AWS CLI configured with proper credentials"
    exit 1
fi

# Default username (you can make this a Terraform output too if needed)
DB_USERNAME="${DB_USERNAME:-postgres}"
DB_PORT="${DB_PORT:-5432}"

echo "Creating Kubernetes secret..."
kubectl create secret generic purchase-db-secret \
    --from-literal=username="$DB_USERNAME" \
    --from-literal=password="$DB_PASSWORD" \
    --from-literal=host="$DB_HOST" \
    --from-literal=port="$DB_PORT" \
    --from-literal=database="$DB_NAME" \
    --namespace=production \
    --dry-run=client -o yaml | kubectl apply -f -

echo "✓ Secret purchase-db-secret created/updated successfully in namespace 'production'"
echo ""
echo "Database connection details:"
echo "  Host: $DB_HOST"
echo "  Port: $DB_PORT"
echo "  Database: $DB_NAME"
echo "  Username: $DB_USERNAME"
