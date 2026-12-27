import QtQuick
import beacon

Sayfa {
    id: s
    property string acik            // açık satırın adı
    property string bekleyen        // bağlanılan ağın adı
    property string sorun
    property bool gizliAc: false
    readonly property var a: Depo.ag
    readonly property var w: a?.wifi ?? null
    signal paylas(string kayit)
    signal odak
    property string parola
    property var sira: []
    function no(x) { return x.ad + "\n" + x.guvenlik }
    readonly property var tablo: { const o = {}; for (const x of a?.aglar ?? []) o[no(x)] = x; return o }
    onAChanged: sira = Depo.sira(sira, (a?.aglar ?? []).map(no), acik !== "")
    onAcikChanged: { parola = ""; if (acik === "") sira = Depo.sira(sira, (a?.aglar ?? []).map(no), false) }
    ad: "Ağlar"
    sag: [
        Dugme { visible: s.w !== null && s.a?.wifiAcik === true; simge: "view-refresh"; ad: "Yeniden tara"; onTiklandi: Depo.iste({ k: "wifi-tara", aygit: s.w.yol }) },
        Dugme { simge: "configure"; ad: "Plasma'nın ağ ayarları"; onTiklandi: Depo.iste({ k: "ayarlar", ne: "ag" }) }
    ]
    function tara() { if (w && a.wifiAcik) Depo.iste({ k: "wifi-tara", aygit: w.yol }, null, () => {}) }
    function baglan(istek, ad) {
        bekleyen = ad; sorun = ""; Depo.iste(istek, () => { s.bekleyen = ""; s.acik = ""; s.gizliAc = false; Depo.bilgi(ad + " ağına bağlandın"); Depo.agOku() }, m => { s.bekleyen = ""; if (m !== "Vazgeçildi.") { s.sorun = m; s.odak() } Depo.agOku() })
    }
    onSorunChanged: if (sorun) Qt.callLater(odagaKay)
    function dnsAdi(l) { const k = JSON.stringify(l ?? []); return k.includes("1.1.1.1") ? "cf" : k.includes("8.8.8.8") ? "g" : k.includes("9.9.9.9") ? "q" : "oto" }
    function dns(kayit, aygit, k) { Depo.iste({ k: "dns", kayit: kayit, aygit: aygit, l: ({ oto: [], cf: ["1.1.1.1", "1.0.0.1"], g: ["8.8.8.8", "8.8.4.4"], q: ["9.9.9.9", "149.112.112.112"] })[k] }, () => { Depo.bilgi("DNS değişti"); Depo.agOku() }) }
    component Ayrinti: Column {
        property var h
        width: parent.width; spacing: 4
        Ozellik { ad: "Adres"; deger: h?.ip ?? "" }
        Ozellik { ad: "Modem"; deger: h?.gecit ?? "" }
        Item { visible: !!h?.kayit; width: parent.width; height: 40; Yazi { anchors.verticalCenter: parent.verticalCenter; text: "DNS"; color: Tema.soluk; font.pixelSize: 14 } Item { x: 130; y: 4; width: Math.min(520, parent.width - 130); height: 32; Secenek { width: parent.width; boy: 32; liste: [["oto", "Modeminki"], ["cf", "Cloudflare"], ["g", "Google"], ["q", "Quad9"]]; deger: s.dnsAdi(h?.dns); onSecildi: k => s.dns(h.kayit, h.yol, k) } } }
    }
    Bos { visible: s.a === null && Depo.agHata !== ""; ad: "Ağ bilgisi okunamadı"; metin: Depo.agHata; dugme: "Yeniden dene"; onTiklandi: Depo.agOku() }
    Repeater {
        model: s.a?.kablo.length ?? 0
        Kutu {
            required property int index
            readonly property var modelData: s.a?.kablo[index] ?? ({ durum: 0, takili: false, hiz: 0, yol: "" })
            Item { width: parent.width; height: 40
                Simge { ad: modelData.durum === 100 ? "network-wired-activated" : "network-wired-disconnected"; anchors.verticalCenter: parent.verticalCenter }
                Column { x: 42; anchors.verticalCenter: parent.verticalCenter; spacing: 2; Yazi { text: "Kablo"; font { pixelSize: 16; weight: Font.Bold } } Yazi { text: modelData.durum === 100 ? "Bağlı" + (modelData.hiz ? ", " + (modelData.hiz >= 1000 ? modelData.hiz / 1000 + " Gb/sn" : modelData.hiz + " Mb/sn") : "") : modelData.durum >= 40 && modelData.durum < 100 ? "Bağlanıyor…" : modelData.takili ? "Takılı, bağlı değil" : "Takılı değil"; color: Tema.soluk; font.pixelSize: 13 } }
                Dugme { visible: modelData.durum === 100; anchors { right: parent.right; verticalCenter: parent.verticalCenter } yazi: "Kes"; onTiklandi: Depo.iste({ k: "ag-birak", aygit: modelData.yol }) }
                Dugme { visible: modelData.takili && modelData.durum === 30; anchors { right: parent.right; verticalCenter: parent.verticalCenter } asil: true; yazi: "Bağlan"; onTiklandi: Depo.iste({ k: "ag-ac", kayit: modelData.kayit || "/", aygit: modelData.yol }, () => Depo.agOku()) } }
            Ayrinti { visible: modelData.durum === 100; h: modelData }
        }
    }
    Kutu {
        visible: s.w !== null
        Item { width: parent.width; height: 40
            Simge { ad: s.a?.wifiAcik ? "network-wireless" : "network-wireless-off"; anchors.verticalCenter: parent.verticalCenter }
            Column { x: 42; anchors.verticalCenter: parent.verticalCenter; spacing: 2; Yazi { text: "Wi-Fi"; font { pixelSize: 16; weight: Font.Bold } } Yazi { color: Tema.soluk; font.pixelSize: 13; text: s.a?.donanim === false ? "Bilgisayarın düğmesinden kapatılmış" : !s.a?.wifiAcik ? "Kapalı" : s.w?.durum === 100 ? (s.a.aglar.find(x => x.bagli)?.ad ?? (s.w?.baglanti || "Bağlı")) + (s.w.hiz ? ", " + s.w.hiz + " Mb/sn" : "") : s.w?.durum >= 40 ? "Bağlanıyor…" : "Bağlı değil" } }
            Kucuk { anchors { right: parent.right; verticalCenter: parent.verticalCenter } ad: "Wi-Fi"; enabled: s.a?.donanim !== false; acik: s.a?.wifiAcik === true; onDegisti: v => Depo.iste({ k: "wifi", acik: v }, () => { Depo.agOku(); ara.restart() }) } }
        Ayrinti { visible: s.a?.wifiAcik === true && s.w?.durum === 100; h: s.w ?? ({}) }
        Timer { id: ara; interval: 2500; onTriggered: s.tara() }
        Yazi { visible: s.a?.wifiAcik === true && !s.a.aglar.length; text: "Yakında ağ aranıyor…"; color: Tema.soluk; font.pixelSize: 14 }
        Column {
            visible: s.a?.wifiAcik === true; width: parent.width; spacing: 2
            Repeater {
                model: s.sira
                Rectangle {
                    id: r
                    required property var modelData
                    readonly property string no: modelData
                    readonly property var v: s.tablo[modelData] ?? ({ ad: "", guvenlik: "acik", guc: 0, bagli: false, baglaniyor: false, bant: "", yol: "" })
                    readonly property bool acik: s.acik === no
                    readonly property bool mesgul: s.bekleyen === v.ad && v.ad !== ""
                    readonly property bool elle: !v.kayit && (v.guvenlik === "kurumsal" || v.guvenlik === "wep")   // Plasma ayarlarından eklenir
                    readonly property bool sorulur: !elle && !r.v.kayit && r.v.guvenlik !== "acik" || s.sorun.startsWith("Parola") && !v.bagli
                    function dene() { if (r.v.kayit && !s.parola) s.baglan({ k: "ag-ac", kayit: r.v.kayit, aygit: s.w.yol }, r.v.ad); else if (r.v.kayit) s.baglan({ k: "ag-ac", kayit: r.v.kayit, aygit: s.w.yol, parola: s.parola }, r.v.ad); else s.baglan({ k: "ag-baglan", aygit: s.w.yol, nokta: r.v.yol, ad: r.v.ad, guvenlik: r.v.guvenlik, parola: s.parola }, r.v.ad) }
                    Connections { target: s; function onOdak() { if (r.acik && par.visible) { par.giris.forceActiveFocus(); par.giris.selectAll() } } }
                    function bas() { s.sorun = ""; s.acik = acik ? "" : no; if (s.acik && sorulur) par.giris.forceActiveFocus() }
                    x: -8; width: parent.width + 16; height: 50 + (acik ? ic.height + 14 : 0); radius: 8; color: acik ? Tema.ust : wf.containsMouse || activeFocus ? "#0fffffff" : "transparent"; clip: true; activeFocusOnTab: true
                    Accessible.role: Accessible.Button; Accessible.name: r.v.ad; Accessible.onPressAction: bas()
                    Keys.onReturnPressed: bas()
                    MouseArea { id: wf; width: parent.width; height: 50; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: r.bas() }
                    Simge { x: 8; y: 12; ad: "network-wireless-" + (r.v.guc > 80 ? 100 : r.v.guc > 60 ? 80 : r.v.guc > 40 ? 60 : r.v.guc > 20 ? 40 : 20) + (r.v.guvenlik === "acik" ? "" : "-locked") }
                    Yazi { x: 48; y: 25 - height / 2; width: parent.width - 260; text: r.v.ad; font { pixelSize: 15; weight: r.v.bagli ? Font.Bold : Font.Medium } }
                    Yazi { anchors { right: parent.right; rightMargin: 16 } y: 25 - height / 2; font.pixelSize: 13; color: r.v.bagli ? Tema.iyi : Tema.soluk; text: s.bekleyen === r.v.ad || r.v.baglaniyor ? "Bağlanıyor…" : r.v.bagli ? "Bağlı" : r.v.kayit ? "Kayıtlı" : r.v.guvenlik === "acik" ? "Parolasız" : r.v.bant }
                    Column {
                        id: ic
                        visible: r.acik; x: 48; y: 50; width: parent.width - 64; spacing: 10
                        readonly property var kay: s.a?.kayitli.find(k => k.yol === r.v.kayit) ?? null
                        Alan { id: par; visible: r.sorulur; width: Math.min(380, parent.width); gizli: true; ornek: r.v.kayit ? "Yeni parola" : "Ağın parolası"; yazi: s.parola; onYaziChanged: if (r.acik) s.parola = yazi; onOnayla: if (!r.v.bagli && !s.bekleyen) r.dene() }
                        Yazi { visible: s.sorun !== ""; width: parent.width; text: s.sorun; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
                        Yazi { visible: r.v.guvenlik === "acik" && !r.v.bagli; width: parent.width; text: "Bu ağ şifresiz; yakındaki biri şifrelenmemiş trafiğini görebilir."; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
                        Yazi { visible: r.elle; width: parent.width; text: r.v.guvenlik === "wep" ? "Bu ağ eski WEP şifresini kullanıyor. Birkaç dakikada kırılabilir; yine de bağlanacaksan Plasma'nın ağ ayarlarından ekle." : "Bu ağ kullanıcı adı ya da sertifika istiyor. Plasma'nın ağ ayarlarından ekle, sonra buradan bağlanabilirsin."; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
                        Row { spacing: 8
                            Dugme { visible: r.elle; yazi: "Ağ ayarlarını aç"; onTiklandi: Depo.iste({ k: "ayarlar", ne: "ag" }) }
                            Dugme { visible: !r.elle && !r.v.bagli && s.bekleyen === ""; asil: true; yazi: "Bağlan"; enabled: !r.sorulur || s.parola.length >= 8; onTiklandi: r.dene() }
                            Dugme { visible: r.mesgul; yazi: "Vazgeç"; onTiklandi: Depo.iste({ k: "ag-vazgec" }) }
                            Dugme { visible: r.v.bagli; yazi: "Kes"; onTiklandi: Depo.iste({ k: "ag-birak", aygit: s.w.yol }) }
                            Dugme { visible: !!r.v.kayit && !r.mesgul; simge: "view-barcode-qr"; yazi: "Paylaş"; onTiklandi: s.paylas(r.v.kayit) }
                            Dugme { visible: !!r.v.kayit && !r.mesgul; yazi: "Unut"; onTiklandi: Depo.iste({ k: "ag-unut", kayit: r.v.kayit }, () => { Depo.bilgi(r.v.ad + " unutuldu"); Depo.agOku() }) } }
                        Anahtar { visible: ic.kay !== null && !r.mesgul; width: Math.min(380, parent.width); ad: "Kendiliğinden bağlan"; acik: ic.kay?.kendi === true; onDegisti: v => Depo.iste({ k: "ag-kendi", kayit: r.v.kayit, acik: v }, () => Depo.agOku()) }
                    }
                }
            }
        }
        Dugme { visible: s.a?.wifiAcik === true && !s.gizliAc; yazi: "Gizli ağ ekle"; onTiklandi: { s.gizliAc = true; s.sorun = ""; gad.yazi = ""; gpar.yazi = ""; gad.giris.forceActiveFocus() } }
        Column {
            visible: s.gizliAc && s.a?.wifiAcik === true; width: Math.min(380, parent.width); spacing: 10
            Alan { id: gad; width: parent.width; ad: "Ağın adı"; onOnayla: gpar.giris.forceActiveFocus() }
            Alan { id: gpar; width: parent.width; ad: "Parola"; ornek: "Parolasızsa boş bırak"; gizli: true; onOnayla: if (gb.enabled) gb.tiklandi() }
            Yazi { visible: s.sorun !== "" && s.acik === ""; width: parent.width; text: s.sorun; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Row { spacing: 8; Dugme { id: gb; asil: true; enabled: gad.yazi !== "" && s.bekleyen === ""; yazi: s.bekleyen !== "" && s.bekleyen === gad.yazi ? "Bağlanıyor…" : "Bağlan"; onTiklandi: s.baglan({ k: "ag-baglan", aygit: s.w.yol, nokta: "", ad: gad.yazi, guvenlik: gpar.yazi ? "parola" : "acik", parola: gpar.yazi, gizli: true }, gad.yazi) } Dugme { yazi: "Vazgeç"; onTiklandi: { s.gizliAc = false; Depo.iste({ k: "ag-vazgec" }) } } }
        }
    }
    Kutu {
        id: ky
        readonly property var l: (s.a?.kayitli ?? []).filter(k => !s.a.aglar.some(x => x.kayit === k.yol))
        property bool acik: false
        visible: l.length > 0
        Item { width: parent.width; height: 30; Yazi { anchors.verticalCenter: parent.verticalCenter; text: "Kayıtlı ağlar"; font { pixelSize: 16; weight: Font.Bold } } Yazi { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: ky.acik ? "Gizle" : ky.l.length + " ağ"; color: Tema.soluk; font.pixelSize: 14 } MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: ky.acik = !ky.acik } }
        Repeater { model: ky.acik ? ky.l : []
            Item { required property var modelData; width: parent.width; height: 40
                Column { anchors.verticalCenter: parent.verticalCenter; spacing: 2; Yazi { text: modelData.ad; font.pixelSize: 15 } Yazi { text: modelData.yol === s.w?.kayit && s.w?.durum === 100 ? "Bağlı" : modelData.son ? "Son bağlantı " + Depo.gecen(modelData.son) : "Hiç bağlanılmamış"; color: Tema.soluk; font.pixelSize: 13 } }
                Row { anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 8; Dugme { simge: "view-barcode-qr"; ad: "Karekodla paylaş"; onTiklandi: s.paylas(modelData.yol) } Dugme { yazi: "Unut"; onTiklandi: Depo.iste({ k: "ag-unut", kayit: modelData.yol }, () => { Depo.bilgi(modelData.ad + " unutuldu"); Depo.agOku() }) } } } }
    }
    Kutu {
        visible: (s.a?.vpn.length ?? 0) > 0
        Yazi { text: "VPN"; font { pixelSize: 16; weight: Font.Bold } }
        Repeater { model: s.a?.vpn ?? []
            Item { required property var modelData; width: parent.width; height: 40
                Column { anchors.verticalCenter: parent.verticalCenter; spacing: 2; Yazi { text: modelData.ad; font.pixelSize: 15 } Yazi { text: modelData.durum === 2 ? "Bağlı" : modelData.durum === 1 ? "Bağlanıyor…" : modelData.tur; color: modelData.durum === 2 ? Tema.iyi : Tema.soluk; font.pixelSize: 13 } }
                Kucuk { anchors { right: parent.right; verticalCenter: parent.verticalCenter } ad: modelData.ad; acik: modelData.durum > 0; onDegisti: v => Depo.iste(v ? { k: "ag-ac", kayit: modelData.yol, aygit: "" } : { k: "ag-kes", etkin: modelData.etkin }, () => Depo.agOku(), m => { Depo.hata(m); Depo.agOku() }) } } }
    }
}
