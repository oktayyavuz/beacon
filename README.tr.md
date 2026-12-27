# Beacon

KDE Plasma 6 için ağ paneli: interneti hangi program kullanıyor, Wi-Fi, Bluetooth ve Tailscale tek pencerede.

[English](README.md)

- **Programlar:** program başına anlık indirme ve yükleme, son iki ayın günlük toplamları. Bir programı yavaşlatabilir ya da internetini kesebilirsin; sen kaldırana kadar öyle kalır.
- **Ağlar:** bağlanma, karekodla paylaşma, unutma, DNS değiştirme (Cloudflare, Google, Quad9), gizli ağlar, VPN'ler. Yanlış parola geride bozuk bir kayıt bırakmaz.
- **Bluetooth:** şarj, ses kalitesi, eşleştirme, takılan kulaklık için yeniden bağlama düğmesi.
- **Tailscale:** kim çevrimiçi, cihazın üstüne bırakarak dosya gönderme, çıkış cihazı, bağlantı ya da izlediğin bir cihaz kopunca bildirim.
- **Niye yavaş?** Kablo ya da Wi-Fi, modem, internet, DNS, giriş sayfası ve interneti dolduran programlara sırayla bakar, sorunu söyler.

## Kurulum

```bash
sudo pacman -S --needed rust qt6-declarative kirigami networkmanager bluez libnotify nftables
./kur.sh
```

Yalnız senin kullanıcına kurulur, `./kaldir.sh` geri alır. Tailscale isteğe bağlı.

### Sayaç hizmeti

Bu hizmet olmadan Beacon yalnız anlık hızı, onu da yalnız TCP için gösterir. Günlük toplam, yavaşlatma ve durdurma için küçük bir sistem hizmeti gerekir; Programlar sayfasından ya da `beacon hizmet kur` ile kurulur. Plasma parolanı bir kez sorar.

Hizmet, nftables'ta kendine ait bir tabloda program başına bayt sayar; adres ve içerik görmez. Ev ağının içindeki ve Tailscale'deki trafik sayılmaz. Her kullanıcı yalnız kendi programlarını görür ve sınırlar. Sınır programın tamamına uygulanır; bunun için Plasma'nın programı başlattığı systemd kapsamı kullanılır. Uçbirimden başlatılanlar o uçbirimden sayılır.

| Komut | |
|---|---|
| `beacon [programlar\|aglar\|bluetooth\|tailscale\|teshis]` | pencereyi o sayfada aç |
| `beacon neden` | "niye yavaş" denetimini uçbirimde yap |
| `beacon hizmet kur` / `kaldir` | sayaç hizmetini kur ya da kaldır |

Ctrl+1–Ctrl+5 sayfa değiştirir, F5 yeniler, Esc açık satırı kapatır.

## Testler

`testler/hepsi.sh` hizmeti yalıtılmış bir ağda gerçek trafikle, teşhisi on bir arızada, arayüzü de sahte NetworkManager, Bluetooth ve Tailscale ile görünmez bir KWin oturumunda dener. Gerçek bağlantılarına dokunmaz.

## Lisans

GPL-3.0-or-later
