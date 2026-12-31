#!/usr/bin/env bash
# Usage: bash scripts/ssh-vps.sh < release.sh
set -euo pipefail
umask 077
: "${VPS_HOST:?VPS_HOST belum diisi}" "${VPS_USERNAME:?VPS_USERNAME belum diisi}"
: "${SSHPASS:?VPS_PASSWORD belum diisi}"
[[ "$VPS_HOST" =~ ^[a-zA-Z0-9:][a-zA-Z0-9.:-]*$ ]]
[[ "$VPS_USERNAME" =~ ^[a-zA-Z_][a-zA-Z0-9_.-]*$ ]]
mkdir -p "$HOME/.ssh"
hosts="$HOME/.ssh/rama_portfolio_known_hosts"
policy=yes
if [[ -n "${VPS_SSH_FINGERPRINT:-}" ]]; then
  pub=$(ssh-keyscan -T 10 -t ed25519 "$VPS_HOST" 2>/dev/null | awk '$2=="ssh-ed25519"{print "rama-vps",$2,$3}' | sort -u)
  [[ -n "$pub" && "$pub" != *$'\n'* ]] || { echo "Kunci SSH tidak ditemukan." >&2; exit 1; }
  actual=$(ssh-keygen -lf - <<< "$pub" | awk '{print $2}')
  [[ "$actual" == "$VPS_SSH_FINGERPRINT" ]] || { echo "Fingerprint SSH berbeda. Login dibatalkan." >&2; exit 1; }
  printf '%s\n' "$pub" > "$hosts"
elif [[ ! -s "$hosts" ]]; then
  echo "::warning::Belum ada cache identitas SSH. Kunci pertama diterima otomatis."
  policy=accept-new
else
  ssh-keygen -F rama-vps -f "$hosts" >/dev/null
fi
sshpass -e ssh -T -p 22 -l "$VPS_USERNAME" \
  -o HostKeyAlias=rama-vps -o "StrictHostKeyChecking=$policy" -o CheckHostIP=no \
  -o "UserKnownHostsFile=$hosts" -o GlobalKnownHostsFile=/dev/null \
  -o UpdateHostKeys=no -o PreferredAuthentications=password \
  -o PubkeyAuthentication=no -o NumberOfPasswordPrompts=1 \
  -o ConnectTimeout=15 -o ServerAliveInterval=15 -o ServerAliveCountMax=4 \
  "$VPS_HOST" 'bash -se'
