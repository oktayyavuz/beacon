#!/usr/bin/env bash
# Beacon'ı görünmez, yalıtılmış bir KWin oturumunda çalıştırır ve verilen adımları uygular.
# Kullanım: oturum.sh <beacon> <dene> <çıktı klasörü> <adımlar.sh> <beacon-sahte>
#   NetworkManager, Bluetooth, Tailscale, sayaç hizmeti, pactl ve bildirimler sahtedir; gerçek ağa ve aygıtlara dokunulmaz.
set -uo pipefail
export BEACON="$(realpath "$1")" DENE="$(realpath "$2")" C="$(realpath -m "$3")" ADIM="$(realpath "$4")" SAHTE="$(realpath "$5")" T="$(dirname "$(realpath "$0")")"
mkdir -p "$C" "$HOME/.cache"; G="$(mktemp -d -p "$HOME/.cache" beacon-deneme.XXXX)" || exit 1; export G; trap 'sleep .4; rm -rf -- "$G"' EXIT
A="${XDG_CONFIG_HOME:-$HOME/.config}"; D="${XDG_DATA_HOME:-$HOME/.local/share}"
export HOME="$G/ev"; export XDG_CACHE_HOME="$HOME/.cache" XDG_DATA_HOME="$HOME/.local/share" XDG_CONFIG_HOME="$HOME/.config" XDG_STATE_HOME="$HOME/.local/state"
mkdir -p "$G"/{calisma,bin} "$XDG_CACHE_HOME" "$XDG_DATA_HOME/dbus-1/services" "$XDG_CONFIG_HOME" "$XDG_STATE_HOME" "$HOME/Inen"; chmod 700 "$G/calisma"
for f in kdeglobals kxkbrc; do [ -f "$A/$f" ] && cp "$A/$f" "$XDG_CONFIG_HOME/"; done; echo 'XDG_DOWNLOAD_DIR="$HOME/Inen"' > "$XDG_CONFIG_HOME/user-dirs.dirs"
# Kurulu düzenin aynısı
mkdir -p "$G/kur/bin" "$G/kur/lib/beacon"; cp "$BEACON" "$G/kur/bin/beacon"; cp "$(dirname "$BEACON")/beacon-hizmet" "$T/../hizmet/beacon-hizmet.service" "$G/kur/lib/beacon/"; export BEACON="$G/kur/bin/beacon"
[ -e "$D/icons" ] && ln -s "$D/icons" "$XDG_DATA_HOME/icons"
for s in org.freedesktop.portal.Desktop org.freedesktop.impl.portal.desktop.kde org.kde.kwalletd6; do printf '[D-BUS Service]\nName=%s\nExec=/bin/false\n' $s > "$XDG_DATA_HOME/dbus-1/services/$s.service"; done
b() { printf '#!/bin/bash\n%s\n' "$2" > "$G/bin/$1"; chmod +x "$G/bin/$1"; }
for k in xdg-open systemsettings rfkill; do b $k "echo \"$k \$*\" >> \"$C/emir.log\""; done
b systemctl "echo \"systemctl \$*\" >> \"$C/emir.log\"; case \"\$*\" in *is-enabled*) [ -e \"$G/bekci\" ];; *enable*--now*) touch \"$G/bekci\";; *disable*) rm -f \"$G/bekci\";; esac"
b notify-send "echo \"bildirim \$*\" >> \"$C/emir.log\"; cat \"$G/basildi\" 2>/dev/null; rm -f \"$G/basildi\"; exit 0"
b pkexec "echo \"pkexec \$*\" >> \"$C/emir.log\"; [ -e \"$G/red\" ] && exit 126; node \"$T/sayac.js\" \"$G/sayac\" \"$C/sayac.log\" >/dev/null 2>&1 & for i in \$(seq 30); do [ -S \"$G/sayac\" ] && exit 0; sleep .05; done"
b pactl "if [ \"\$1\" = set-card-profile ]; then echo \"pactl \$*\" >> \"$C/emir.log\"; echo \$3 > \"$G/profil\"; else P=\$(cat \"$G/profil\" 2>/dev/null || echo a2dp-sink); echo '[{\"name\":\"bluez_card.X\",\"active_profile\":\"'\$P'\",\"properties\":{\"api.bluez5.address\":\"AA:BB:CC:00:00:01\"},\"profiles\":{\"off\":{},\"a2dp-sink\":{\"description\":\"(A2DP Alıcı, çözücü AAC)\",\"priority\":130,\"available\":true},\"a2dp-sink-sbc_xq\":{\"description\":\"(A2DP Alıcı, çözücü SBC-XQ)\",\"priority\":120,\"available\":true},\"headset-head-unit\":{\"description\":\"(HSP/HFP, çözücü MSBC)\",\"priority\":5,\"available\":true}}}]'; fi"
echo Running > "$G/ts"; echo true > "$G/vds"; b tailscale "[ \"\$1\" = status ] || echo \"tailscale \$*\" >> \"$C/emir.log\"
case \"\$1 \$2\" in 'status --json') cat <<X
{\"BackendState\":\"\$(cat $G/ts)\",\"Health\":[],\"Self\":{\"ID\":\"1\",\"HostName\":\"masaustu\",\"DNSName\":\"masaustu.ornek.ts.net.\",\"OS\":\"linux\",\"Online\":true,\"TailscaleIPs\":[\"100.64.0.1\"]},\"Peer\":{\"a\":{\"ID\":\"2\",\"HostName\":\"sunucu\",\"DNSName\":\"sunucu.ornek.ts.net.\",\"OS\":\"windows\",\"Online\":\$(cat $G/vds),\"Active\":true,\"CurAddr\":\"1.2.3.4:1\",\"TaildropTarget\":1,\"ExitNodeOption\":true,\"TailscaleIPs\":[\"100.64.0.2\"],\"LastSeen\":\"2026-12-27T01:00:00Z\"},\"b\":{\"ID\":\"3\",\"HostName\":\"localhost\",\"DNSName\":\"telefon.ornek.ts.net.\",\"OS\":\"android\",\"Online\":false,\"TailscaleIPs\":[\"100.64.0.3\"],\"LastSeen\":\"2026-12-25T01:00:00Z\"}}}
X
;; 'up '*) echo Running > $G/ts;; 'down '*) echo Stopped > $G/ts;; 'file cp') sleep 1;; esac"
cat > "$G/ic.sh" <<'B'
kwin_wayland --virtual --no-lockscreen --width 1440 --height 960 --socket wayland-deneme >"$C/kwin.log" 2>&1 & KW=$!
for i in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/wayland-deneme" ] && break; sleep .05; done
export WAYLAND_DISPLAY=wayland-deneme; dbus-update-activation-environment WAYLAND_DISPLAY QT_QPA_PLATFORM
dbus-daemon --session --nofork --address="unix:path=$G/sistem" >/dev/null 2>&1 & for i in $(seq 50); do [ -S "$G/sistem" ] && break; sleep .05; done
export BEACON_SOKET="$G/sayac" BEACON_TAILSCALE="$G/yok" DBUS_SYSTEM_BUS_ADDRESS="unix:path=$G/sistem"
mkfifo "$G/boru"; "$SAHTE" < "$G/boru" > "$C/sahte.log" 2>&1 & exec 7>"$G/boru"
cek() { rm -f "$C/$1.png"; spectacle -b -n -f -o "$C/$1.png" >/dev/null 2>&1; for i in $(seq 60); do [ -s "$C/$1.png" ] && break; sleep .05; done; }
HATA=0; esit() { if [ "$2" = "$3" ]; then echo "tamam  $1"; else echo "HATA   $1: beklenen '$2', bulunan '$3'"; HATA=1; fi; }
f() { "$DENE" fare "$@"; }; t() { "$DENE" tus "$@"; }; y() { "$DENE" yaz "$1"; }; s() { echo "$*" >&7; }
gor() { for i in $(seq ${3:-40}); do grep -qF -- "$2" "$C/$1.log" 2>/dev/null && { echo var; return; }; sleep .1; done; echo yok; }
: > "$C/emir.log"; : > "$C/sayac.log"; gor sahte hazir >/dev/null
. "$ADIM"
{ exec 7>&-; } 2>/dev/null; pkill -f "$G/sayac" 2>/dev/null; pkill -P $$ 2>/dev/null; exit $HATA
B
export PATH="$G/bin:$PATH" XDG_RUNTIME_DIR="$G/calisma" XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6 QT_NO_XDG_DESKTOP_PORTAL=1 QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 KWIN_WAYLAND_NO_PERMISSION_CHECKS=1
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS XDG_ACTIVATION_TOKEN
timeout ${SURE:-150} dbus-run-session -- bash "$G/ic.sh" 2> >(grep -v "^dbus-daemon" >&2)
