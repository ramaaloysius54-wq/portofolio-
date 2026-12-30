#!/usr/bin/env bash
# Render only. Never alters the working tree or a cluster.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
image=${1:?usage: scripts/render-k8s.sh registry/owner/image@sha256:digest}
[[ "$image" =~ ^[a-z0-9]([a-z0-9._-]*[a-z0-9])?(:[0-9]+)?(/[a-z0-9][a-z0-9_.-]*)+@sha256:[0-9a-f]{64}$ ]] || {
  echo "Image harus memakai digest sha256 penuh." >&2
  exit 2
}
command -v kubectl >/dev/null
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R "$root/k8s" "$tmp/"
overlay="$tmp/k8s/overlays/production"
cat >> "$overlay/kustomization.yaml" <<EOF
images:
  - name: rama-portfolio
    newName: ${image%@*}
    digest: ${image#*@}
EOF
kubectl kustomize "$overlay" > "$tmp/result.yaml"
grep -Fq "image: $image" "$tmp/result.yaml"
cat "$tmp/result.yaml"
