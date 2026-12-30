#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
if [[ ${1:-} != --static ]]; then cargo test --locked; fi
node --check public/site.js
for script in jalankan.sh scripts/*.sh public/artifacts/*.sh; do
  bash -n "$script"
done
sample="ghcr.io/ramaaloysius54-wq/rama-portfolio@sha256:$(printf '0%.0s' {1..64})"
rendered=$(bash scripts/render-k8s.sh "$sample")
grep -Fq 'host: portofoliorama.my.id' <<< "$rendered"
grep -Fq 'kind: Deployment' <<< "$rendered"
grep -Fq "image: $sample" <<< "$rendered"
printf 'Manifest dan skrip lolos pemeriksaan lokal.\n'
