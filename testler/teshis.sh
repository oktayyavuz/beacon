#!/usr/bin/env bash
# Yalıtılmış bir ağı bilerek bozar ve teşhisin doğru nedeni bulduğuna bakar. Karşıda sahte modem ve sahte internet vardır; gerçek ağa çıkılmaz.
# Kullanım: teshis.sh <örnek program: examples/dene>
set -uo pipefail
export T="$(realpath "$1")"; G="$(mktemp -d)"; export G; trap 'rm -rf -- "$G"' EXIT
cat > "$G/net.js" <<'B'
// Modemin arkasındaki dünya: DNS (UDP 53), 443 ve 80. Kip dosyadan okunur.
const d=require("dgram"),n=require("net"),fs=require("fs");const kip=()=>{try{return fs.readFileSync(process.env.G+"/kip","utf8").trim()}catch{return""}};
for(const a of ["1.1.1.1","9.9.9.9","10.9.0.1"]){const s=d.createSocket("udp4");s.on("message",(m,r)=>{const k=kip();if(k=="dns-olu"&&a=="10.9.0.1")return;const t=m.readUInt16BE(m.length-4);const c=Buffer.from([0xc0,12,0,1,0,1,0,0,0,9,0,4,9,9,9,9]);const h=Buffer.from(m);let e=12;while(h[e])e+=h[e]+1;const q=h.subarray(12,e+5);const b=Buffer.alloc(12);m.copy(b,0,0,2);b.writeUInt16BE(0x8180,2);b.writeUInt16BE(1,4);const A=h.readUInt16BE(e+1)==1;b.writeUInt16BE(A?1:0,6);const yanit=()=>s.send(Buffer.concat(A?[b,q,c]:[b,q]),r.port,r.address);k=="dns-yavas"&&a=="10.9.0.1"?setTimeout(yanit,1300):yanit()});s.bind(53,a)}
for(const a of ["1.1.1.1","8.8.8.8","9.9.9.9"])n.createServer(s=>{s.on("error",()=>{});s.end()}).listen(443,a);
n.createServer(s=>{s.on("error",()=>{});s.once("data",()=>s.end(kip()=="giris"?"HTTP/1.1 302 Found\r\nLocation: http://giris.otel.test/\r\nConnection: close\r\n\r\n":"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n"))}).listen(80,"9.9.9.9");
n.createServer(s=>{s.on("error",()=>{});const b=Buffer.alloc(1<<15);const i=setInterval(()=>s.write(b),4);s.on("close",()=>clearInterval(i))}).listen(9000,"9.9.9.9");
B
cat > "$G/ic.sh" <<'B'
R=$(readlink -f /etc/resolv.conf); mount -t tmpfs t /run; if [ -e "$R" ]; then mount --bind "$G/resolv" "$R"; else mkdir -p "$(dirname "$R")"; cp "$G/resolv" "$R"; fi; mount --bind "$G/nss" /etc/nsswitch.conf
ip link set lo up; unshare -n sleep 200 & K=$!; sleep .3; I="nsenter -t $K -n"
ip link add v0 type veth peer name v1; ip link set v1 netns $K; ip addr add 10.9.0.2/24 dev v0; ip link set v0 up; ip route add default via 10.9.0.1; sysctl -qw net.ipv4.ping_group_range='0 0'
$I sh -c 'ip link set lo up; ip addr add 10.9.0.1/24 dev v1; for a in 1.1.1.1 8.8.8.8 9.9.9.9; do ip addr add $a/32 dev lo; done; ip link set v1 up'; $I node "$G/net.js" & sleep .6
H=0; bak() { local o; o="$("$T" teshis 2>&1)"; if grep -qE -- "^=> $2" <<< "$o"; then echo "tamam  $1"; else echo "HATA   $1: '$2' bekleniyordu"; echo "$o"; H=1; fi; }
echo > "$G/kip"; bak "sağlam ağ" "Bağlantında sorun görünmüyor"
echo dns-olu > "$G/kip"; bak "DNS sunucusu ölü" "Sorun DNS'te"
echo dns-yavas > "$G/kip"; bak "DNS sunucusu yavaş" "DNS yavaş"
echo giris > "$G/kip"; bak "otel giriş sayfası" "Ağ giriş istiyor"; echo > "$G/kip"
$I nft 'table ip b { chain c { type filter hook input priority 0; iifname "v1" ip daddr != 10.9.0.0/24 drop; }; }'; bak "modem var, internet yok" "Modem internete çıkamıyor"; $I nft delete table ip b
$I nft 'table ip b { chain c { type filter hook input priority 0; iifname "v1" ip daddr 10.9.0.1 icmp type echo-request drop; }; }'; bak "yankıya cevap vermeyen modem sorun sayılmaz" "Bağlantında sorun görünmüyor"; $I nft delete table ip b
$I nft 'table ip b { chain c { type filter hook input priority 0; iifname "v1" ip daddr 1.1.1.1 icmp type echo-request numgen random mod 10 < 4 drop; }; }'; bak "dışarıda paket kaybı" "Sorun servis sağlayıcıda ya da hatta"; $I nft delete table ip b
$I nft 'table ip b { chain c { type filter hook input priority 0; iifname "v1" icmp type echo-request numgen random mod 10 < 5 drop; }; }'; bak "modeme giden yolda paket kaybı" "Sorun kabloda ya da modemde"; $I nft delete table ip b
node -e 'require("net").connect(9000,"9.9.9.9").on("data",()=>{}).on("error",()=>{})' & N=$!; sleep .5; bak "interneti dolduran program" ".* interneti dolduruyor"; kill $N
$I ip link set v1 down; ip neigh flush dev v0; bak "kablo öbür uçta kopuk" "Sorun modemde"; $I ip link set v1 up
ip route del default 2>/dev/null; bak "adres yok" "Bilgisayar ağa bağlı değil"; kill $K; exit $H
B
echo "nameserver 10.9.0.1" > "$G/resolv"; echo "hosts: files dns" > "$G/nss"
timeout 170 unshare -Urnmpf --mount-proc --kill-child bash "$G/ic.sh" </dev/null
