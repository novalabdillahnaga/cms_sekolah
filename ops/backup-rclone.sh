#!/usr/bin/env bash
set -euo pipefail

# Jadwalkan via cron harian pukul 02.00 WIB:
# 0 2 * * * /opt/sdn2baderan/ops/backup-rclone.sh >> /var/log/sdn2-backup.log 2>&1

DATE_TAG="$(date +%Y%m%d_%H%M)"
TMP_DIR="/dev/shm/sdn2_backup_${DATE_TAG}"
REMOTE="gdrive:Backup_SDN2_Baderan"
DB_NAME="sdn2baderan_portal"

mkdir -p "${TMP_DIR}"
trap 'rm -rf "${TMP_DIR}"' EXIT

echo "[$(date)] Memulai pg_dump database ${DB_NAME}..."
sudo -u postgres pg_dump -Fc "${DB_NAME}" -f "${TMP_DIR}/${DB_NAME}_${DATE_TAG}.dump"

echo "[$(date)] Mengunggah dump DB ke ${REMOTE}/db/..."
rclone copy "${TMP_DIR}/${DB_NAME}_${DATE_TAG}.dump" "${REMOTE}/db/"

echo "[$(date)] Sinkronisasi media uploads ke ${REMOTE}/uploads/..."
rclone sync /opt/sdn2baderan/shared/uploads "${REMOTE}/uploads/" --transfers 2 --checkers 4

# Catat status backup terakhir ke database
sudo -u postgres psql -d "${DB_NAME}" -c "INSERT INTO site_settings(key, value, updated_at) VALUES ('last_backup_at', '$(date '+%d %b %Y %H:%M WIB')', NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();"
echo "[$(date)] Backup selesai."
