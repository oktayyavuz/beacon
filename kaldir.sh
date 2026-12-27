#!/usr/bin/env bash
# Beacon'ı kaldırır. Kayıtlı Wi-Fi ağların ve Bluetooth aygıtların sistemindir, onlara dokunmaz.
#   ./kaldir.sh             programı kaldır
#   ./kaldir.sh --hepsi     ayarları da sil
# Sayaç hizmeti kuruluysa o da kaldırılır; bunun için Plasma parolanı sorar.
set -euo pipefail
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; B="$HOME/.local/bin/beacon"
if [ -e /etc/systemd/system/beacon-hizmet.service ]; then
  if [ ! -x "$B" ] || ! "$B" hizmet kaldir; then echo "Sayaç hizmeti kaldırılmadı, bu yüzden Beacon da yerinde bırakıldı. Yeniden dene." >&2; exit 1; fi
fi
systemctl --user disable --now --quiet beacon.service 2>/dev/null || true
rm -f "$B" "$HOME/.local/lib/beacon/beacon-hizmet" "$HOME/.local/lib/beacon/beacon-hizmet.service" "$AYAR/systemd/user/beacon.service" "$VERI/applications/io.github.oktayyavuz.beacon.desktop" "$VERI/icons/hicolor/512x512/apps/beacon.png"
rmdir "$HOME/.local/lib/beacon" 2>/dev/null || true
systemctl --user daemon-reload
if [ "${1:-}" = "--hepsi" ]; then rm -rf -- "$AYAR/beacon"; fi
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Beacon kaldırıldı."
