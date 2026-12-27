import QtQuick
import beacon

Sayfa {
    id: s
    property string kip: "simdi"
    property string acik
    property var gunler: null
    property int gun: 0
    property bool kuruyor: false
    readonly property var t: Depo.trafik
    property var sira: []
    readonly property var tablo: { const o = {}; for (const p of t?.programlar ?? []) o[p.a] = p; return o }
    // Bir satır açıkken ya da fare listenin üstündeyken sıra değişmez; düğme parmağın altından kaçmaz.
    property int okuma: 0           // ilk iki okumada hız belli değildir
    onTChanged: { okuma = t?.ilk ? 0 : okuma + 1; sira = Depo.sira(sira, (t?.programlar ?? []).map(p => p.a), okuma > 2 && (acik !== "" || uz.hovered)) }
    ad: "Programlar"
    sag: Secenek { visible: s.t?.hizmet === true; boy: 38; liste: [["simdi", "Şimdi"], ["gunler", "Günler"]]; deger: s.kip; onSecildi: k => { s.kip = k; s.yukari(); if (k === "gunler") s.gunOku() } }
    function gunOku() { Depo.iste({ k: "gunler" }, v => { s.gunler = v.gunler.reverse(); s.gun = 0 }) }
    function kur() { kuruyor = true; Depo.iste({ k: "hizmet-kur" }, () => { kuruyor = false; Depo.bilgi("Sayaç hizmeti çalışıyor"); Depo.trafikOku() }, m => { kuruyor = false; if (m !== "Vazgeçildi.") Depo.hata(m) }) }
    function goster(a) { kip = "simdi"; acik = a }
    Item {
        visible: s.kip === "simdi"; width: s.ic; height: 212
        Row {
            spacing: 44
            Repeater { model: [["İnen", 0], ["Çıkan", 1]]
                Column { required property var modelData; spacing: 2; readonly property int i: modelData[1]
                    Row { spacing: 8; Rectangle { width: 10; height: 10; radius: 5; color: parent.parent.i ? Tema.cikan : Tema.vurgu; anchors.verticalCenter: parent.verticalCenter } Yazi { text: modelData[0]; color: Tema.soluk; font.pixelSize: 14 } }
                    Yazi { text: Depo.hiz(s.t?.hiz[parent.i] ?? 0); font { pixelSize: 32; weight: Font.Bold; features: { "tnum": 1 } } }
                    Yazi { visible: s.t?.hizmet === true; text: "Bugün " + Depo.boyut(s.t?.bugun[parent.i] ?? 0); color: Tema.soluk; font.pixelSize: 14 } } }
        }
        Grafik { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 104 }
    }
    Kutu {
        visible: s.kip === "simdi" && s.t !== null && !s.t.hizmet; aralik: 10
        Yazi { width: parent.width; text: "Şimdilik yalnız anlık hız görünüyor"; font { pixelSize: 16; weight: Font.Bold } }
        Yazi { width: parent.width; color: Tema.soluk; font.pixelSize: 14; lineHeight: 1.3; wrapMode: Text.Wrap; elide: Text.ElideNone; text: "Günlük toplamı tutmak, bir programı yavaşlatmak ya da internetini durdurmak için küçük bir sistem hizmeti gerekiyor. Yalnız kaç bayt geçtiğini sayar; nereye bağlandığına ve içeriğe bakmaz. Kurarken Plasma bir kez parolanı sorar." }
        Dugme { asil: true; enabled: !s.kuruyor; yazi: s.kuruyor ? "Kuruluyor…" : "Sayaç hizmetini kur"; onTiklandi: s.kur() }
    }
    Kutu {
        visible: s.kip === "simdi" && s.t?.eski === true; aralik: 10
        Yazi { width: parent.width; text: "Sayaç hizmetinin eski sürümü çalışıyor. Yenilerken Plasma parolanı sorar, sayılanlar ve sınırlar kalır."; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Dugme { asil: true; enabled: !s.kuruyor; yazi: s.kuruyor ? "Yenileniyor…" : "Hizmeti yenile"; onTiklandi: s.kur() }
    }
    Yazi { visible: s.kip === "simdi" && !!s.t?.uyari; width: s.ic; text: s.t?.uyari ?? ""; color: Tema.hata; font.pixelSize: 14 }
    Column {
        visible: s.kip === "simdi"; width: s.ic; spacing: 2
        HoverHandler { id: uz }
        Repeater {
            model: s.sira
            Program { required property var modelData; property var son: ({ a: modelData, ad: "", simge: "", hiz: [0, 0], bugun: [0, 0], sistem: true, kural: null }); v: s.tablo[modelData] ?? son; yonet: s.t?.hizmet === true; acik: s.acik === modelData; onBasildi: { yavas = false; s.acik = acik ? "" : modelData } }
        }
        Yazi { visible: s.t !== null && !s.t.programlar.length; topPadding: 20; text: "Şu an interneti kullanan program yok."; color: Tema.soluk; font.pixelSize: 15 }
    }
    // Günler
    Item {
        id: cub
        visible: s.kip === "gunler" && (s.gunler?.length ?? 0) > 0; width: s.ic; height: 176
        readonly property var l: (s.gunler ?? []).slice(0, 30)
        readonly property real tepe: Math.max(1, ...l.map(g => g.toplam[0] + g.toplam[1]))
        readonly property real en: Math.min(44, (width + 6) / Math.max(1, l.length) - 6)
        Row {
            spacing: 6; layoutDirection: Qt.RightToLeft; anchors.left: parent.left; height: parent.height
            Repeater { model: cub.l
                Item { required property var modelData; required property int index; width: cub.en; height: cub.height; readonly property real b: modelData.toplam[0] + modelData.toplam[1]
                    Accessible.role: Accessible.Button; Accessible.name: Depo.gunAdi(modelData.gun) + " " + Depo.boyut(b); Accessible.onPressAction: s.gun = index
                    Rectangle { anchors { bottom: parent.bottom; bottomMargin: 24 } width: parent.width; height: Math.max(3, parent.b / cub.tepe * (parent.height - 30)); radius: 4; color: index === s.gun ? Tema.vurgu : gf.containsMouse ? "#6b6057" : "#46413e" }
                    Yazi { anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter } visible: parent.width > 18 || index % 5 === 0; text: Number(modelData.gun.slice(8)); color: index === s.gun ? Tema.yazi : Tema.soluk; font.pixelSize: 12 }
                    MouseArea { id: gf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: s.gun = index } } }
        }
    }
    Item {
        visible: cub.visible; width: s.ic; height: 34; readonly property var g: s.gunler?.[s.gun] ?? null
        Yazi { anchors.verticalCenter: parent.verticalCenter; text: parent.g ? Depo.gunAdi(parent.g.gun) : ""; font { pixelSize: 17; weight: Font.Bold } }
        Yazi { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } text: parent.g ? Depo.boyut(parent.g.toplam[0]) + " indi, " + Depo.boyut(parent.g.toplam[1]) + " çıktı" : ""; color: Tema.soluk; font.pixelSize: 14 }
    }
    Column {
        visible: cub.visible; width: s.ic; spacing: 2
        Repeater { model: s.gunler?.[s.gun]?.programlar ?? []
            Item { required property var modelData; width: s.ic; height: 46; readonly property real b: modelData.b[0] + modelData.b[1]; readonly property real t: Math.max(1, (s.gunler[s.gun]?.programlar[0].b[0] ?? 0) + (s.gunler[s.gun]?.programlar[0].b[1] ?? 0))
                Simge { x: 12; anchors.verticalCenter: parent.verticalCenter; ad: modelData.simge }
                Yazi { x: 52; width: 220; anchors.verticalCenter: parent.verticalCenter; text: modelData.ad; font.pixelSize: 15 }
                Rectangle { x: 284; anchors.verticalCenter: parent.verticalCenter; height: 8; radius: 4; color: "#46413e"; width: Math.max(4, parent.b / parent.t * (parent.width - 284 - 116)) }
                Yazi { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } text: Depo.boyut(parent.b); font { pixelSize: 15; weight: Font.DemiBold } } } }
    }
    Item { visible: cub.visible; width: s.ic; height: 54; Dugme { y: 16; yazi: sor.running ? "Emin misin? Yeniden bas" : "Geçmişi sil"; onTiklandi: if (sor.running) { sor.stop(); Depo.iste({ k: "gecmis-sil" }, () => s.gunOku()) } else sor.restart() } Timer { id: sor; interval: 4000 } }
    Bos { visible: s.kip === "gunler" && s.gunler !== null && !s.gunler.length; ad: "Henüz kayıt yok"; metin: "Sayaç bugün başladı. Yarın burada iki gün görünür." }
}
