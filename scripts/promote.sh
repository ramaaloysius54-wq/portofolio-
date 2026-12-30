#!/usr/bin/env bash
# Publish rendered Kubernetes manifests to a dedicated branch. Only invoked by CD.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
image=${1:?image with immutable digest required}
rev=$(git rev-parse HEAD)
main=$(git ls-remote --heads origin refs/heads/main | cut -f1)
[[ "$rev" == "$main" ]] || { echo "main sudah berubah. Promosi dibatalkan." >&2; exit 1; }
temp=$(mktemp -d)
out="$temp/tree"
cleanup() {
  if [[ -e "$out/.git" ]]; then git -C "$root" worktree remove --force "$out"; fi
  rm -rf "$temp"
}
trap cleanup EXIT
bash scripts/render-k8s.sh "$image" > "$temp/k8s.yaml"
existing=$(git ls-remote --heads origin refs/heads/gitops)
if [[ -n "$existing" ]]; then
  git fetch --no-tags origin refs/heads/gitops
  git worktree add --detach "$out" FETCH_HEAD
else
  git worktree add --detach "$out" HEAD
  git -C "$out" switch --orphan "generated-${rev:0:10}-$$"
fi
cd "$out"
if [[ -L production || -L production/portfolio.yaml ]]; then
  echo "Symlink pada tujuan manifest ditolak." >&2
  exit 1
fi
mkdir -p production
cp "$temp/k8s.yaml" production/portfolio.yaml
git add -- production/portfolio.yaml
if git diff --cached --quiet; then
  echo "Manifest sudah sama."
  exit 0
fi
git -c user.name='github-actions[bot]' \
    -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
    commit -m "Release portfolio ${rev:0:12}" -m "Source $rev" -m "Image $image"
published=$(git rev-parse HEAD)
git -C "$root" push origin "$published:refs/heads/gitops"
