import QtQuick

/* Ad ve değer; değere basınca kopyalanır. */
Item {
    id: o
    property string ad
    property string deger
    property real sol: 130
    visible: deger !== ""; width: parent ? parent.width : 300; height: 26
    Yazi { anchors.verticalCenter: parent.verticalCenter; text: o.ad; color: Tema.soluk; font.pixelSize: 14 }
    Yazi { id: d; x: o.sol; width: Math.min(implicitWidth, parent.width - o.sol); anchors.verticalCenter: parent.verticalCenter; text: o.deger; font { pixelSize: 14; underline: f.containsMouse } }
    TextEdit { id: k; visible: false; text: o.deger }
    MouseArea { id: f; anchors.fill: d; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { k.selectAll(); k.copy(); Depo.bilgi(o.deger + " kopyalandı") } }
}
