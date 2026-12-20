#!/usr/bin/env bash
set -euo pipefail
mkdir -p static/fonts
echo "Mengunduh subset WOFF2 Poppins (400, 500, 600, 700) untuk self-hosting..."
curl -fsSL "https://cdn.jsdelivr.net/fontsource/fonts/poppins@latest/latin-400-normal.woff2" -o static/fonts/poppins-400.woff2
curl -fsSL "https://cdn.jsdelivr.net/fontsource/fonts/poppins@latest/latin-500-normal.woff2" -o static/fonts/poppins-500.woff2
curl -fsSL "https://cdn.jsdelivr.net/fontsource/fonts/poppins@latest/latin-600-normal.woff2" -o static/fonts/poppins-600.woff2
curl -fsSL "https://cdn.jsdelivr.net/fontsource/fonts/poppins@latest/latin-700-normal.woff2" -o static/fonts/poppins-700.woff2
echo "Selesai! Font Poppins tersimpan di static/fonts/."
