#!/usr/bin/env bash
# Build Icarus Verilog 12.0 from the vendored source tarball (offline).
# Generated parser/lexer files are already in the tarball, so only a C++
# compiler and make are needed. Installs to .tools/iverilog by default.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PREFIX="${IVERILOG_PREFIX:-$ROOT/.tools/iverilog}"
SRC_TGZ="$ROOT/third_party/iverilog-12_0-src.tar.gz"
WORK="$ROOT/.tools/iverilog-src"
if [ -x "$PREFIX/bin/iverilog" ] && [ -x "$PREFIX/bin/vvp" ]; then
  echo "iverilog already installed at $PREFIX"
  ver_full="$("$PREFIX/bin/iverilog" -V 2>&1 || true)"
  echo "${ver_full%%$'\n'*}"
  exit 0
fi
[ -s "$SRC_TGZ" ] || { echo "missing vendored source: $SRC_TGZ" >&2; exit 1; }
rm -rf "$WORK" "$PREFIX"
mkdir -p "$WORK" "$PREFIX"
tar xzf "$SRC_TGZ" -C "$WORK"
JOBS="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)"
(
  cd "$WORK"
  ./configure --prefix="$PREFIX" --without-readline > "$ROOT/.tools/iverilog_configure.log" 2>&1
  make -j"$JOBS" > "$ROOT/.tools/iverilog_make.log" 2>&1
  make install > "$ROOT/.tools/iverilog_install.log" 2>&1
)
ver_full="$("$PREFIX/bin/iverilog" -V 2>&1 || true)"
echo "${ver_full%%$'\n'*}"
echo "iverilog_installed $PREFIX"
