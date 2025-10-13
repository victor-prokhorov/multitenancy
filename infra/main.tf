terraform {
  required_version = ">= 1.6"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
    random = {
      source  = "hashicorp/random"
      version = "~> 3.5"
    }
  }

  backend "local" {
    path = "terraform.tfstate"
  }
}

provider "aws" {
  region = var.aws_region
}

# Public ECR provider - must use us-east-1 (only region where Public ECR is available)
provider "aws" {
  alias  = "us_east_1"
  region = "us-east-1"
}

module "vpc" {
  source = "./vpc"

  cluster_name = var.cluster_name
  vpc_cidr     = var.vpc_cidr
}

module "ec2" {
  source = "./ec2"

  cluster_name            = var.cluster_name
  vpc_id                  = module.vpc.vpc_id
  subnet_ids              = module.vpc.public_subnet_ids
  ssh_public_key          = var.ssh_public_key
  k8s_instance_type       = var.k8s_instance_type
  cicd_instance_type      = var.cicd_instance_type
  monitoring_instance_type = var.monitoring_instance_type
}

module "rds" {
  source = "./rds"

  vpc_id            = module.vpc.vpc_id
  subnet_ids        = module.vpc.public_subnet_ids
  allowed_sg_id     = module.ec2.k8s_nodes_security_group_id
  db_name           = var.db_name
  db_username       = var.db_username
  db_instance_class = var.db_instance_class
}

module "ecr" {
  source = "./ecr"

  repository_name = var.ecr_repository_name

  providers = {
    aws = aws.us_east_1
  }
}

module "iam" {
  source = "./iam"

  cluster_name       = var.cluster_name
  ecr_repository_arn = module.ecr.repository_arn
  aws_region         = var.aws_region
}
