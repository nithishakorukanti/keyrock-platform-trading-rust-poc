terraform {
  required_version = ">= 1.6.0"
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

provider "aws" {
  region = var.aws_region
}

variable "aws_region" {
  type        = string
  description = "AWS region"
  default     = "eu-west-1"
}

variable "environment" {
  type        = string
  description = "Environment name"
  default     = "dev"
}

resource "aws_cloudwatch_log_group" "app" {
  name              = "/keyrock/platform-trading-rust-poc/${var.environment}"
  retention_in_days = 14
}

output "log_group_name" {
  value = aws_cloudwatch_log_group.app.name
}
