import QtQuick
import org.kde.kirigami as Kirigami

/* Bir programın satırı; basınca sınır ve durdurma açılır. */
Rectangle {
    id: p
    property var v
    property bool acik: false
    property bool yonet: true
    readonly property var kural: v.kural ?? null
    readonly property bool durdu: kural?.durdur === true
    readonly property string kip: durdu ? "durdur" : kural || yavas ? "yavas" : "acik"
    property bool yavas: false
    signal basildi
    function koy(d, i, c) { Depo.iste({ k: "kural", a: v.a, durdur: d, inen: i, cikan: c }, () => Depo.trafikOku()) }
    function sinir(k) { return k >= 1000 ? (k / 1000).toLocaleString(Qt.locale("tr"), "f", k % 1000 ? 1 : 0) + " MB/sn" : k + " KB/sn" }
    width: parent ? parent.width : 300; height: 62 + (acik ? alt.height + 16 : 0); radius: 10; clip: true
    color: acik ? Tema.kutu : f.containsMouse || activeFocus ? "#0fffffff" : "transparent"; activeFocusOnTab: !v.sistem && yonet; border { width: activeFocus ? 1 : 0; color: Tema.vurgu }
    Behavior on height { enabled: !Tema.duragan; NumberAnimation { duration: 130; easing.type: Easing.OutCubic } }
    Accessible.role: Accessible.Button; Accessible.name: v.ad; Accessible.onPressAction: basildi()
    Keys.onReturnPressed: basildi()
    Keys.onSpacePressed: basildi()
    MouseArea { id: f; width: parent.width; height: 62; hoverEnabled: true; enabled: !p.v.sistem && p.yonet; cursorShape: Qt.PointingHandCursor; onClicked: p.basildi() }
    Kirigami.Icon { id: im; x: 12; y: 14; width: 34; height: 34; source: p.v.simge || "application-x-executable"; fallback: "application-x-executable"; opacity: p.durdu ? .45 : 1 }
    Column {
        anchors { left: im.right; leftMargin: 14; right: hz.left; rightMargin: 14 } y: 31 - height / 2; spacing: 3
        Yazi { width: parent.width; text: p.v.ad; font { pixelSize: 15; weight: Font.DemiBold } }
        Yazi { width: parent.width; color: p.durdu ? Tema.hata : p.kural ? Tema.vurgu : Tema.soluk; font.pixelSize: 13; text: p.durdu ? "İnterneti durduruldu" : p.kural ? "Sınırlı: " + [p.kural.inen ? "indirme " + p.sinir(p.kural.inen) : "", p.kural.cikan ? "yükleme " + p.sinir(p.kural.cikan) : ""].filter(x => x).join(", ") : p.v.sistem ? "Sistem hizmeti" : (Depo.trafik?.hizmet ? "Bugün " : "Beacon açıldığından beri ") + Depo.boyut(p.v.bugun[0] + p.v.bugun[1]) }
    }
    Row {
        id: hz
        anchors { right: parent.right; rightMargin: 16 } y: 31 - height / 2; spacing: 18
        Repeater { model: 2; Yazi { required property int index; readonly property real h: p.v.hiz[index]; width: 92; horizontalAlignment: Text.AlignRight; text: h >= 1000 ? Depo.hiz(h) : "–"; color: h < 1000 ? "#6b6872" : index ? Tema.cikan : Tema.vurgu; font { pixelSize: 15; weight: Font.DemiBold; features: { "tnum": 1 } } } }
    }
    Column {
        id: alt
        visible: p.acik; x: 60; y: 66; width: Math.min(parent.width - 76, 620); spacing: 12
        Secenek { width: parent.width; liste: [["acik", "Serbest"], ["yavas", "Yavaşlat"], ["durdur", "İnternetini durdur"]]; deger: p.kip; onSecildi: k => { p.yavas = k === "yavas"; p.koy(k === "durdur", k === "yavas" ? 1000 : 0, 0) } }
        Repeater {
            model: p.kip === "yavas" ? [["İndirme", "inen"], ["Yükleme", "cikan"]] : []
            Item { required property var modelData; width: alt.width; height: 32; Yazi { anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[0]; color: Tema.soluk; font.pixelSize: 14 }
                Item { x: 80; width: parent.width - 80; height: 32; Secenek { width: parent.width; boy: 32; liste: [[0, "Sınırsız"], [5000, "5 MB/sn"], [1000, "1 MB/sn"], [300, "300 KB/sn"], [100, "100 KB/sn"]]; deger: p.kural?.[modelData[1]] ?? 0; onSecildi: k => { p.yavas = true; const i = modelData[1] === "inen"; p.koy(false, i ? k : p.kural?.inen ?? 0, i ? p.kural?.cikan ?? 0 : k) } } } }
        }
        Yazi { width: parent.width; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone; text: p.durdu ? "Program açık kalır ama ne internete ne ev ağına çıkabilir. Sen açana kadar, bilgisayar yeniden başlasa da böyle kalır." : p.kip === "yavas" ? "Sınır programın bütün pencerelerine birlikte uygulanır ve sen kaldırana kadar kalır." : "Program interneti istediği gibi kullanır." }
    }
}
