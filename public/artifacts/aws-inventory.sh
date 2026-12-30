#!/usr/bin/env bash
# Inventaris baca-saja dengan kredensial AWS CLI lokal.
set -euo pipefail
: "${AWS_REGION:?isi region tujuan}"
cluster=${1:?nama cluster EKS}
export AWS_PAGER=""
aws ec2 describe-instances --region "$AWS_REGION" \
  --query 'Reservations[].Instances[].{State:State.Name,Type:InstanceType}' --output table
aws eks describe-cluster --name "$cluster" --region "$AWS_REGION" \
  --query 'cluster.{Name:name,Status:status,Version:version}' --output table
