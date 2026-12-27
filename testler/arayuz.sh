# oturum.sh ile çalışır: arayüzün baştan sona senaryosu. Koordinatlar 1440x960 ekranda, 1080x760 pencere için.
"$BEACON" 2>"$C/ana.log" & P=$!; sleep 3.5; cek 01-hizmetsiz; esit "hizmet yokken de açılır, haber hizmeti başlar" var "$(gor emir 'enable --now')"
# Sayaç hizmeti
touch "$G/red"; f 535 550 sol; sleep .8; esit "parola penceresinden vazgeçince bir şey bozulmaz" yok "$(gor sayac kural 3)"; rm "$G/red"; f 535 550 sol; sleep 3; cek 02-programlar; esit "sayaç kurulur" var "$(gor emir 'install -Dm755')"
f 800 455 sol; sleep .5; f 797 507 sol; sleep .8; cek 03-yavaslat; esit "yavaşlatma 1 MB/sn ile başlar" var "$(gor sayac '"a":"org.mozilla.firefox","cikan":0,"durdur":false,"inen":1000')"
f 1053 550 sol; sleep .2; sleep .5; esit "başka hız seçilir" var "$(gor sayac '"inen":100,')"
f 1003 507 sol; sleep .7; esit "internet durdurulur" var "$(gor sayac '"durdur":true')"; cek 04-durdu; f 591 507 sol; sleep .6; esit "serbest bırakınca kural kalkar" '{"a":"org.mozilla.firefox","cikan":0,"durdur":false,"inen":0,"k":"kural"}' "$(tail -1 "$C/sayac.log")"
t esc; f 1190 160 sol; sleep .9; cek 05-gunler; f 640 440 sol; sleep .4; cek 06-gun
# Ağlar
t ctrl+2; sleep .8; cek 07-aglar; esit "açılınca ağlar taranır" var "$(gor sahte tarandi)"
f 800 488 sol; sleep .5; cek 08-parola; y yanlisparola; t enter; sleep 1.6; cek 09-yanlis; esit "yanlış parolada soru Plasma'ya gitmez" var "$(gor sahte 'ajan org.freedesktop.NetworkManager.SecretAgent.UserCanceled')"; esit "yanlış parolalı kayıt geride kalmaz" var "$(gor sahte 'silindi Ev')"
t ctrl+a; y dogruparola; t enter; sleep 1.8; esit "doğru parolayla bağlanır" var "$(gor sahte 'baglandi Ev')"; cek 10-bagli
f 800 599 sol; sleep .6; cek 11-ev; f 598 643 sol; sleep .8; cek 12-kare; esit "karekod okunur" "WIFI:T:WPA;S:Ev;P:dogruparola;;" "$(zbarimg -q --raw "$C/12-kare.png")"; t esc; sleep .4; f 771 543 sol; esit "DNS değişir, kayıtlı parola bozulmaz" var "$(gor sahte "guncellendi Ev parola=true dns=1.1.1.1,1.0.0.1")"; sleep .5
sleep .6; cek 12b-dns; f 511 643 sol; esit "bağlıyken bırakılır" var "$(gor sahte 'birakildi wlan0')"; sleep .6
t esc; sleep .3; f 800 540 sol; sleep .6; cek 13-kafe; f 522 613 sol; esit "parolasız ağa bağlanır" var "$(gor sahte 'baglandi Kafe')"; sleep .5
s kablo 0; sleep .9; cek 14-kablosuz; s kablo 1; sleep .5
# Bluetooth
t ctrl+3; sleep .8; cek 15-bt; f 810 284 sol; esit "ses kalitesi değişir" var "$(gor emir 'set-card-profile bluez_card.X a2dp-sink-sbc_xq')"; sleep .3
f 1084 233 sol; esit "takılan kulaklık yeniden bağlanır" var "$(gor sahte 'bt baglan 1' 80)"; s sarj 12; sleep .8
f 1127 371 sol; sleep 4.5; cek 16-bt-sorun; f 1183 488 sol; sleep 1.5; cek 17-arama; esit "arama başlar" var "$(gor sahte 'bt tarama basladi')"
f 1170 541 sol; sleep .8; cek 18-kod; t esc; esit "kodu reddedince eşleşmez" var "$(gor sahte 'bt reddedildi')"; sleep .5; cek 19-red
f 1170 541 sol; sleep .8; f 770 545 sol; esit "kod onaylanınca eşleşir" var "$(gor sahte 'bt eslesti 4')"; esit "eşleşince bağlanır" var "$(gor sahte 'bt baglan 4')"; sleep .6; cek 20-eslesti
# Tailscale
t ctrl+4; sleep 1; f 1192 366 sol; sleep .7; esit "cihaz izlemeye alınır" 2 "$(jq -r '.izlenen[]' "$XDG_CONFIG_HOME/beacon/ayarlar.json")"; f 494 446 sol; esit "çıkış cihazı seçilir" var "$(gor emir 'set --exit-node=100.64.0.2')"
echo deneme > "$HOME/Inen/gönderilecek dosya.txt"; dolphin --new-window "$HOME/Inen" >/dev/null 2>&1 & sleep 4; cek 21-dolphin; f 598 312 :80 bas :80 640 325 :60 900 360 :60 1100 390 :60 1180 400 :900 birak :300 & sleep .9; cek 22-surukle; wait $!; esit "sürüklenen dosya gönderilir" var "$(gor emir 'gönderilecek dosya.txt 100.64.0.2:')"; pkill -f "dolphin --new-window $HOME"; sleep .5
f 1206 154 sol; esit "Tailscale kapatılır" var "$(gor emir 'tailscale down')"; sleep .6; cek 23-kapali; f 800 330 sol; sleep .3; f 829 356 sol; esit "yeniden açılır" var "$(gor emir 'tailscale up')"
# İkinci açılış ve teşhis
"$BEACON" teshis; esit "ikinci açılış yeni pencere açmaz" 1 "$(pgrep -fc "^$BEACON")"; sleep .5; cek 24-teshis; f 829 408 sol; sleep 1.5; cek 25-bakiyor; sleep 7; cek 26-sonuc
t ctrl+q; for i in $(seq 30); do kill -0 $P 2>/dev/null || break; sleep .1; done; kill -0 $P 2>/dev/null; esit "kapanınca süreç biter" 1 $?
# Bekçi
: > "$C/emir.log"; echo true > "$G/vds"; BEACON_ARA=1 BEACON_BEKLE=2 "$BEACON" bekci 2>>"$C/ana.log" & sleep 1.5; echo false > "$G/vds"; esit "izlenen cihaz kopunca haber verir" var "$(gor emir 'sunucu çevrimdışı' 60)"; echo true > "$G/vds"; esit "dönünce haber verir" var "$(gor emir 'sunucu yeniden çevrimiçi' 30)"
echo e > "$G/basildi"; echo Stopped > "$G/ts"; esit "Tailscale kopunca haber verir" var "$(gor emir 'Tailscale bağlantısı koptu' 60)"; esit "bildirimdeki düğme yeniden bağlar" var "$(gor emir 'tailscale up' 30)"
esit "arayüz uyarı vermez" "" "$(grep -v 'propagateSizeHints\|freedesktop.portal\|^$' "$C/ana.log" | sort | uniq -c | head -8)"
