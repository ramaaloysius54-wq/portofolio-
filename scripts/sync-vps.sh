#!/usr/bin/env bash
# Executed on the VPS with the full commit ID from the protected deployment.
set -euo pipefail
umask 077
export GIT_TERMINAL_PROMPT=0
revision=${1:?Gunakan SHA lengkap dari rilis}
mode=${2:-sync}
[[ "$revision" =~ ^[a-f0-9]{40}$ && ( "$mode" == check || "$mode" == sync ) ]] || exit 2
[[ "$HOME" == /* && "$HOME" != / && -d "$HOME" ]]
repo=https://github.com/ramaaloysius54-wq/portofolio-.git
dest="$HOME/portofolio-"
die() { echo "$1" >&2; exit 1; }
command -v git >/dev/null || die "Git belum tersedia di VPS."
[[ ! -L "$dest" ]] || die "Folder portofolio berupa symlink."
work=$(mktemp -d "$HOME/.rama-sync.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
git_safe() {
  git -c credential.helper= -c core.hooksPath=/dev/null -c core.fsmonitor=false "$@" </dev/null
}

new=false
if [[ ! -e "$dest" ]]; then
  new=true
  path="$work/src"
  git_safe init -q -b main "$path"
  git_safe -C "$path" remote add origin "$repo"
else
  path="$dest"
  [[ -d "$path/.git" && ! -L "$path/.git" && -O "$path" && -O "$path/.git" ]] ||
    die "Tujuan bukan checkout milik akun VPS. Tidak ada berkas yang diganti."
  [[ "$(git_safe -C "$path" rev-parse --show-toplevel)" == "$dest" &&
     "$(git_safe -C "$path" config --get remote.origin.url)" == "$repo" &&
     "$(git_safe -C "$path" branch --show-current)" == main ]] ||
    die "Folder bukan main dari repo portofolio."
  git_safe -C "$path" diff --quiet HEAD -- || die "Ada perubahan lokal. Sinkronisasi dibatalkan."
fi

timeout 90 git -c credential.helper= -c core.hooksPath=/dev/null -c core.fsmonitor=false \
  -C "$path" fetch --quiet --no-tags "$repo" refs/heads/main:refs/remotes/origin/main </dev/null
target=$(git_safe -C "$path" rev-parse 'refs/remotes/origin/main^{commit}')
[[ "$target" == "$revision" ]] || die "main sudah berubah. Rilis versi terbaru."
git_safe -C "$path" ls-tree -r --name-only "$target" > "$work/tracked"
if grep -Ei '(^|/)(\.env($|\.)|.*\.(key|pem|pfx|sqlite3|db)($|-))|^(var|data|backups?)/' "$work/tracked" |
   grep -Ev '(^|/)\.env\.example$' > /dev/null; then
  die "Ditemukan path data lokal dalam rilis. Sinkronisasi dibatalkan."
fi

if [[ "$new" == false ]]; then
  git_safe -C "$path" merge-base --is-ancestor HEAD "$target" || die "Riwayat Git lokal sudah bercabang."
  git_safe -C "$path" read-tree -n -u -m HEAD "$target" || die "Ada berkas lokal yang akan tertimpa."
fi
if [[ "$mode" == check ]]; then
  echo "Pemeriksaan folder VPS lolos."
  exit 0
fi
if [[ "$new" == true ]]; then
  git_safe -C "$path" checkout -q -B main --track origin/main
  mv -nT -- "$path" "$dest"
  [[ ! -d "$path" ]] || die "Tujuan baru muncul saat sinkronisasi."
else
  git_safe -C "$path" merge -q --ff-only --no-edit --no-overwrite-ignore "$target"
fi
[[ "$(git_safe -C "$dest" rev-parse HEAD)" == "$revision" ]]
git_safe -C "$dest" diff --quiet HEAD --
echo "SYNC_OK ~/portofolio- $revision"
