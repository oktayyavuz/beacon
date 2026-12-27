#!/usr/bin/env bash
# NetworkManager ve BlueZ hiç yokken ne dendiğini sınar: içi boş bir veri yoluna bağlanır.   hizmetsiz.sh <dene ikilisi>
set -uo pipefail; K=0
esit() { if [ "$2" = "$3" ]; then echo "tamam  $1"; else echo "HATA   $1: beklenen '$2', bulunan '$3'"; K=1; fi; }
bos() { dbus-run-session -- bash -c 'DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" "$0" "$1" 2>&1' "$@"; }
esit "BlueZ yokken bunu söyler" '{"hizmet":false,"var":false}' "$(bos "$1" bt | jq -cS .)"
esit "NetworkManager yokken bunu söyler" var "$(bos "$1" ag | grep -q 'NetworkManager çalışmıyor' && echo var)"
exit $K
