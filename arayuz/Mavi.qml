import QtQuick
import beacon

/* Bluetooth sayfası. */
Sayfa {
    id: s
    property var mesgul: ({})
    property var sorunlar: ({})
    readonly property var b: Depo.bt
    readonly property var esli: (b?.aygitlar ?? []).filter(x => x.esli)
    readonly property var yeni: (b?.aygitlar ?? []).filter(x => !x.esli)
    property bool ariyor: false
    property var sira: []
    onBChanged: sira = Depo.sira(sira, esli.map(x => x.yol), Object.keys(mesgul).length > 0)
    ad: "Bluetooth"
    sag: [ Dugme { simge: "configure"; ad: "Plasma'nın Bluetooth ayarları"; onTiklandi: Depo.iste({ k: "ayarlar", ne: "bt" }) },
        Item { width: 46; height: 38; visible: s.b?.var === true; Kucuk { anchors.centerIn: parent; ad: "Bluetooth"; acik: s.b?.acik === true; onDegisti: v => Depo.iste({ k: "bt-guc", yol: s.b.yol, acik: v }, () => Depo.btOku(), m => { Depo.hata(m); Depo.btOku() }) } } ]
    function koy(o, a, v) { const y = Object.assign({}, s[o]); if (v) y[a] = v; else delete y[a]; s[o] = y }
    function is(istek, a, soz) { koy("mesgul", a.yol, soz); koy("sorunlar", a.yol, ""); Depo.iste(istek, () => { koy("mesgul", a.yol, ""); Depo.btOku() }, m => { koy("mesgul", a.yol, ""); koy("sorunlar", a.yol, m); Depo.btOku() }) }
    function ara(v) { ariyor = v; if (b?.yol && b.acik) Depo.iste({ k: "bt-tara", yol: b.yol, acik: v }, null, m => { s.ariyor = false; Depo.hata(m) }) }
    function kodAdi(k) { return ({ "SBC-XQ": "SBC yüksek", "APTX_HD": "aptX HD", "APTX-HD": "aptX HD", "APTX": "aptX", "MSBC": "Mikrofon", "CVSD": "Mikrofon, eski", "LC3-SWB": "Mikrofon, geniş" })[k] ?? k }
    Timer { interval: 60000; running: s.ariyor; onTriggered: s.ara(false) }
    onVisibleChanged: if (!visible && ariyor) ara(false)
    Bos { visible: Depo.btHata !== "" && s.b === null; ad: "Bluetooth okunamadı"; metin: Depo.btHata; dugme: "Yeniden dene"; onTiklandi: Depo.btOku() }
    Bos { visible: s.b?.var === false; ad: s.b?.hizmet === false ? "Bluetooth hizmeti çalışmıyor" : "Bluetooth bağdaştırıcısı yok"; metin: s.b?.hizmet === false ? "bluez kurulu ve bluetooth.service açık olmalı." : "USB bağdaştırıcı taktıysan birkaç saniye bekle." }
    Bos { visible: s.b?.var === true && !s.b.acik; ad: "Bluetooth kapalı"; dugme: "Aç"; onTiklandi: Depo.iste({ k: "bt-guc", yol: s.b.yol, acik: true }, () => Depo.btOku()) }
    Bos { visible: s.b?.acik === true && !s.esli.length && !s.ariyor; ad: "Eşleşmiş aygıt yok"; metin: "Aygıtını eşleştirme kipine al, sonra ara."; dugme: "Aygıt ara"; onTiklandi: s.ara(true) }
    Repeater {
        model: s.b?.acik ? s.sira : []
        Kutu {
            id: k
            required property var modelData
            readonly property var v: s.esli.find(x => x.yol === modelData) ?? ({ yol: "", ad: "", simge: "", bagli: false, sarj: null, ses: null })
            readonly property string is: s.mesgul[k.v.yol] ?? ""
            property bool unut: false
            Item { width: parent.width; height: 44
                Simge { width: 32; height: 32; ad: k.v.simge || "bluetooth-active"; anchors.verticalCenter: parent.verticalCenter; opacity: k.v.bagli ? 1 : .5 }
                Column { anchors { left: parent.left; leftMargin: 48; right: dg.left; rightMargin: 12; verticalCenter: parent.verticalCenter } spacing: 3
                    Yazi { width: parent.width; text: k.v.ad; font { pixelSize: 16; weight: Font.Bold } }
                    Row { spacing: 8
                        Rectangle { visible: k.v.sarj !== null; width: 34; height: 14; radius: 4; color: Tema.ust; anchors.verticalCenter: parent.verticalCenter; Rectangle { x: 2; y: 2; height: 10; radius: 2.5; width: Math.max(4, 30 * (k.v.sarj ?? 0) / 100); color: k.v.sarj <= 20 ? Tema.hata : Tema.iyi } }
                        Yazi { font.pixelSize: 13; color: k.v.bagli ? Tema.yazi : Tema.soluk; text: k.is || (k.v.bagli ? (k.v.sarj !== null ? "%" + k.v.sarj : "Bağlı") : "Bağlı değil") } } }
                Row { id: dg; anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 8; enabled: k.is === ""
                    Dugme { visible: k.v.bagli; simge: "view-refresh"; ad: "Takıldıysa yeniden bağla"; onTiklandi: s.is({ k: "bt-yenile", a: k.v.yol }, k.v, "Yeniden bağlanıyor…") }
                    Dugme { asil: !k.v.bagli; yazi: k.v.bagli ? "Kes" : "Bağlan"; onTiklandi: k.v.bagli ? s.is({ k: "bt-kes", a: k.v.yol }, k.v, "Kesiliyor…") : s.is({ k: "bt-bagla", a: k.v.yol }, k.v, "Bağlanıyor…") }
                    Dugme { yazi: k.unut ? "Unutulsun" : ""; simge: k.unut ? "" : "edit-delete"; ad: k.unut ? "" : "Unut"; onTiklandi: if (k.unut) s.is({ k: "bt-unut", yol: s.b.yol, a: k.v.yol }, k.v, "Unutuluyor…"); else { k.unut = true; un.restart() } }
                    Timer { id: un; interval: 4000; onTriggered: k.unut = false } } }
            Yazi { visible: !!s.sorunlar[k.v.yol]; width: parent.width; text: s.sorunlar[k.v.yol] ?? ""; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Item { visible: (k.v.ses?.secenek.length ?? 0) > 1; width: parent.width; height: 34
                Yazi { anchors.verticalCenter: parent.verticalCenter; text: "Ses kalitesi"; color: Tema.soluk; font.pixelSize: 14 }
                Item { x: 110; width: Math.min(parent.width - 110, 130 * (k.v.ses?.secenek.length ?? 0)); height: 34; Secenek { width: parent.width; liste: (k.v.ses?.secenek ?? []).map(p => [p.profil, s.kodAdi(p.kod)]); deger: k.v.ses?.etkin; onSecildi: p => Depo.iste({ k: "bt-ses", kart: k.v.ses.kart, profil: p }, () => Depo.btOku()) } } }
            Yazi { visible: (k.v.ses?.secenek.find(p => p.profil === k.v.ses.etkin)?.mik) === true; width: parent.width; text: "Mikrofon açıkken Bluetooth ses kalitesini düşürür. Müzik için soldaki seçeneklerden birine dön."; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
        }
    }
    Kutu {
        visible: s.b?.acik === true && (s.esli.length > 0 || s.ariyor)
        Item { width: parent.width; height: 38; Yazi { anchors.verticalCenter: parent.verticalCenter; text: s.ariyor ? "Aranıyor. Aygıtını eşleştirme kipine al." : "Yeni aygıt"; font { pixelSize: 16; weight: Font.Bold } } Dugme { anchors.right: parent.right; yazi: s.ariyor ? "Durdur" : "Ara"; onTiklandi: s.ara(!s.ariyor) } }
        Repeater { model: s.ariyor || Object.keys(s.mesgul).length ? s.yeni : []
            Column { required property var modelData; width: parent.width; spacing: 4
                Item { width: parent.width; height: 42; Simge { ad: modelData.simge || "bluetooth-active"; anchors.verticalCenter: parent.verticalCenter } Yazi { x: 42; width: parent.width - 180; anchors.verticalCenter: parent.verticalCenter; text: modelData.ad; font.pixelSize: 15 }
                    Dugme { anchors { right: parent.right; verticalCenter: parent.verticalCenter } enabled: !s.mesgul[modelData.yol]; yazi: s.mesgul[modelData.yol] || "Eşleştir"; onTiklandi: s.is({ k: "bt-esles", yol: s.b.yol, a: modelData.yol }, modelData, "Eşleşiyor…") } }
                Yazi { visible: !!s.sorunlar[modelData.yol]; width: parent.width; text: s.sorunlar[modelData.yol] ?? ""; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone } } }
    }
}
