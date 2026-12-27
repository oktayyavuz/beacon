#!/usr/bin/env bash
# Beacon'ı yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh
# Günlük toplam ve program sınırlama için gereken sayaç hizmeti ayrıca, programın içinden ya da "beacon hizmet kur" ile kurulur.
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.beacon
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; KOMUT="$HOME/.local/bin"; EK="$HOME/.local/lib/beacon"
for a in "$@"; do case "$a" in -h|--yardim|--help) sed -n '2,4p' "$0" | cut -c3-; exit 0 ;; *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;; esac; done
eksik=()
[ -x hazir/beacon ] || command -v cargo >/dev/null || eksik+=("cargo (rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/kirigami QtQuick/Dialogs QtQuick/Shapes; do [ -d "$QML/$m" ] || eksik+=("$m"); done
command -v notify-send >/dev/null || eksik+=("notify-send (libnotify)")
if [ ${#eksik[@]} -gt 0 ]; then echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2; exit 1; fi
if [ -x hazir/beacon ]; then IKILI=hazir; else
  # Derleme proje klasörünün dışında yapılır.
  D="${BEACON_DERLEME:-}"
  if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/beacon-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
  echo "Derleniyor, bir iki dakika sürebilir..."
  CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet --workspace; IKILI="$D/release"
fi
mkdir -p "$KOMUT" "$EK" "$VERI/applications" "$VERI/icons/hicolor/512x512/apps" "$AYAR/systemd/user"
install -m755 "$IKILI/beacon" "$KOMUT/beacon"
install -m755 "$IKILI/beacon-hizmet" "$EK/beacon-hizmet"
install -m644 hizmet/beacon-hizmet.service "$EK/beacon-hizmet.service"
install -m644 simge/beacon.png "$VERI/icons/hicolor/512x512/apps/beacon.png"
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Beacon
GenericName=Ağ paneli
Comment=Hangi program interneti kullanıyor, ağlar, Bluetooth, Tailscale
Exec=$KOMUT/beacon
Icon=beacon
Terminal=false
Categories=Network;Monitor;Qt;KDE;
Keywords=internet;ağ;wifi;wi-fi;bluetooth;kulaklık;tailscale;hız;kota;yavaş;dns;vpn;network;
Actions=neden;

[Desktop Action neden]
Name=İnternet niye yavaş?
Exec=$KOMUT/beacon teshis
D
cat > "$AYAR/systemd/user/beacon.service" <<D
[Unit]
Description=Beacon bağlantı habercisi
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=$KOMUT/beacon bekci
Restart=on-failure
RestartSec=5

[Install]
WantedBy=graphical-session.target
D
systemctl --user daemon-reload
# İlk kurulumda haberci açılır; sonrasında açık olup olmayacağına Beacon'daki ayarlar karar verir.
[ -e "$AYAR/beacon/ayarlar.json" ] || systemctl --user enable --quiet beacon.service
if systemctl --user is-enabled --quiet beacon.service 2>/dev/null; then systemctl --user restart beacon.service; fi
kbuildsycoca6 >/dev/null 2>&1 || true
dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
echo "Beacon kuruldu, menüden açabilirsin."
