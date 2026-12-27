import QtQuick
import QtQuick.Dialogs
import beacon

Sayfa {
    id: s
    readonly property var t: Depo.ts
    readonly property bool acik: t?.durum === "acik"
    property bool mesgul: false
    property string giden           // dosya giden cihazın kimliği
    property var hedef: null
    property var sira: []
    onTChanged: sira = Depo.sira(sira, (t?.cihazlar ?? []).map(c => c.id), false)
    ad: "Tailscale"
    sag: Item { width: 46; height: 38; visible: s.t?.var === true && ["acik", "kapali", "aciliyor"].includes(s.t.durum); Kucuk { anchors.centerIn: parent; ad: "Tailscale"; enabled: !s.mesgul; acik: s.acik; onDegisti: v => s.ac(v) } }
    function ac(v) { mesgul = true; Depo.iste({ k: "ts-ac", acik: v }, () => { mesgul = false; Depo.tsOku() }, m => { mesgul = false; Depo.hata(m); Depo.tsOku() }) }
    function gonder(c, l) { if (!l.length || giden) return; giden = c.id; Depo.iste({ k: "ts-gonder", ip: c.ip, l: l }, () => { s.giden = ""; Depo.bilgi((l.length > 1 ? l.length + " dosya " : "Dosya ") + c.ad + " cihazına gitti") }, m => { s.giden = ""; if (m !== "Vazgeçildi.") Depo.hata(m) }) }
    function yol(u) { return decodeURIComponent(u.toString().replace(/^file:\/\//, "")) }
    function ayar(ne, v, id) { Depo.iste({ k: "ts-ayar", ne: ne, v: v, id: id ?? "" }, () => Depo.tsOku()) }
    function os(o) { return ({ linux: "Linux", windows: "Windows", android: "Android", iOS: "iPhone", macOS: "Mac" })[o] ?? o }
    FileDialog { id: sec; title: "Gönderilecek dosyalar"; fileMode: FileDialog.OpenFiles; onAccepted: s.gonder(s.hedef, selectedFiles.map(s.yol)) }
    Bos { visible: s.t?.var === false; ad: "Tailscale kurulu değil"; metin: "Bilgisayarlarını ve sunucularını tek bir özel ağda toplar. Kurmak için: sudo pacman -S tailscale" }
    Bos { visible: s.t?.durum === "yok"; ad: "Tailscale hizmeti çalışmıyor"; metin: "Başlatmak için: sudo systemctl enable --now tailscaled" }
    Bos { visible: s.t?.durum === "giris"; ad: "Giriş gerekiyor"; metin: "Bu bilgisayarın Tailscale oturumu bitmiş."; dugme: s.t?.giris ? "Giriş sayfasını aç" : ""; onTiklandi: Depo.iste({ k: "ac", adres: s.t.giris }) }
    Bos { visible: s.t?.durum === "kapali"; ad: "Tailscale kapalı"; metin: "Özel ağındaki cihazlara ulaşmak için aç."; dugme: s.mesgul ? "Açılıyor…" : "Aç"; onTiklandi: if (!s.mesgul) s.ac(true) }
    Bos { visible: s.t?.durum === "aciliyor"; ad: "Tailscale açılıyor…" }
    Repeater { model: s.acik ? s.t.uyari ?? [] : []; Kutu { required property var modelData; bosluk: 14; Yazi { width: parent.width; text: modelData; color: Tema.vurgu; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone } } }
    Kutu {
        visible: s.acik; aralik: 4
        Item { width: parent.width; height: 28; Yazi { text: s.t?.ben.ad ?? ""; font { pixelSize: 16; weight: Font.Bold } } Yazi { anchors.right: parent.right; text: "Bu bilgisayar"; color: Tema.soluk; font.pixelSize: 13 } }
        Ozellik { ad: "Adres"; deger: s.t?.ben.ip ?? "" }
        Ozellik { ad: "Ad"; deger: s.t?.ben.dns ?? "" }
    }
    Kutu {
        visible: s.acik && (s.t?.gelen ?? 0) > 0
        Item { width: parent.width; height: 38; Yazi { anchors.verticalCenter: parent.verticalCenter; text: s.t?.gelen === 1 ? "Bir dosya bekliyor" : (s.t?.gelen ?? 0) + " dosya bekliyor"; font { pixelSize: 16; weight: Font.Bold } } Dugme { anchors.right: parent.right; asil: true; yazi: "İndirilenler'e al"; onTiklandi: Depo.iste({ k: "ts-al" }, v => { Depo.bilgi("Dosyalar İndirilenler'de"); Depo.iste({ k: "ac", adres: v.klasor }); Depo.tsOku() }) } }
    }
    Repeater {
        model: s.acik ? s.sira : []
        Rectangle {
            id: c
            required property var modelData
            readonly property var m: s.t?.cihazlar.find(x => x.id === modelData) ?? ({ id: "", ad: "", os: "", ip: "", dns: "", acik: false, dosya: false, biter: 0, izlenen: false })
            width: s.ic; height: ck.height + 32; radius: 12; color: Tema.kutu; border { width: birak.containsDrag ? 2 : 0; color: Tema.vurgu }
            DropArea { id: birak; anchors.fill: parent; enabled: c.m.acik && c.m.dosya; keys: ["text/uri-list"]; onDropped: d => { d.accept(Qt.CopyAction); s.gonder(c.m, d.urls.map(s.yol)) } }
            Column {
                id: ck
                x: 18; y: 16; width: parent.width - 36; spacing: 10
                Item { width: parent.width; height: 42
                    Rectangle { width: 10; height: 10; radius: 5; color: c.m.acik ? Tema.iyi : "#5d5a63"; anchors.verticalCenter: parent.verticalCenter }
                    Column { anchors { left: parent.left; leftMargin: 26; right: cd.left; rightMargin: 12; verticalCenter: parent.verticalCenter } spacing: 3
                        Yazi { width: parent.width; text: c.m.ad; font { pixelSize: 16; weight: Font.Bold } }
                        Yazi { width: parent.width; color: Tema.soluk; font.pixelSize: 13; text: s.os(c.m.os) + ", " + (birak.containsDrag ? "bırakınca gönderilir" : s.giden === c.m.id ? "dosya gidiyor…" : !c.m.acik ? "çevrimdışı" + (c.m.son ? ", son görülme " + Depo.gecen(c.m.son) : "") : c.m.yol === "dogrudan" ? "doğrudan bağlı" : c.m.yol === "aktarici" ? "aktarıcı üzerinden, yavaş olabilir" : "çevrimiçi") } }
                    Row { id: cd; anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 8
                        Dugme { visible: s.giden === c.m.id; yazi: "Vazgeç"; onTiklandi: Depo.iste({ k: "ts-vazgec" }) }
                        Dugme { visible: c.m.acik && c.m.dosya && s.giden !== c.m.id; enabled: s.giden === ""; simge: "document-send"; yazi: "Dosya gönder"; onTiklandi: { s.hedef = c.m; sec.open() } }
                        Dugme { simge: c.m.izlenen ? "notifications" : "notifications-disabled"; ad: c.m.izlenen ? "Çevrimdışı olunca haber veriliyor" : "Çevrimdışı olunca haber ver"; onTiklandi: s.ayar("izle", !c.m.izlenen, c.m.id) } } }
                Yazi { readonly property real g: (c.m.biter - Date.now() / 1000) / 86400; visible: c.m.biter > 0 && g < 14; width: parent.width; text: g <= 0 ? "Anahtarının süresi dolmuş, cihazda yeniden giriş yapmak gerekiyor." : "Anahtarı " + Math.max(1, Math.floor(g)) + " gün sonra bitiyor. Bitince bağlantı kesilir."; color: Tema.vurgu; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
                Row { x: 26; spacing: 22; Repeater { model: [c.m.ip, c.m.dns]; Ozellik { required property var modelData; width: Math.min(ol.implicitWidth, 420); sol: 0; deger: modelData ?? ""; Yazi { id: ol; visible: false; text: parent.deger; font.pixelSize: 14 } } } }
                Row { visible: c.m.cikisOlur === true; x: 26; spacing: 12; Kucuk { ad: "İnternete bu cihazdan çık"; acik: c.m.cikis === true; onDegisti: v => Depo.iste({ k: "ts-cikis", ip: v ? c.m.ip : "" }, () => Depo.tsOku()) } Yazi { anchors.verticalCenter: parent.verticalCenter; text: "İnternete bu cihazdan çık"; font.pixelSize: 14 } }
            }
        }
    }
    Yazi { visible: s.acik && !s.t.cihazlar.length; text: "Ağında başka cihaz yok."; color: Tema.soluk; font.pixelSize: 15 }
    Kutu {
        visible: s.t?.var === true; aralik: 4
        Anahtar { ad: "Bağlantı kopunca haber ver"; aciklama: "Beacon kapalıyken de çalışır. Buradan kapattığında haber vermez."; acik: s.t?.ayar.ts_kopma === true; onDegisti: v => s.ayar("kopma", v) }
        Anahtar { ad: "Gelen dosyaları kendiliğinden al"; aciklama: "Dosyalar İndirilenler klasörüne konur ve haber verilir."; acik: s.t?.ayar.ts_al === true; onDegisti: v => s.ayar("al", v) }
    }
}
