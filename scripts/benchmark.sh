#!/usr/bin/env bash
set -euo pipefail

echo "=============================================="
echo "  SANTWEB — macOS RAM & CPU Benchmark"
echo "=============================================="

PIDS=$(pgrep -fi "SantWeb|santweb" || true)

if [ -z "$PIDS" ]; then
  echo "SantWeb belum berjalan."
  echo "Jalankan dulu 'npm run tauri dev' atau versi release, lalu jalankan skrip ini lagi."
  exit 1
fi

echo ""
echo "[1] Proses SantWeb yang aktif:"
printf "%-8s %-8s %-10s %s\n" "PID" "CPU(%)" "RAM(MB)" "COMMAND"

TOTAL_RSS_KB=0
TOTAL_CPU=0

while read -r pid cpu rss comm; do
  [ -z "$pid" ] && continue
  if [[ "$comm" == *"benchmark.sh"* ]]; then
    continue
  fi
  ram_mb=$(awk "BEGIN {printf \"%.1f\", $rss / 1024}")
  printf "%-8s %-8s %-10s %s\n" "$pid" "$cpu" "$ram_mb" "$comm"
  TOTAL_RSS_KB=$((TOTAL_RSS_KB + rss))
  TOTAL_CPU=$(awk "BEGIN {printf \"%.1f\", $TOTAL_CPU + $cpu}")
done < <(ps -axo pid=,pcpu=,rss=,comm= | grep -Ei "SantWeb|santweb" | grep -v grep || true)

TOTAL_RAM_MB=$(awk "BEGIN {printf \"%.1f\", $TOTAL_RSS_KB / 1024}")

echo ""
echo "----------------------------------------------"
echo "Total RAM (Proses Utama): ${TOTAL_RAM_MB} MB"
echo "Total CPU (Proses Utama): ${TOTAL_CPU}%"
echo "----------------------------------------------"

WEBKIT_COUNT=$(pgrep -c "com.apple.WebKit" 2>/dev/null || echo "0")
echo ""
echo "Catatan Apple WebKit:"
echo "- Jumlah proses com.apple.WebKit aktif sistem saat ini: ${WEBKIT_COUNT}"
echo "- Untuk angka akurat termasuk child WKWebView, cek Activity Monitor -> ketik 'SantWeb'."
echo "- Untuk build release:"
echo "    npm run tauri build"
echo "    open src-tauri/target/release/bundle/macos/SantWeb.app"
