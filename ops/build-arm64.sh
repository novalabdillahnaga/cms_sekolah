#!/usr/bin/env bash
set -euo pipefail
# Jalankan di PC/Laptop pengembangan (bukan di STB HG680P)
# Prasyarat: cargo install cross  (dengan Docker aktif)
# Atau: rustup target add aarch64-unknown-linux-musl

if command -v cross >/dev/null 2>&1; then
  echo "Building static ARM64 binary via cross (aarch64-unknown-linux-musl)..."
  cross build --release --target aarch64-unknown-linux-musl
  echo "Binary siap: target/aarch64-unknown-linux-musl/release/sdn2baderan-portal"
else
  echo "Building native release binary..."
  cargo build --release
  echo "Binary siap: target/release/sdn2baderan-portal"
fi
