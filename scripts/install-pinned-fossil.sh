#!/usr/bin/env bash
set -euo pipefail

expected_version="2.29 [f3c2b9a29e]"
release_tarball_sha256="d649e406cd1cdc2ce72369d50e0fad86289c7858f546f449cfb2aa1ad8940e44"
release_url="https://fossil-scm.org/home/uv/fossil-linux-x64-20260801193352.tar.gz"
source_commit="85a912d9ab472edc42b626119d210b95f7411833"
source_url="https://github.com/drhsqlite/fossil-mirror/archive/$source_commit.tar.gz"
install_dir="${FOSSIL_INSTALL_DIR:-/usr/local/bin}"

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT

if curl -fsSL --max-time 120 -o "$workdir/fossil.tar.gz" "$release_url"; then
  printf '%s  %s\n' "$release_tarball_sha256" "$workdir/fossil.tar.gz" | sha256sum -c -
  mkdir -p "$workdir/fossil"
  tar -xzf "$workdir/fossil.tar.gz" -C "$workdir/fossil"
  binary="$workdir/fossil/fossil"
else
  printf 'Official Fossil download unavailable; building pinned source from %s\n' \
    "$source_url" >&2
  curl -fsSL --max-time 120 -o "$workdir/fossil-src.tar.gz" "$source_url"
  mkdir -p "$workdir/fossil-src" "$workdir/fossil-build"
  tar -xzf "$workdir/fossil-src.tar.gz" -C "$workdir/fossil-src" --strip-components=1
  (
    cd "$workdir/fossil-build"
    if ! "$workdir/fossil-src/configure" --with-openssl=auto >configure.log 2>&1; then
      cat configure.log
      exit 1
    fi
    if ! make -j"$(nproc)" >make.log 2>&1; then
      tail -200 make.log
      exit 1
    fi
  )
  binary="$workdir/fossil-build/fossil"
fi

if ! "$binary" version | grep -Fq "This is fossil version $expected_version"; then
  "$binary" version >&2
  printf 'unexpected Fossil version; expected %s\n' "$expected_version" >&2
  exit 1
fi

mkdir -p "$install_dir"
if [[ -w "$install_dir" ]]; then
  install -m 0755 "$binary" "$install_dir/fossil"
else
  sudo install -m 0755 "$binary" "$install_dir/fossil"
fi
"$install_dir/fossil" version
