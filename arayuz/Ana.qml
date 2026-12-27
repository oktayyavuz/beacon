import QtQuick
import QtQuick.Window
import org.kde.kirigami as Kirigami
import beacon

Window {
    id: kok
    property string bolum: "programlar"
    property var soru: null         // eşleştirme sorusu
    property var kare: null         // paylaşılan ağ
    readonly property var bolumler: [
        ["programlar", "Programlar", "speedometer", Depo.trafik ? Depo.hiz(Depo.trafik.hiz[0]) : ""],
        ["aglar", "Ağlar", "globe", !Depo.ag ? "" : Depo.ag.kablo.some(k => k.durum === 100) ? "Kablo" : Depo.ag.aglar.find(a => a.bagli)?.ad ?? (Depo.ag.wifi?.durum === 100 ? Depo.ag.wifi.baglanti || "Wi-Fi" : "Bağlı değil")],
        ["bluetooth", "Bluetooth", "network-bluetooth", !Depo.bt?.var ? "" : !Depo.bt.acik ? "Kapalı" : (b => b ? b.ad + (b.sarj !== null ? ", %" + b.sarj : "") : "Bağlı aygıt yok")(Depo.bt.aygitlar.find(a => a.bagli))],
        ["tailscale", "Tailscale", "network-vpn", !Depo.ts?.var ? "" : Depo.ts.durum !== "acik" ? "Kapalı" : Depo.ts.cihazlar.filter(c => c.acik).length + " cihaz çevrimiçi"],
        ["teshis", "Niye yavaş?", "question", ""]]
    width: Math.min(1080, Screen.width * .8); height: Math.min(760, Screen.height * .84); minimumWidth: 820; minimumHeight: 520
    visible: true; color: Tema.zemin; title: "Beacon"
    function git(b) { if (!b) return; bolum = b; if (b === "aglar") ags.tara(); if (b === "tailscale") Depo.tsOku() }
    function kay(n) { git(bolumler[(bolumler.findIndex(b => b[0] === bolum) + n) % 5][0]) }
    function bildir(m, h) { bild.text = m; bildK.kotu = h; bildSure.restart() }
    function tazele() { Depo.agOku(); Depo.btOku(); Depo.tsOku() }
    function cevapla(c) { Depo.iste({ k: "bt-cevap", c: c }); soru = null }
    Component.onCompleted: { Arka.basla(); git(Arka.bolum()); tazele(); Depo.trafikOku() }
    onClosing: Qt.quit()
    onActiveChanged: if (active) tazele()
    Connections {
        target: Depo
        function onHata(m) { kok.bildir(m, true) }
        function onBilgi(m) { kok.bildir(m, false) }
        function onOne(v) { kok.git(v.bolum) }
        function onEs(v) { kok.soru = v.tur === "bitti" ? null : v; if (kok.soru) { pin.yazi = ""; Qt.callLater(() => (pin.visible ? pin.giris : pencere).forceActiveFocus()) } }
    }
    // Pencere küçültülünce ölçüm durur.
    Timer { interval: 1000; repeat: true; running: kok.visibility !== Window.Minimized && kok.visibility !== Window.Hidden; onTriggered: Depo.trafikOku() }
    Timer { interval: 5000; repeat: true; running: kok.active; onTriggered: { Depo.tsOku(); if (kok.bolum === "bluetooth") Depo.btOku() } }
    Timer { interval: 20000; repeat: true; running: kok.active && kok.bolum === "aglar"; onTriggered: ags.tara() }
    // Kısayollar odak nerede olursa olsun çalışır.
    Repeater { model: 5; Item { required property int index; Shortcut { sequence: "Ctrl+" + (index + 1); enabled: !pencere.visible; onActivated: kok.git(kok.bolumler[index][0]) } } }
    Shortcut { sequences: ["Ctrl+Q", "Ctrl+W"]; onActivated: kok.close() }
    Shortcut { sequence: "F5"; enabled: !pencere.visible; onActivated: if (kok.bolum === "teshis") tes.bak(); else { kok.tazele(); if (kok.bolum === "aglar") ags.tara() } }
    Shortcut { sequence: "Ctrl+PgDown"; enabled: !pencere.visible; onActivated: kok.kay(1) }
    Shortcut { sequence: "Ctrl+PgUp"; enabled: !pencere.visible; onActivated: kok.kay(4) }
    Shortcut { sequence: "Escape"; onActivated: if (kok.soru) kok.cevapla(null); else if (kok.kare) kok.kare = null; else if (kok.bolum === "programlar") prg.acik = ""; else if (kok.bolum === "aglar") ags.acik = "" }
    Item {
        id: alan
        anchors.fill: parent; focus: true; enabled: !pencere.visible
        Rectangle {
            id: yan
            width: 218; height: parent.height; color: Tema.yan
            Column {
                x: 10; y: 18; width: parent.width - 20; spacing: 4
                Repeater { model: kok.bolumler.length
                    Rectangle {
                        id: m
                        required property int index
                        readonly property var b: kok.bolumler[index]
                        readonly property bool bu: kok.bolum === b[0]
                        width: parent.width; height: 54; radius: 9; color: bu ? "#2b2930" : mf.containsMouse ? "#14ffffff" : "transparent"; activeFocusOnTab: true; border { width: activeFocus ? 2 : 0; color: Tema.vurgu }
                        Accessible.role: Accessible.PageTab; Accessible.name: b[1]; Accessible.selected: bu; Accessible.onPressAction: kok.git(b[0])
                        Keys.onReturnPressed: kok.git(b[0])
                        Keys.onSpacePressed: kok.git(b[0])
                        Kirigami.Icon { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: m.b[2]; isMask: true; color: m.bu ? Tema.vurgu : Tema.soluk }
                        Column { anchors { left: parent.left; leftMargin: 50; right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } spacing: 1; Yazi { width: parent.width; text: m.b[1]; font { pixelSize: 15; weight: Font.DemiBold } } Yazi { visible: text !== ""; width: parent.width; text: m.b[3]; color: Tema.soluk; font { pixelSize: 12; features: { "tnum": 1 } } } }
                        MouseArea { id: mf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: kok.git(m.b[0]) }
                    } }
            }
        }
        Item {
            anchors { left: yan.right; right: parent.right; top: parent.top; bottom: parent.bottom }
            Programlar { id: prg; anchors.fill: parent; enabled: visible; visible: kok.bolum === "programlar" }
            Aglar { id: ags; anchors.fill: parent; enabled: visible; visible: kok.bolum === "aglar"; onPaylas: k => Depo.iste({ k: "paylas", kayit: k }, v => { kok.kare = v; pencere.forceActiveFocus() }) }
            Mavi { anchors.fill: parent; enabled: visible; visible: kok.bolum === "bluetooth" }
            Tailscale { anchors.fill: parent; enabled: visible; visible: kok.bolum === "tailscale" }
            Teshis { id: tes; anchors.fill: parent; enabled: visible; visible: kok.bolum === "teshis"; onGit: (b, a) => { kok.git(b); if (a) prg.goster(a) } }
        }
    }
    // Karekod ve eşleştirme soruları
    FocusScope {
        id: pencere
        visible: kok.soru !== null || kok.kare !== null; anchors.fill: parent; z: 5
        Rectangle { anchors.fill: parent; color: "#b3000000"; MouseArea { anchors.fill: parent; hoverEnabled: true; onClicked: if (kok.kare) kok.kare = null; onWheel: e => e.accepted = true } }
        Rectangle {
            anchors.centerIn: parent; width: 400; height: ic.height + 52; radius: 14; color: Tema.kutu; border { width: 1; color: Tema.cizgi }
            MouseArea { anchors.fill: parent }
            Column {
                id: ic
                x: 26; y: 26; width: parent.width - 52; spacing: 16
                Yazi { width: parent.width; horizontalAlignment: Text.AlignHCenter; font { pixelSize: 19; weight: Font.Bold } wrapMode: Text.Wrap; elide: Text.ElideNone; text: kok.kare ? kok.kare.ad : ({ onay: "Aygıtta da bu kod mu yazıyor?", izin: "Aygıt eşleşmek istiyor", pin: "Aygıtın kodunu yaz", sayi: "Aygıtta görünen kodu yaz", goster: "Bu kodu aygıtta yaz ve Enter'a bas" })[kok.soru?.tur] ?? "" }
                Rectangle {
                    visible: kok.kare !== null; anchors.horizontalCenter: parent.horizontalCenter; width: 248; height: 248; radius: 8; color: "#ffffff"
                    Image {
                        readonly property var k: kok.kare?.kare ?? []
                        readonly property int boy: k.length ? Math.floor(224 / k.length) * k.length : 0
                        anchors.centerIn: parent; width: boy; height: boy; sourceSize: Qt.size(boy, boy); smooth: false
                        source: { if (!k.length) return ""; let d = ""; for (let i = 0; i < k.length; i++) for (let j = 0; j < k.length; j++) if (k[i][j] === "1") d += "M" + j + " " + i + "h1v1h-1z"; return "data:image/svg+xml;utf8," + encodeURIComponent("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 " + k.length + " " + k.length + "\" shape-rendering=\"crispEdges\"><path d=\"" + d + "\"/></svg>") }
                    }
                }
                Yazi { visible: kok.kare !== null; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: "Telefonun kamerasını tut, ağa bağlansın."; color: Tema.soluk; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
                Ozellik { visible: !!kok.kare?.parola; ad: "Parola"; sol: 70; deger: kok.kare?.parola ?? "" }
                Yazi { visible: !!kok.soru?.kod; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: kok.soru?.kod ?? ""; font { pixelSize: 38; weight: Font.Bold; letterSpacing: 4 } }
                Alan { id: pin; visible: kok.soru?.tur === "pin" || kok.soru?.tur === "sayi"; width: parent.width; ornek: "Çoğu aygıtta 0000 ya da 1234"; onOnayla: kok.cevapla(yazi) }
                Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 8
                    Dugme { yazi: kok.kare ? "Kapat" : "Vazgeç"; onTiklandi: if (kok.kare) kok.kare = null; else kok.cevapla(null) }
                    Dugme { visible: kok.soru !== null && kok.soru.tur !== "goster"; asil: true; yazi: kok.soru?.tur === "onay" ? "Evet, aynı" : "Eşleştir"; onTiklandi: kok.cevapla(pin.visible ? pin.yazi : "evet") } }
            }
        }
    }
    Rectangle {
        id: bildK
        property bool kotu: false
        z: 8; anchors { horizontalCenter: parent.horizontalCenter; horizontalCenterOffset: 109; bottom: parent.bottom; bottomMargin: 26 } width: Math.min(bild.implicitWidth + 36, parent.width - 280); height: bild.height + 22; radius: 10; color: kotu ? "#4a211c" : "#35323b"; opacity: bildSure.running ? 1 : 0; visible: opacity > 0
        Behavior on opacity { enabled: !Tema.duragan; NumberAnimation { duration: 140 } }
        Yazi { id: bild; anchors.centerIn: parent; width: Math.min(implicitWidth, parent.parent.width - 316); font.pixelSize: 15; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Timer { id: bildSure; interval: bildK.kotu ? 7000 : 3000 }
    }
}
