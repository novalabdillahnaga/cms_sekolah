#!/usr/bin/env bash
set -euo pipefail

RELEASE_ID="${1:-$(date +%Y-%m-%d_%H%M%S)}"
BASE_DIR="/opt/sdn2baderan"
RELEASE_DIR="${BASE_DIR}/releases/${RELEASE_ID}"
BINARY_SRC="${2:-./sdn2baderan-portal}"
STATIC_SRC="${3:-./static}"

echo "[1/5] Menyiapkan direktori release: ${RELEASE_DIR}"
mkdir -p "${RELEASE_DIR}"
cp "${BINARY_SRC}" "${RELEASE_DIR}/sdn2baderan-portal"
cp -r "${STATIC_SRC}" "${RELEASE_DIR}/static"
chmod +x "${RELEASE_DIR}/sdn2baderan-portal"
chown -R sdn2baderan:sdn2baderan "${RELEASE_DIR}"

echo "[2/5] Menyimpan jejak release sebelumnya untuk rollback cepat"
PREV_LINK=""
if [ -L "${BASE_DIR}/current" ]; then
  PREV_LINK="$(readlink -f "${BASE_DIR}/current")"
fi

echo "[3/5] Mengganti symlink current secara atomik"
ln -sfn "${RELEASE_DIR}" "${BASE_DIR}/current"

echo "[4/5] Me-restart service systemd"
systemctl restart sdn2baderan
sleep 2

echo "[5/5] Verifikasi healthcheck"
if curl -fsS http://127.0.0.1:3060/health/ready > /dev/null; then
  echo "Deploy SUKSES! Release aktif: ${RELEASE_ID}"
else
  echo "Healthcheck GAGAL! Melakukan rollback otomatis..."
  if [ -n "${PREV_LINK}" ]; then
    ln -sfn "${PREV_LINK}" "${BASE_DIR}/current"
    systemctl restart sdn2baderan
  fi
  exit 1
fi
