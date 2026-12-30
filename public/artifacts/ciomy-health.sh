#!/usr/bin/env bash
# Contoh uji HTTP baca-saja untuk domain Ciomy setelah rilis.
set -euo pipefail
status=$(curl --silent --show-error --connect-timeout 5 --max-time 12 \
  --proto '=https' -o /dev/null -w '%{http_code}' 'https://liveciomy.my.id/health')
printf 'HTTPS /health -> %s\n' "$status"
[[ "$status" == 200 ]] || exit 1
# Periksa juga persistensi data uji di staging secara terpisah.
