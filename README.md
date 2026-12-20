# Portal Resmi SD Negeri 2 Baderan (v1.1)

Website resmi sekolah berbasis **Rust + Axum + SQLx + Askama + PostgreSQL** dengan antarmuka modern **Vuexy Smooth UI** (Poppins, mobile-first, tanpa spinner awal) yang dirancang khusus agar berjalan super cepat dan sangat hemat RAM di **STB HG680P (RAM 2 GB, SD Card 32 GB)** berdampingan dengan SIMBA (Node.js/PM2) dan aaPanel.

## Keunggulan Arsitektur v1.1
- **Hemat Resource Maksimal**: Binary Rust native (~15-30 MB RAM idle), dibatasi `MemoryMax=180M` via `systemd`, pool SQLx kecil (`1-4` koneksi).
- **Zero SPA Bloat**: Publik & Admin sama-sama memakai **Askama SSR** + CSS statis Vuexy (<25 KB) + Vanilla JS modular.
- **Kompresi WebP di Browser Admin + Hapus EXIF di Rust**: Tidak membebani CPU Cortex-A53 HG680P, sekaligus otomatis menghapus metadata GPS/EXIF foto sekolah.
- **Keamanan & Regulasi**: Argon2id OWASP (19 MiB) dengan concurrency semaphore, sanitasi HTML `ammonia`, CSRF token, UU PDP Pasal 25 consent gate untuk data/prestasi anak, serta `X-Accel-Redirect` untuk pusat unduhan PDF.
- **SEO & Pencarian Cepat**: PostgreSQL Full-Text Search (`TSVECTOR` + GIN), auto HTTP 301 lewat `slug_redirects`, JSON-LD `ElementarySchool` & `NewsArticle`, `sitemap.xml`, `robots.txt`, dan `/rss.xml`.

## Langkah Instalasi & Deployment di STB HG680P

### 1. Siapkan Database PostgreSQL Terpisah (Jangan ganggu DB SIMBA)
```bash
sudo -u postgres psql -c "CREATE USER sdn2baderan_web WITH PASSWORD 'GANTI_PASSWORD_KUAT';"
sudo -u postgres psql -c "CREATE DATABASE sdn2baderan_portal OWNER sdn2baderan_web;"
```

### 2. Unduh Font Poppins Lokal & Cross-Compile di PC Pengembangan (Bukan di STB)
```bash
chmod +x ops/*.sh
./ops/fetch-poppins.sh
./ops/build-arm64.sh
```
*(Bila mengembangkan lokal di laptop terlebih dahulu: salin `.env.example` ke `.env`, jalankan `cargo run`, lalu akses `http://127.0.0.1:3060` dan `/admin/login`.)*

### 3. Siapkan Direktori Server di HG680P
```bash
sudo useradd -r -s /usr/sbin/nologin sdn2baderan || true
sudo mkdir -p /opt/sdn2baderan/{releases,shared/config,shared/uploads/public,shared/uploads/protected,shared/logs}
sudo cp .env.example /opt/sdn2baderan/shared/config/app.env
sudo chmod 600 /opt/sdn2baderan/shared/config/app.env
sudo chown -R sdn2baderan:sdn2baderan /opt/sdn2baderan
```
Edit `/opt/sdn2baderan/shared/config/app.env` sesuai password PostgreSQL dan domain sekolah.

### 4. Pasang Systemd, Nginx Microcache (aaPanel), & Deploy Atomik
```bash
sudo cp ops/sdn2baderan.service /etc/systemd/system/sdn2baderan.service
sudo systemctl daemon-reload
sudo systemctl enable sdn2baderan
sudo ./ops/deploy.sh 2026-12-20_001 ./sdn2baderan-portal ./static
```
Pasang konfigurasi `ops/nginx-sdn2baderan.conf` melalui aaPanel dan tambahkan baris `proxy_cache_path` di `/dev/shm` pada blok `http {}` Nginx.

### 5. Jadwalkan Backup Harian Off-Device (`rclone`)
Konfigurasikan `rclone config` (mis. remote `gdrive`), lalu tambahkan ke crontab root:
```cron
0 2 * * * /opt/sdn2baderan/ops/backup-rclone.sh >> /var/log/sdn2-backup.log 2>&1
```
