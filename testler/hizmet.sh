#!/usr/bin/env bash
# Sistem hizmetini yönetici yetkisi olmadan, yalıtılmış bir ağda gerçek trafikle dener. Bilgisayarın ağına ve güvenlik duvarına dokunmaz.
# Kullanım: hizmet.sh <beacon-hizmet> <çıktı klasörü>
set -uo pipefail
H="$(realpath "$1")"; C="$(realpath -m "$2")"; mkdir -p "$C"; G="$(mktemp -d)"; export H C G; HATA=0; U=beacondeneme$$
esit() { if [ "$2" = "$3" ]; then echo "tamam  $1"; else echo "HATA   $1: beklenen '$2', bulunan '$3'"; HATA=1; fi; }
arasi() { if [ "${4:-0}" -ge "$2" ] 2>/dev/null && [ "$4" -le "$3" ]; then echo "tamam  $1 ($4)"; else echo "HATA   $1: $2-$3 bekleniyordu, bulunan '$4'"; HATA=1; fi; }
cat > "$G/ic.sh" <<'B'
ip link set lo up; unshare -n sleep 300 & K=$!; sleep .3
ip link add v0 type veth peer name v1; ip link set v1 netns $K; ip addr add 203.0.113.1/24 dev v0; ip addr add 10.9.0.1/24 dev v0; ip link set v0 up
nsenter -t $K -n sh -c 'ip addr add 203.0.113.2/24 dev v1; ip addr add 10.9.0.2/24 dev v1; ip link set v1 up; ip link set lo up'
nsenter -t $K -n node -e 'require("net").createServer(s=>{s.on("error",()=>{});let n=0;s.on("data",d=>n+=d.length);const b=Buffer.alloc(1<<16);const f=()=>{while(s.write(b));};s.on("drain",f);f()}).listen(9000);require("net").createServer(s=>{s.on("error",()=>{});s.resume()}).listen(9001)' &
mkdir -p "$G/veri"; baslat() { "$H" --soket "$G/s" --veri "$G/veri" 2>>"$C/hizmet.log" & P=$!; }
baslat; sleep .5; echo $$ > "$G/hazir"
while [ ! -e "$G/bitti" ]; do
  if [ -e "$G/emir" ]; then e=$(cat "$G/emir"); rm "$G/emir"; case $e in yeniden) kill $P; wait $P; ls "$G/veri" > "$C/dosyalar"; nft list tables > "$C/kalan"; baslat; sleep .5;; sil) nft delete table inet beacon;; esac; echo > "$G/oldu"; fi; sleep .05
done; kill $P; wait $P; kill $(jobs -p) 2>/dev/null
B
cat > "$G/ist.js" <<'B'
// ist.js <al|ver> <adres> <MB|0> <sn>
const [y,a,mb,sn]=process.argv.slice(2);let n=0;const s=require("net").connect(y=="al"?9000:9001,a);const bit=()=>{console.log(Math.round(n/1000));process.exit()};
s.on("error",bit);s.on("close",bit);setTimeout(bit,sn*1000);
if(y=="al")s.on("data",d=>{n+=d.length;if(+mb&&n>=mb*1e6)bit()});else{const b=Buffer.alloc(1<<15);const f=()=>{while(s.write(b));n=s.bytesWritten-s.writableLength};s.on("connect",f);s.on("drain",f)}
B
cat > "$G/sor.js" <<'B'
const s=require("net").connect(process.argv[2]);let b="";s.on("data",d=>{b+=d;if(b.endsWith("\n")){const v=JSON.parse(b);console.log(JSON.stringify(process.argv[4]?eval("v"+process.argv[4])??null:v));process.exit()}});s.write(process.argv[3]+"\n")
B
unshare -Un --map-current-user --keep-caps --kill-child bash "$G/ic.sh" </dev/null >"$C/ic.log" 2>&1 & A=$!
for i in $(seq 60); do [ -s "$G/hazir" ] && break; sleep .1; done; P=$(cat "$G/hazir") || { cat "$C/ic.log" "$C/hizmet.log"; exit 1; }
trap 'touch "$G/bitti"; wait $A 2>/dev/null; rm -rf -- "$G"' EXIT
prog() { local ad=$1; shift; systemd-run --user --scope -q -u "app-$ad-$RANDOM.scope" --slice=app.slice nsenter -t $P -U -n --preserve-credentials node "$G/ist.js" "$@"; }
sor() { node "$G/sor.js" "$G/s" "$1" "${2:-}"; }; emir() { echo $1 > "$G/emir"; while [ ! -e "$G/oldu" ]; do sleep .05; done; rm "$G/oldu"; }
kb() { local v; v=$(sor '{"k":"durum"}' ".programlar['$1']?.[$2]"); echo $(( ${v/null/0} / 1000 )); }

