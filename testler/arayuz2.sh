# oturum.sh ile çalışır: vazgeçme, gizli ağ, unutma, VPN, kapalı ve boş durumlar.
A='asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi asagi'
"$BEACON" aglar 2>"$C/ana.log" & P=$!; sleep 3; f 800 591 sol; sleep .5; cek 01-kurum; t esc; sleep .3
f 800 643 sol; sleep .5; y uzunparola; t enter; sleep .8; cek 02-bekliyor; esit "yanıtsız ağa bağlanmayı dener" var "$(gor sahte 'baglaniyor Yavaş')"
f 524 688 sol; esit "vazgeçince kayıt geride kalmaz" var "$(gor sahte 'silindi Yavaş')"; sleep .6; cek 03-vazgecti; t esc; sleep .4
f 503 699 sol; sleep .5; y Saklı; t enter; sleep .2; y gizliparola; cek 04-gizli; t enter; esit "gizli ağ eklenir" var "$(gor sahte 'eklendi Saklı wpa-psk')"; sleep 1.5; cek 05-gizli
t ctrl+a; y dogruparola; t enter; esit "doğru parolayla gizli ağa bağlanır" var "$(gor sahte 'baglandi Saklı')"; sleep .6
f 800 600 :50 $A :800; cek 06-alt; f 1192 801 sol; esit "VPN açılır" var "$(gor sahte 'baglandi İş VPN' 15)"; sleep .5; cek 07-vpn; f 800 685 sol; sleep .6; f 800 600 :50 $A :800; cek 08-kayitli
s kablo 0; sleep .4; t ctrl+1; t ctrl+2; f 800 300 :50 yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari yukari :700; f 1192 322 sol; esit "Wi-Fi kapanır" var "$(gor sahte 'wifi false' 15)"; sleep .5; cek 09-wifi-kapali
t ctrl+3; sleep .5; f 1183 236 sol; sleep .6; cek 10-bt-unut; f 1165 236 sol; esit "aygıt unutulur" var "$(gor sahte 'bt unutuldu' 15)"; sleep .5; f 1185 155 sol; sleep .8; cek 11-bt-kapali
kill -0 $P 2>/dev/null; esit "program ayakta" 0 $?; esit "arayüz uyarı vermez" "" "$(grep -v 'propagateSizeHints\|freedesktop.portal\|^$' "$C/ana.log" | sort | uniq -c | head -8)"
