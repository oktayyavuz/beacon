import QtQuick
import org.kde.kirigami as Kirigami
import beacon

Sayfa {
    id: s
    property var adimlar: []
    property var sonuc: null
    property bool bakiyor: false
    signal git(string bolum, string a)
    ad: "İnternet niye yavaş?"
    sag: Dugme { visible: s.sonuc !== null || s.bakiyor; enabled: !s.bakiyor; yazi: s.bakiyor ? "Bakılıyor…" : "Yeniden bak"; onTiklandi: s.bak() }
    function bak() { if (bakiyor) return; bakiyor = true; sonuc = null; adimlar = []; Depo.iste({ k: "teshis" }, v => { s.bakiyor = false; s.sonuc = v }, m => { s.bakiyor = false; Depo.hata(m) }) }
    function yap(e) {
        if (e.k === "wifi-ac") Depo.iste({ k: "wifi", acik: true }, () => s.git("aglar", "")); else if (e.k === "aglar") s.git("aglar", ""); else if (e.k === "ac") Depo.iste({ k: "ac", adres: e.adres }); else if (e.k === "program") s.git("programlar", e.a)
        else if (e.k === "dns") Depo.iste({ k: "dns", kayit: e.kayit, aygit: e.aygit, l: ["1.1.1.1", "1.0.0.1"] }, () => { Depo.bilgi("DNS değişti, yeniden bakılıyor"); s.bak() })
    }
    Connections { target: Depo; function onAdim(v) { const l = s.adimlar.slice(), i = l.findIndex(x => x.k === v.k); if (i < 0) l.push(v); else l[i] = v; s.adimlar = l } }
    Bos { visible: !s.bakiyor && s.sonuc === null && !s.adimlar.length; ad: "Sırayla bakalım"; metin: "Kablo ya da Wi-Fi, modem, internet, DNS, giriş sayfası ve interneti dolduran programlar. Beş saniye kadar sürer."; dugme: "Bak"; onTiklandi: s.bak() }
    Rectangle {
        visible: s.sonuc !== null; width: s.ic; height: sk.height + 44; radius: 12; color: s.sonuc?.iyi ? "#1d2a20" : "#33270f"
        Column { id: sk; x: 24; y: 22; width: parent.width - 48; spacing: 10
            Yazi { width: parent.width; text: s.sonuc?.baslik ?? ""; font { pixelSize: 22; weight: Font.Bold } wrapMode: Text.Wrap; elide: Text.ElideNone }
            Yazi { width: parent.width; text: s.sonuc?.metin ?? ""; color: "#ddd8cf"; font.pixelSize: 15; lineHeight: 1.35; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Dugme { visible: !!s.sonuc?.eylem; asil: true; yazi: s.sonuc?.eylem?.ad ?? ""; onTiklandi: s.yap(s.sonuc.eylem) } }
    }
    Column {
        width: s.ic; spacing: 0
        Repeater { model: s.adimlar
            Item { required property var modelData; width: s.ic; height: 52
                Rectangle { x: 4; anchors.verticalCenter: parent.verticalCenter; width: 26; height: 26; radius: 13; color: ({ tamam: Tema.iyi, uyari: Tema.vurgu, sorun: Tema.hata })[modelData.durum] ?? Tema.ust
                    Kirigami.Icon { anchors.centerIn: parent; width: 16; height: 16; visible: modelData.durum !== "bakiyor"; source: ({ tamam: "checkmark", uyari: "emblem-important", sorun: "window-close" })[modelData.durum] ?? ""; isMask: true; color: "#15130f" }
                    SequentialAnimation on opacity { running: modelData.durum === "bakiyor" && !Tema.duragan; loops: Animation.Infinite; NumberAnimation { to: .35; duration: 450 } NumberAnimation { to: 1; duration: 450 } } }
                Yazi { x: 48; anchors.verticalCenter: parent.verticalCenter; text: modelData.ad; font { pixelSize: 15; weight: Font.DemiBold } }
                Yazi { x: 190; width: parent.width - 200; anchors.verticalCenter: parent.verticalCenter; text: modelData.durum === "bakiyor" ? "Bakılıyor…" : modelData.metin; color: Tema.soluk; font.pixelSize: 15; wrapMode: Text.Wrap; maximumLineCount: 2 } } }
    }
}
