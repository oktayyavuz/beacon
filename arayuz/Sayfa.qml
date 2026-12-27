import QtQuick

/* Bölüm sayfası: başlık, sağında düğmeler, altında kayan içerik. */
Item {
    id: s
    property string ad
    property alias sag: sg.data
    default property alias icerik: kol.data
    property alias aralik: kol.spacing
    readonly property real ic: kol.width
    function yukari() { iz.contentY = 0 }
    Yazi { id: b; x: 30; y: 24; text: s.ad; font { pixelSize: 24; weight: Font.Bold } }
    Row { id: sg; anchors { right: parent.right; rightMargin: 30 } y: 21; height: 38; spacing: 8 }
    Flickable {
        id: iz
        anchors { fill: parent; topMargin: 80 } contentHeight: kol.height + 34; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column { id: kol; x: 30; width: Math.min(parent.width - 60, 900); spacing: 12 }
    }
    // Odaklanan denetim (altındaki düğmelerle birlikte) görünür kalsın.
    readonly property Item odakta: Window.activeFocusItem
    function odagaKay() {
        let u = odakta; if (!u || !visible) return; while (u && u !== kol) u = u.parent; if (!u) return
        const y = odakta.mapToItem(kol, 0, 0).y, alt = Math.min(y + odakta.height + 90, kol.height + 34)
        if (y - 20 < iz.contentY) iz.contentY = Math.max(0, y - 20); else if (alt > iz.contentY + iz.height) iz.contentY = Math.min(alt - iz.height, y - 20)
    }
    onOdaktaChanged: Qt.callLater(odagaKay)
    function kaydir(n) { iz.contentY = Math.max(0, Math.min(iz.contentHeight - iz.height, iz.contentY + n * iz.height * .8)) }
    Shortcut { sequence: "PgDown"; enabled: s.visible; onActivated: s.kaydir(1) }
    Shortcut { sequence: "PgUp"; enabled: s.visible; onActivated: s.kaydir(-1) }
    Rectangle { visible: iz.contentHeight > iz.height; anchors.right: parent.right; anchors.rightMargin: 5; width: 4; radius: 2; color: "#33ffffff"; height: Math.max(40, iz.height * iz.height / iz.contentHeight); y: 80 + iz.contentY / iz.contentHeight * iz.height }
}
