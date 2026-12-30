#!/usr/bin/env bash
# Read-only checks. Require a successful HTTP response and the expected payload.
set -euo pipefail
base=${1:-http://127.0.0.1:8080}
base=${base%/}
for endpoint in healthz readyz api/telemetry/summary api/projects/ciomy; do
  body=$(curl --proto '=http,https' --silent --show-error --fail --max-time 8 \
    --connect-timeout 4 --retry 3 --retry-delay 1 --retry-connrefused "$base/$endpoint")
  case "$endpoint" in
    healthz) expect='"status":"ok"' ;;
    readyz) expect='"status":"ready"' ;;
    api/telemetry/summary) expect='"service":"rama-portfolio"' ;;
    api/projects/ciomy) expect='"slug":"ciomy"' ;;
  esac
  [[ "$body" == *"$expect"* ]] || { printf 'Respons tidak sesuai pada /%s\n' "$endpoint" >&2; exit 1; }
  printf 'OK  /%s\n' "$endpoint"
done
