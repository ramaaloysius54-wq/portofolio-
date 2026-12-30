#!/usr/bin/env bash
# Verifikasi workload contoh dengan satu container. Tidak mengubah cluster.
set -euo pipefail
ns=${1:?namespace}
name=${2:?deployment}
digest=${3:?sha256 digest}
[[ "$digest" =~ ^sha256:[a-f0-9]{64}$ ]] || exit 2
kubectl -n "$ns" rollout status "deployment/$name" --timeout=180s
image=$(kubectl -n "$ns" get deployment "$name" -o jsonpath='{.spec.template.spec.containers[0].image}')
[[ "$image" == *"@$digest" ]] || { echo 'Digest berbeda' >&2; exit 1; }
printf 'Spec deployment sesuai: %s\n' "$image"
