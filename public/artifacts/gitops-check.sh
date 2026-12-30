#!/usr/bin/env bash
# Contoh baca-saja. Jalankan dengan konteks kubectl yang telah dikonfirmasi.
set -euo pipefail
app=${1:?nama Application ArgoCD}
kubectl config current-context
kubectl -n argocd get applications.argoproj.io "$app" -o json |
  jq -e '.status | {revision: .sync.revision, sync: .sync.status, health: .health.status}
    | . as $s | ($s | debug) | .sync == "Synced" and .health == "Healthy"'
