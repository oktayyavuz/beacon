#!/usr/bin/env bash
# Bütün testler: çekirdek, sayaç hizmeti (yalıtılmış ağda gerçek trafikle), teşhis (bozuk ağlarda) ve görünmez oturumda arayüz.
#   hepsi.sh <derleme klasörü> <dene aracı> <çıktı klasörü>
set -uo pipefail
B="$(dirname "$(realpath "$0")")"; export CARGO_TARGET_DIR="$(realpath "$1")"; D="$(realpath "$2")"; C="$(realpath -m "$3")"; R="$CARGO_TARGET_DIR/release"; K=0; mkdir -p "$C"
(cd "$B/sahte" && cargo build --release --quiet) && (cd "$B/.." && cargo build --release --quiet -p beacon-cekirdek --examples --config 'profile.release.lto=false') || exit 1
(cd "$B/.." && cargo test --release --quiet --workspace --config 'profile.release.lto=false' 2>&1 | grep -E '^test result|FAILED|panicked|^error'; exit ${PIPESTATUS[0]}) || K=1
echo "== hizmet"; "$B/hizmet.sh" "$R/beacon-hizmet" "$C/hizmet" || K=1
echo "== hizmetsiz"; "$B/hizmetsiz.sh" "$R/examples/dene" || K=1
echo "== teşhis"; "$B/teshis.sh" "$R/examples/dene" || K=1
for a in arayuz arayuz2; do echo "== $a"; SURE=200 "$B/oturum.sh" "$R/beacon" "$D" "$C/$a" "$B/$a.sh" "$R/beacon-sahte" || K=1; done
[ $K = 0 ] && echo "Hepsi geçti." || echo "Geçmeyen test var."; exit $K