prog $U al 203.0.113.2 30 5 >/dev/null; arasi "30 MB indirme doğru sayılır (KB)" 30000 33000 "$(kb $U 0)"
prog $U ver 203.0.113.2 0 1 > "$G/v"; arasi "gönderme sayılır, %6 içinde" $(( $(cat "$G/v") * 90 / 100 )) $(( $(cat "$G/v") * 106 / 100 )) "$(kb $U 1)"
prog ${U}yerel al 10.9.0.2 20 5 >/dev/null; esit "yerel ağdaki aktarım internet sayılmaz" 0 "$(kb ${U}yerel 0)"
esit "sayaç program adıyla durur" true "$(sor '{"k":"durum"}' ".bugun['$U']?.[0]>=30e6")"
sor "{\"k\":\"kural\",\"a\":\"$U\",\"inen\":2000}" >/dev/null; arasi "2 MB/sn sınır tutar (ilk saniyede bir saniyelik pay peşin, 4 sn, KB)" 8000 11000 "$(prog $U al 203.0.113.2 0 4)"
esit "sınır başka programı etkilemez" 50000 "$(( $(prog ${U}b al 203.0.113.2 50 4) / 50000 * 50000 ))"
sor "{\"k\":\"kural\",\"a\":\"$U\",\"cikan\":1000}" >/dev/null; O=$(kb $U 1); prog $U ver 203.0.113.2 0 4 >/dev/null; arasi "1 MB/sn yükleme sınırı tutar (4 sn, KB)" 3800 5600 $(( $(kb $U 1) - O ))
sor "{\"k\":\"kural\",\"a\":\"$U\"}" >/dev/null; prog $U al 203.0.113.2 0 5 > "$G/v" & sleep 2; sor "{\"k\":\"kural\",\"a\":\"$U\",\"durdur\":true}" >/dev/null; O=$(kb $U 0); sleep 1.5; esit "açık indirme anında durur" "$O" "$(kb $U 0)"; wait $!
esit "yeniden açılan durdurulmuş program bağlanamaz" 0 "$(prog $U al 203.0.113.2 0 2)"; esit "durdurulan program yerel ağa da çıkamaz" 0 "$(prog $U al 10.9.0.2 0 1)"
emir sil; sleep .4; sor '{"k":"durum"}' .uyari >/dev/null; sleep .8; esit "tablo silinirse kural geri kurulur" 0 "$(prog $U al 203.0.113.2 0 2)"
O=$(sor '{"k":"durum"}' ".bugun['$U'][0]"); emir yeniden; esit "yeniden başlayınca günlük toplam kalır" "$O" "$(sor '{"k":"durum"}' ".bugun['$U'][0]")"; esit "kural kalır" '{"cikan":0,"durdur":true,"inen":0}' "$(sor '{"k":"durum"}' ".kurallar['$U']")"
esit "hizmet durunca güvenlik duvarında iz kalmaz" "" "$(cat "$C/kalan")"
sor "{\"k\":\"kural\",\"a\":\"$U\"}" >/dev/null; arasi "devam deyince yine iner" 5000 5400 "$(prog $U al 203.0.113.2 5 4)"
for i in '{"k":"kural","a":"x\" } drop; flush ruleset","durdur":true}' '{"k":"kural","a":"a\nb","durdur":true}' 'bozuk' '{"k":"yok"}' '{"k":"kural"}'; do sor "$i" >/dev/null; done; esit "tuhaf istekler hizmeti bozmaz" true "$(sor '{"k":"durum"}' ".uyari===''")"
sor '{"k":"sil"}' >/dev/null; esit "geçmiş silinir" null "$(sor '{"k":"durum"}' ".bugun['$U']")"
esit "hata yok" "" "$(cat "$C/hizmet.log")"; exit $HATA
