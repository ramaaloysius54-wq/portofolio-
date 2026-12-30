#!/usr/bin/env bash
# Peluncur lokal untuk build native Linux dan Termux.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

install=0
if [[ ${1:-} == --install ]]; then
  install=1
  shift
fi
mode=${1:---run}
case "$mode" in
  --run|--test|--check|--release|--inbox) ;;
  *) echo 'Gunakan bash jalankan.sh [--install] [--run|--test|--check|--release|--inbox [jumlah]]' >&2; exit 2 ;;
esac
if (( $# > 1 )) && [[ $mode != --inbox ]]; then
  echo 'Argumen tambahan tidak dikenal.' >&2
  exit 2
fi

termux=0
if [[ ${PREFIX:-} == */com.termux*/files/usr || -n ${TERMUX_VERSION:-} ]] && command -v pkg >/dev/null; then
  termux=1
  # Batasi beban kompilasi pada ponsel. Nilai dari pengguna tetap diutamakan.
  export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
  case "$PWD/" in
    /storage/*|/sdcard/*|*/storage/downloads/*|*/storage/shared/*)
      echo 'Ekstrak folder proyek di HOME Termux agar build script dapat dieksekusi.' >&2
      exit 1 ;;
  esac
fi

if ! command -v cargo >/dev/null || ! command -v rustc >/dev/null; then
  echo 'Cargo dan rustc harus tersedia. Proyek ini menggunakan Rust 1.92 atau yang lebih baru.' >&2
  if (( termux )); then echo 'Jalankan pkg install rust dahulu.' >&2; fi
  exit 1
fi

probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
find_tools() {
  local compiler archive
  for archive in "${AR:-}" ar llvm-ar; do
    if [[ -n "$archive" ]] && command -v "$archive" >/dev/null; then
      export AR="$archive"
      break
    fi
  done
  [[ -n "${AR:-}" ]] && command -v "$AR" >/dev/null || return 1
  for compiler in "${CC:-}" cc clang gcc; do
    [[ -n "$compiler" ]] && command -v "$compiler" >/dev/null || continue
    if "$compiler" -x c - -o "$probe/link-test" >"$probe/compiler.log" 2>&1 <<'C'
#include <stdlib.h>
int main(void) { return EXIT_SUCCESS; }
C
    then
      export CC="$compiler"
      return 0
    fi
  done
  return 1
}

install_tools() {
  if (( termux )); then
    pkg update -y
    pkg install -y clang make llvm
  elif command -v apt-get >/dev/null && [[ -f /etc/debian_version ]]; then
    local -a as_root=()
    if (( EUID != 0 )); then
      command -v sudo >/dev/null || {
        echo 'Minta admin memasang build-essential dengan apt-get.' >&2
        exit 1
      }
      as_root=(sudo)
    fi
    "${as_root[@]}" apt-get update
    "${as_root[@]}" apt-get install -y build-essential
  else
    echo 'Pasang compiler C, header libc, linker, dan ar melalui pengelola paket sistem.' >&2
    exit 1
  fi
  hash -r
}

if ! find_tools; then
  if (( ! install )); then
    echo 'Toolchain C belum siap. Jalankan bash jalankan.sh --install untuk memasang dependensi.' >&2
    if [[ -s "$probe/compiler.log" ]]; then cat "$probe/compiler.log" >&2; fi
    exit 1
  fi
  install_tools
  if ! find_tools; then
    echo 'Compiler masih gagal menghubungkan program C. Periksa PATH dan paket sistem.' >&2
    if [[ -s "$probe/compiler.log" ]]; then cat "$probe/compiler.log" >&2; fi
    exit 1
  fi
fi

# CC mengatur build SQLite. Cargo memakai pengaturan linker terpisah untuk rustc.
host=$(rustc -vV)
host=${host#*host: }
host=${host%%$'\n'*}
[[ "$host" =~ ^[A-Za-z0-9_.-]+$ ]] || { echo 'Target host Rust tidak terbaca.' >&2; exit 1; }
key="CARGO_TARGET_${host^^}_LINKER"
key=${key//-/_}
key=${key//./_}
if [[ -z "${!key:-}" ]] || ! command -v "${!key}" >/dev/null; then
  export "$key=$CC"
fi
echo 'fn main() {}' | rustc --crate-name linker_probe - -C "linker=${!key}" -o "$probe/rust-link"
printf 'Toolchain siap. Host %s, linker %s, CC %s, AR %s\n' "$host" "${!key}" "$CC" "$AR"
rm -rf "$probe"
trap - EXIT
case "$mode" in
  --check) exit 0 ;;
  --test) exec cargo test --locked ;;
  --release) exec cargo run --locked --release ;;
  --inbox) shift; exec cargo run --locked -- --inbox "$@" ;;
  --run) exec cargo run --locked ;;
esac
